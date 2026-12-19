use anyhow::{Context, Result, bail, ensure};
use eframe::egui;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Clone, Debug)]
pub struct Page {
    pub width: f32,
    pub height: f32,
    pub words: Vec<Word>,
}

#[derive(Clone, Debug)]
pub struct Word {
    pub text: String,
    /// Left, top, right and bottom, in points relative to the rendered CropBox.
    pub rect: [f32; 4],
}

impl Page {
    pub fn word_at(&self, x: f32, y: f32) -> Option<usize> {
        self.words.iter().position(|word| {
            let [left, top, right, bottom] = word.rect;
            (left..=right).contains(&x) && (top..=bottom).contains(&y)
        })
    }

    pub fn selected_text(&self, anchor: usize, end: usize) -> String {
        self.words
            .get(anchor.min(end)..=anchor.max(end))
            .unwrap_or_default()
            .iter()
            .map(|w| w.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn poppler_bin() -> Result<PathBuf> {
    if let Ok(dir) = crate::ai::install_dir() {
        let bin = dir.join("Runtime/Poppler");
        if bin.join("pdftotext.exe").is_file() {
            return Ok(bin);
        }
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    let suffix = std::env::consts::EXE_SUFFIX;
    std::env::split_paths(&path)
        .filter(|dir| dir.is_absolute())
        .find(|dir| {
            ["pdftotext", "pdfinfo", "pdftoppm"]
                .iter()
                .all(|tool| dir.join(format!("{tool}{suffix}")).is_file())
        })
        .context(
            "Dodaj do PATH katalog instalacji Poppler zawierający pdftotext, pdfinfo i pdftoppm.",
        )
}

fn run(bin: &Path, tool: &str, args: &[&OsStr]) -> Result<Vec<u8>> {
    let mut command = Command::new(bin.join(format!("{tool}{}", std::env::consts::EXE_SUFFIX)));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command
        .args(args)
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("Nie można uruchomić programu {tool}."))?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        bail!(
            "Błąd odczytu PDF ({tool}, {}): {}",
            output.status,
            detail.lines().last().unwrap_or("")
        );
    }
    Ok(output.stdout)
}

fn coordinate(node: roxmltree::Node<'_, '_>, name: &str) -> Result<f32> {
    let value: f32 = node
        .attribute(name)
        .with_context(|| format!("Brak współrzędnej {name}."))?
        .parse()?;
    ensure!(value.is_finite(), "Nieprawidłowa współrzędna {name}.");
    Ok(value)
}

fn extract_pages(xml: &str) -> Result<Vec<Page>> {
    // Poppler prefixes XHTML with an external document-type declaration.
    // The local word/page elements need no external entity resolution.
    let start = xml
        .find("<html")
        .context("Brak dokumentu XHTML z warstwą tekstową PDF.")?;
    let xml = &xml[start..];
    let invalid = |c: char| matches!(c, '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}');
    let clean;
    let xml = if xml.contains(invalid) {
        clean = xml.replace(invalid, "�");
        &clean
    } else {
        xml
    };
    let document = roxmltree::Document::parse(xml)?;
    document
        .descendants()
        .filter(|n| n.has_tag_name("page"))
        .map(|page| {
            let width = coordinate(page, "width")?;
            let height = coordinate(page, "height")?;
            ensure!(
                width > 0. && height > 0.,
                "Nieprawidłowe wymiary strony PDF."
            );
            let words = page
                .descendants()
                .filter(|n| n.has_tag_name("word"))
                .map(|w| {
                    Ok(Word {
                        text: w.text().unwrap_or_default().into(),
                        rect: [
                            coordinate(w, "xMin")?,
                            coordinate(w, "yMin")?,
                            coordinate(w, "xMax")?,
                            coordinate(w, "yMax")?,
                        ],
                    })
                })
                .collect::<Result<_>>()?;
            Ok(Page {
                width,
                height,
                words,
            })
        })
        .collect()
}

fn apply_rotations(pages: &mut [Page], info: &str) -> Result<()> {
    let mut found = vec![false; pages.len()];
    for line in info.lines() {
        let Some((label, value)) = line.split_once(':') else {
            continue;
        };
        let mut fields = label.split_whitespace();
        if fields.next() != Some("Page") {
            continue;
        }
        let Some(index) = fields
            .next()
            .and_then(|n| n.parse::<usize>().ok())
            .and_then(|n| n.checked_sub(1))
        else {
            continue;
        };
        if fields.next() != Some("rot") {
            continue;
        }
        let page = pages
            .get_mut(index)
            .context("Niespójna numeracja stron PDF.")?;
        let degrees: i32 = value.trim().parse()?;
        ensure!(
            !found[index] && degrees % 90 == 0,
            "Nieprawidłowy obrót strony PDF."
        );
        found[index] = true;
        if degrees.rem_euclid(180) == 90 {
            std::mem::swap(&mut page.width, &mut page.height);
        }
    }
    ensure!(
        found.iter().all(|v| *v),
        "Brak danych o obrocie strony PDF."
    );
    Ok(())
}

pub(crate) fn text_pages(path: &Path) -> Result<Vec<Page>> {
    let bin = poppler_bin()?;
    let path = std::path::absolute(path)?;
    let bytes = run(
        &bin,
        "pdftotext",
        &[
            "-cropbox".as_ref(),
            "-bbox-layout".as_ref(),
            "-enc".as_ref(),
            "UTF-8".as_ref(),
            path.as_os_str(),
            "-".as_ref(),
        ],
    )?;
    let pages = extract_pages(std::str::from_utf8(&bytes)?)?;
    ensure!(!pages.is_empty(), "Dokument nie ma stron.");
    Ok(pages)
}

pub fn document_title(path: &Path) -> Result<String> {
    let info = run(&poppler_bin()?, "pdfinfo", &[path.as_os_str()])?;
    Ok(String::from_utf8_lossy(&info)
        .lines()
        .find_map(|line| line.strip_prefix("Title:"))
        .unwrap_or("")
        .trim()
        .into())
}

pub(crate) fn embedded_description(
    path: &Path,
) -> Result<Option<serde_json::Map<String, serde_json::Value>>> {
    let xml = run(
        &poppler_bin()?,
        "pdfinfo",
        &["-meta".as_ref(), path.as_os_str()],
    )?;
    let xml =
        std::str::from_utf8(&xml)?.trim_matches(|ch: char| ch == '\u{feff}' || ch.is_whitespace());
    if xml.is_empty() {
        return Ok(None);
    }
    let document = roxmltree::Document::parse(xml)?;
    let property = ("urn:librarian:bibliography:1.0/", "Record");
    let record = document.descendants().find_map(|node| {
        if node.has_tag_name(property) {
            node.text()
        } else {
            node.attribute(property)
        }
    });
    record
        .map(serde_json::from_str)
        .transpose()
        .context("Nieprawidłowy rekord Librarian w XMP.")
}

pub fn metadata(path: &Path) -> Result<Vec<(&'static str, String)>> {
    let bin = poppler_bin()?;
    let bytes = run(
        &bin,
        "pdfinfo",
        &[
            "-enc".as_ref(),
            "UTF-8".as_ref(),
            "-isodates".as_ref(),
            path.as_os_str(),
        ],
    )?;
    let mut fields = metadata_fields(&bytes);
    fields.push((
        "Rozmiar pliku",
        format!("{} B", std::fs::metadata(path)?.len()),
    ));
    if fields.iter().any(|(_, value)| value.contains('�'))
        && let Ok(xml) = run(&bin, "pdfinfo", &["-meta".as_ref(), path.as_os_str()])
        && let Ok(xml) = std::str::from_utf8(&xml)
    {
        recover_xmp_fields(&mut fields, xml);
    }
    Ok(fields)
}

fn recover_xmp_fields(fields: &mut [(&str, String)], xml: &str) {
    let Ok(document) = roxmltree::Document::parse(
        xml.trim_matches(|c: char| c == '\u{feff}' || c.is_whitespace()),
    ) else {
        return;
    };
    let dc = "http://purl.org/dc/elements/1.1/";
    let pdf = "http://ns.adobe.com/pdf/1.3/";
    let xmp = "http://ns.adobe.com/xap/1.0/";
    let rdf = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";
    for (label, value) in fields.iter_mut().filter(|(_, value)| value.contains('�')) {
        let property = match *label {
            "Tytuł" => (dc, "title"),
            "Autor" => (dc, "creator"),
            "Temat" => (dc, "description"),
            "Słowa kluczowe" => (pdf, "Keywords"),
            "Producent PDF" => (pdf, "Producer"),
            "Aplikacja" => (xmp, "CreatorTool"),
            _ => continue,
        };
        let clean = |s: &str| !s.trim().is_empty() && !s.contains('�');
        if let Some(node) = document.descendants().find(|n| n.has_tag_name(property)) {
            let items: Vec<_> = node
                .descendants()
                .filter(|n| n.has_tag_name((rdf, "li")))
                .collect();
            let replacement = if *label == "Autor" && !items.is_empty() {
                items
                    .iter()
                    .filter_map(|n| n.text())
                    .collect::<Vec<_>>()
                    .join(", ")
            } else {
                items
                    .iter()
                    .find(|n| {
                        n.attribute(("http://www.w3.org/XML/1998/namespace", "lang"))
                            == Some("x-default")
                    })
                    .or(items.first())
                    .and_then(|n| n.text())
                    .or_else(|| node.text())
                    .unwrap_or_default()
                    .trim()
                    .to_owned()
            };
            if clean(&replacement) {
                *value = replacement;
            }
        } else if let Some(text) = document
            .descendants()
            .filter(|n| n.has_tag_name((rdf, "Description")))
            .find_map(|n| n.attribute(property))
            .filter(|s| clean(s))
        {
            *value = text.trim().to_owned();
        }
    }
}

fn metadata_fields(bytes: &[u8]) -> Vec<(&'static str, String)> {
    let mut text = String::with_capacity(bytes.len());
    for word in bytes.split_inclusive(u8::is_ascii_whitespace) {
        match std::str::from_utf8(word) {
            Ok(value) => text.push_str(value),
            Err(_) => text.push_str(
                &encoding_rs::WINDOWS_1250
                    .decode_without_bom_handling(word)
                    .0,
            ),
        }
    }
    let fields = [
        ("Title", "Tytuł"),
        ("Author", "Autor"),
        ("Subject", "Temat"),
        ("Keywords", "Słowa kluczowe"),
        ("Creator", "Aplikacja"),
        ("Producer", "Producent PDF"),
        ("CreationDate", "Utworzono"),
        ("ModDate", "Zmieniono"),
        ("Pages", "Liczba stron"),
        ("Page size", "Format strony"),
        ("PDF version", "Wersja PDF"),
    ];
    fields
        .into_iter()
        .filter_map(|(key, label)| {
            let value = text
                .lines()
                .filter_map(|line| line.split_once(':'))
                .find(|(name, _)| *name == key)?
                .1
                .trim();
            (!value.is_empty()).then(|| (label, value.to_owned()))
        })
        .collect()
}

pub fn plain_text(path: &Path) -> Result<String> {
    let bytes = run(
        &poppler_bin()?,
        "pdftotext",
        &[
            "-enc".as_ref(),
            "UTF-8".as_ref(),
            path.as_os_str(),
            "-".as_ref(),
        ],
    )?;
    Ok(String::from_utf8(bytes)?)
}

pub fn page_count(path: &Path) -> Result<usize> {
    let bytes = run(&poppler_bin()?, "pdfinfo", &[path.as_os_str()])?;
    let count = String::from_utf8_lossy(&bytes)
        .lines()
        .find_map(|s| s.strip_prefix("Pages:"))
        .and_then(|s| s.trim().parse::<usize>().ok())
        .filter(|n| *n > 0)
        .context("Nie można odczytać liczby stron PDF.")?;
    Ok(count)
}

pub fn page_texts(path: &Path, first: usize, last: usize) -> Result<Vec<String>> {
    let bytes = run(
        &poppler_bin()?,
        "pdftotext",
        &[
            "-layout".as_ref(),
            "-enc".as_ref(),
            "UTF-8".as_ref(),
            "-f".as_ref(),
            first.to_string().as_ref(),
            "-l".as_ref(),
            last.to_string().as_ref(),
            path.as_os_str(),
            "-".as_ref(),
        ],
    )?;
    let text = String::from_utf8(bytes)?;
    let pages: Vec<_> = text
        .split_terminator('\x0c')
        .map(|s| s.trim().to_owned())
        .collect();
    ensure!(
        pages.len() == last - first + 1,
        "Niespójna liczba odczytanych stron PDF."
    );
    Ok(pages)
}

pub fn pages(path: &Path) -> Result<Vec<Page>> {
    let mut pages = text_pages(path)?;
    let bin = poppler_bin()?;
    let path = std::path::absolute(path)?;
    let last = pages.len().to_string();
    let info = run(
        &bin,
        "pdfinfo",
        &[
            "-f".as_ref(),
            "1".as_ref(),
            "-l".as_ref(),
            last.as_ref(),
            path.as_os_str(),
        ],
    )?;
    apply_rotations(&mut pages, &String::from_utf8_lossy(&info))?;
    Ok(pages)
}

fn rasterize(path: &Path, page: usize, png: bool) -> Result<Vec<u8>> {
    let bin = poppler_bin()?;
    let path = std::path::absolute(path)?;
    let number = page
        .checked_add(1)
        .context("Błędny numer strony.")?
        .to_string();
    let mut args: Vec<&OsStr> = vec![
        "-cropbox".as_ref(),
        "-singlefile".as_ref(),
        "-scale-to".as_ref(),
        "1600".as_ref(),
        "-f".as_ref(),
        number.as_ref(),
        "-l".as_ref(),
        number.as_ref(),
    ];
    if png {
        args.push("-png".as_ref());
    }
    args.push(path.as_os_str());
    run(&bin, "pdftoppm", &args)
}

pub fn page_png(path: &Path, page: usize) -> Result<Vec<u8>> {
    rasterize(path, page, true)
}
pub fn render(path: &Path, page: usize) -> Result<egui::ColorImage> {
    let bytes = rasterize(path, page, false)?;
    let rgb = image::load_from_memory_with_format(&bytes, image::ImageFormat::Pnm)?.into_rgb8();
    Ok(egui::ColorImage::from_rgb(
        [rgb.width() as usize, rgb.height() as usize],
        rgb.as_raw(),
    ))
}
pub fn decode_png(png: &[u8]) -> Result<egui::ColorImage> {
    let rgba = image::load_from_memory_with_format(png, image::ImageFormat::Png)?.into_rgba8();
    Ok(egui::ColorImage::from_rgba_unmultiplied(
        [rgba.width() as usize, rgba.height() as usize],
        rgba.as_raw(),
    ))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::fmt::Write as _;

    #[test]
    #[ignore = "Wymaga pliku wskazanego przez LIBRARIAN_TEST_PDF"]
    fn opens_and_renders_supplied_pdf() -> Result<()> {
        let path = PathBuf::from(std::env::var("LIBRARIAN_TEST_PDF")?);
        let pages = pages(&path)?;
        assert_eq!(pages.len(), page_count(&path)?);
        assert!(render(&path, 0)?.size[0] > 0);
        Ok(())
    }

    pub(crate) fn fixture() -> String {
        fixture_with_pages(2)
    }

    pub(crate) fn fixture_with_pages(count: usize) -> String {
        fixture_with_info(count, "<< /CreationDate (D:20260115120000Z) >>")
    }

    pub(crate) fn fixture_with_info(count: usize, info_dict: &str) -> String {
        assert!(count >= 2);
        let stream = "BT /F1 14 Tf 40 170 Td (Ala testowa) Tj 0 -45 Td (Ala druga) Tj ET";
        let mut objects=vec![
            "<< /Type /Catalog /Pages 2 0 R >>".into(),
            "<< /Type /Pages /Count 2 /Kids [3 0 R 6 0 R] >>".into(),
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 210] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>".into(),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),
            format!("<< /Length {} >>\nstream\n{stream}\nendstream",stream.len()),
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 210] /CropBox [20 10 280 200] /Rotate 90 /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>".into(),
        ];
        let mut kids = "3 0 R 6 0 R".to_owned();
        for _ in 2..count {
            objects.push(objects[2].clone());
            write!(kids, " {} 0 R", objects.len()).unwrap();
        }
        objects[1] = format!("<< /Type /Pages /Count {count} /Kids [{kids}] >>");
        objects.push(info_dict.into());
        let info = objects.len();
        let mut doc = String::from("%PDF-1.4\n");
        let mut xref = vec![];
        for (i, obj) in objects.iter().enumerate() {
            xref.push(doc.len());
            writeln!(doc, "{} 0 obj\n{obj}\nendobj", i + 1).unwrap();
        }
        let start = doc.len();
        let size = xref.len() + 1;
        writeln!(doc, "xref\n0 {size}\n0000000000 65535 f ").unwrap();
        for pos in xref {
            writeln!(doc, "{pos:010} 00000 n ").unwrap();
        }
        writeln!(
            doc,
            "trailer\n<< /Size {size} /Root 1 0 R /Info {info} 0 R >>\nstartxref\n{start}\n%%EOF"
        )
        .unwrap();
        doc
    }

    #[test]
    fn xmp_recovers_title_and_authors_without_changing_valid_fields() {
        let xml = r##"<rdf:Description xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:pdf="http://ns.adobe.com/pdf/1.3/" pdf:Producer="Łódź"><dc:title><rdf:Alt><rdf:li xml:lang="x-default">Źródła</rdf:li></rdf:Alt></dc:title><dc:creator><rdf:Seq><rdf:li>Łukasz</rdf:li><rdf:li>Jaś</rdf:li></rdf:Seq></dc:creator></rdf:Description>"##;
        let mut fields = [
            ("Tytuł", "�ródła".to_owned()),
            ("Autor", "�ukasz".into()),
            ("Producent PDF", "Poppler".into()),
        ];
        recover_xmp_fields(&mut fields, xml);
        assert_eq!(fields.map(|(_, v)| v), ["Źródła", "Łukasz, Jaś", "Poppler"]);
    }

    #[test]
    fn malformed_metadata_preserves_surrounding_unicode_and_other_fields() {
        let bytes = [
            "Title: Żółć ".as_bytes(),
            &[
                0xa5, 0xc6, 0xca, 0xa3, 0xd1, 0xd3, 0x8c, 0x8f, 0xaf, 0xb9, 0xe6, 0xea, 0xb3, 0xf1,
                0xf3, 0x9c, 0x9f, 0xbf,
            ],
            " Łódź\r\nPages: 12\r\n".as_bytes(),
        ]
        .concat();
        assert_eq!(
            metadata_fields(&bytes),
            vec![
                ("Tytuł", "Żółć ĄĆĘŁŃÓŚŹŻąćęłńóśźż Łódź".into()),
                ("Liczba stron", "12".into())
            ]
        );
    }

    #[test]
    fn offline_words_select_copy_and_render_at_distinct_positions() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let file = temp.path().join("0001a próba.pdf");
        std::fs::write(&file, fixture())?;
        let fields = metadata(&file)?;
        assert!(fields.contains(&(
            "Rozmiar pliku",
            format!("{} B", std::fs::metadata(&file)?.len())
        )));
        assert!(
            fields
                .iter()
                .any(|(label, date)| *label == "Utworzono" && date.starts_with("2026-01-15T"))
        );
        assert!(fields.contains(&("Liczba stron", "2".to_owned())));
        assert!(fields.contains(&("Wersja PDF", "1.4".to_owned())));
        let pages = pages(&file)?;
        assert_eq!(pages.len(), 2);
        for (i, page) in pages.iter().enumerate() {
            let hits: Vec<_> = page
                .words
                .iter()
                .enumerate()
                .filter(|(_, w)| w.text == "Ala")
                .collect();
            assert_eq!(hits.len(), 2);
            assert_ne!(hits[0].1.rect, hits[1].1.rect);
            assert_eq!(page.selected_text(hits[1].0 + 1, hits[1].0), "Ala druga");
            let bitmap = render(&file, i)?;
            let [w, h] = bitmap.size;
            assert!((w as f32 / h as f32 - page.width / page.height).abs() < 0.003);
            for (index, word) in hits {
                let [x0, y0, x1, y1] = word.rect;
                assert_eq!(page.word_at((x0 + x1) / 2., (y0 + y1) / 2.), Some(index));
                let xs =
                    (x0 * w as f32 / page.width) as usize..(x1 * w as f32 / page.width) as usize;
                let ys =
                    (y0 * h as f32 / page.height) as usize..(y1 * h as f32 / page.height) as usize;
                assert!(
                    ys.into_iter()
                        .any(|y| xs.clone().any(|x| bitmap.pixels[y * w + x].r() < 100))
                );
            }
        }
        Ok(())
    }
}
