use super::{Draft, Field};
use serde_json::json;

pub(super) fn order_buyer(line: &str) -> Option<&str> {
    let (name, marker) = line.trim().strip_suffix(')')?.rsplit_once('(')?;
    let (label, number) = marker.split_once('#')?;
    let number = number.trim();
    (label.trim().eq_ignore_ascii_case("order")
        && !number.is_empty()
        && number.bytes().all(|c| c.is_ascii_digit()))
    .then_some(name.trim())
}

pub(super) fn remove_order_data(draft: &mut Draft, known_buyers: &[String]) {
    let mut buyers = known_buyers.to_vec();
    for field in draft.fields.values() {
        if let Some(name) = order_buyer(&field.value) {
            buyers.push(name.to_owned());
        }
    }
    let from_order = |s: &str| {
        order_buyer(s).is_some()
            || buyers
                .iter()
                .any(|b| !b.is_empty() && b.to_lowercase() == s.trim().to_lowercase())
    };
    draft.fields.retain(|_, f| !from_order(&f.value));
    draft.creators.retain(|p| {
        let name = p["name"].as_str().map(str::to_owned).unwrap_or_else(|| {
            format!(
                "{} {}",
                p["firstName"].as_str().unwrap_or(""),
                p["lastName"].as_str().unwrap_or("")
            )
        });
        !from_order(&name)
    });
}

fn connecting_word(bare: &str) -> bool {
    matches!(
        bare,
        "a" | "an"
            | "the"
            | "and"
            | "or"
            | "nor"
            | "but"
            | "as"
            | "at"
            | "by"
            | "for"
            | "from"
            | "in"
            | "into"
            | "of"
            | "on"
            | "to"
            | "with"
            | "without"
            | "i"
            | "oraz"
            | "albo"
            | "lub"
            | "w"
            | "we"
            | "z"
            | "ze"
            | "do"
            | "od"
            | "o"
            | "na"
            | "nad"
            | "pod"
            | "po"
            | "przez"
            | "za"
            | "dla"
            | "czy"
            | "lecz"
            | "et"
            | "de"
            | "du"
            | "des"
            | "und"
            | "von"
    )
}

fn title_part(text: &str) -> String {
    text.split_whitespace()
        .enumerate()
        .map(|(index, word)| {
            let lower = word.to_lowercase();
            let bare = lower.trim_matches(|c: char| !c.is_alphabetic());
            if index > 0 && connecting_word(bare) {
                return lower;
            }
            if word.len() > 1
                && word
                    .chars()
                    .all(|c| matches!(c, 'I' | 'V' | 'X' | 'L' | 'C' | 'D' | 'M'))
            {
                return word.to_owned();
            }
            let mut result = String::new();
            let mut first = true;
            for ch in lower.chars() {
                if first && ch.is_alphabetic() {
                    result.extend(ch.to_uppercase());
                    first = false;
                } else {
                    result.push(ch);
                }
            }
            result
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn name_case(text: &str, personal: bool) -> String {
    let mut result = Vec::new();
    for (i, word) in text.split_whitespace().enumerate() {
        let lower = word.to_lowercase();
        let particle = personal
            && matches!(
                lower.as_str(),
                "van" | "von" | "der" | "den" | "de" | "del" | "da" | "di" | "du" | "la"
            );
        let connector =
            !personal && i > 0 && connecting_word(lower.trim_matches(|c: char| !c.is_alphabetic()));
        if particle || connector {
            result.push(lower);
            continue;
        }
        let mut formatted = String::new();
        for segment in word.split_inclusive(['-', '’', '\'', '.']) {
            let letters = segment.trim_matches(|c: char| !c.is_alphabetic());
            let mixed = letters.chars().skip(1).any(char::is_uppercase)
                && letters.chars().any(char::is_lowercase);
            let acronym = !personal
                && letters.chars().count() <= 4
                && letters.chars().all(char::is_uppercase)
                && !text
                    .chars()
                    .filter(|c| c.is_alphabetic())
                    .all(char::is_uppercase);
            if mixed
                || acronym
                || segment.starts_with(|c: char| c.is_ascii_digit())
                || matches!(
                    letters,
                    "PWN" | "PAN" | "MIT" | "USA" | "UK" | "US" | "ISBN"
                )
            {
                formatted.push_str(segment);
            } else {
                formatted.push_str(&title_part(segment));
            }
        }
        result.push(formatted);
    }
    result.join(" ")
}

pub(super) fn recover_family_name(p: &mut serde_json::Value, evidence: &str) {
    let first = p["firstName"].as_str().unwrap_or("").trim();
    let last = p["lastName"].as_str().unwrap_or("").trim();
    if first.is_empty() || last.chars().count() != 2 || !last.ends_with('.') {
        return;
    }
    let mut candidates = std::collections::BTreeSet::new();
    let words: Vec<_> = evidence.split_whitespace().collect();
    let given: Vec<_> = first.split_whitespace().collect();
    for (i, names) in words.windows(given.len()).enumerate() {
        if !names.iter().zip(&given).all(|(a, b)| {
            a.trim_matches(|c: char| !c.is_alphabetic())
                .eq_ignore_ascii_case(b)
        }) {
            continue;
        }
        let pos = i + given.len();
        let Some(token) = words.get(pos) else {
            continue;
        };
        let Some(prefix) = token.get(..last.len()) else {
            continue;
        };
        if !prefix.eq_ignore_ascii_case(last) {
            continue;
        }
        let suffix = &token[last.len()..];
        let family = if suffix.is_empty() {
            words.get(pos + 1).copied().unwrap_or("")
        } else {
            suffix
        };
        let family = family.trim_end_matches([',', ';', ':', ')', '.']);
        if family.starts_with(char::is_uppercase)
            && family.chars().filter(|c| c.is_alphabetic()).count() > 1
            && family
                .chars()
                .all(|c| c.is_alphabetic() || matches!(c, '-' | '’' | '\''))
        {
            candidates.insert(name_case(family, true));
        }
    }
    if candidates.len() == 1 {
        p["lastName"] = json!(format!("{last} {}", candidates.first().unwrap()));
    }
}

pub(super) fn normalize_person(p: &mut serde_json::Value) {
    if p["institution"].as_bool() == Some(true) {
        if let Some(name) = p["name"].as_str() {
            p["name"] = json!(name_case(name, false));
        }
        return;
    }
    let mut first = p["firstName"].as_str().unwrap_or("").trim().to_owned();
    let mut last = p["lastName"].as_str().unwrap_or("").trim();
    if first.is_empty()
        && last.is_empty()
        && let Some(name) = p["name"].as_str()
    {
        let (given, family) = name
            .split_once(',')
            .map(|(l, f)| (f, l))
            .unwrap_or_else(|| {
                name.trim()
                    .rsplit_once(char::is_whitespace)
                    .unwrap_or(("", name))
            });
        first = given.trim().to_owned();
        last = family.trim();
    }
    // Both "M. Hope" and the PDF extraction "M.Hope" occur in bylines.
    while let Some(initial) = last.chars().next().filter(|c| c.is_alphabetic()) {
        let Some(rest) = last[initial.len_utf8()..].strip_prefix('.') else {
            break;
        };
        let rest = rest.trim_start();
        if !rest
            .chars()
            .take_while(|c| !c.is_whitespace())
            .any(char::is_alphabetic)
            || !rest
                .split_whitespace()
                .any(|w| w.trim_matches('.').chars().count() > 1)
        {
            break;
        }
        if !first.is_empty() {
            first.push(' ');
        }
        first.extend(initial.to_uppercase());
        first.push('.');
        last = rest;
    }
    let family = name_case(last, true);
    p.as_object_mut().unwrap().remove("name");
    p["firstName"] = json!(name_case(&first, true));
    p["lastName"] = json!(family);
}

fn folded_stem(word: &str) -> String {
    let folded = crate::query::fold(word);
    let trimmed = folded.trim_matches(|c: char| !c.is_alphanumeric());
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() >= 6 {
        chars[..chars.len() - 2].iter().collect()
    } else if chars.len() >= 4 {
        chars[..chars.len() - 1].iter().collect()
    } else {
        trimmed.to_owned()
    }
}

fn person_grounded(first: &str, last: &str, words: &[String]) -> bool {
    let last_tokens: Vec<String> = last
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() > 1)
        .map(folded_stem)
        .collect();
    if last_tokens.is_empty() {
        return false;
    }
    let first_tokens: Vec<String> = first
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(folded_stem)
        .collect();
    let matches_token = |word: &str, stem: &str| {
        if stem.chars().count() == 1 {
            word.starts_with(stem)
        } else {
            word.starts_with(stem) && word.chars().count() <= stem.chars().count() + 5
        }
    };
    words.iter().enumerate().any(|(i, w)| {
        if !last_tokens.iter().any(|stem| matches_token(w, stem)) {
            return false;
        }
        if first_tokens.is_empty() {
            return true;
        }
        let start = i.saturating_sub(3);
        let end = (i + 4).min(words.len());
        words[start..end].iter().enumerate().any(|(offset, near)| {
            start + offset != i && first_tokens.iter().any(|stem| matches_token(near, stem))
        })
    })
}

pub(super) fn year_only(raw: &str) -> String {
    let mut year = String::new();
    let mut digits = String::new();
    let mut flush = |digits: &mut String| {
        if digits.len() == 4
            && let Ok(n) = digits.parse::<u16>()
            && (1000..=2999).contains(&n)
        {
            year = digits.clone();
        }
        digits.clear();
    };
    for c in raw.chars() {
        if c.is_ascii_digit() {
            digits.push(c);
        } else if !digits.is_empty() {
            flush(&mut digits);
        }
    }
    if !digits.is_empty() {
        flush(&mut digits);
    }
    year
}

fn roman_edition(token: &str) -> Option<u32> {
    let trimmed = token.trim_matches(|c: char| !c.is_alphabetic());
    if trimmed.is_empty() {
        return None;
    }
    // Single-letter Roman numerals must stay uppercase so Polish conjunction "i" is not read as 1.
    if trimmed.chars().count() == 1 && !trimmed.chars().all(char::is_uppercase) {
        return None;
    }
    match trimmed.to_ascii_uppercase().as_str() {
        "I" => Some(1),
        "II" => Some(2),
        "III" => Some(3),
        "IV" => Some(4),
        "V" => Some(5),
        "VI" => Some(6),
        "VII" => Some(7),
        "VIII" => Some(8),
        "IX" => Some(9),
        "X" => Some(10),
        "XI" => Some(11),
        "XII" => Some(12),
        "XIII" => Some(13),
        "XIV" => Some(14),
        "XV" => Some(15),
        "XVI" => Some(16),
        "XVII" => Some(17),
        "XVIII" => Some(18),
        "XIX" => Some(19),
        "XX" => Some(20),
        _ => None,
    }
}

fn word_edition(token: &str) -> Option<u32> {
    let folded = crate::query::fold(token);
    let bare = folded.trim_matches(|c: char| !c.is_alphabetic());
    match bare {
        "pierwsze" | "pierwszy" | "pierwsza" | "first" => Some(1),
        "drugie" | "drugi" | "druga" | "second" => Some(2),
        "trzecie" | "trzeci" | "trzecia" | "third" => Some(3),
        "czwarte" | "czwarty" | "czwarta" | "fourth" => Some(4),
        "piate" | "piaty" | "piata" | "fifth" => Some(5),
        "szoste" | "szosty" | "szosta" | "sixth" => Some(6),
        "siodme" | "siodmy" | "siodma" | "seventh" => Some(7),
        "osme" | "osmy" | "osma" | "eighth" => Some(8),
        "dziewiate" | "dziewiaty" | "dziewiata" | "ninth" => Some(9),
        "dziesiate" | "dziesiaty" | "dziesiata" | "tenth" => Some(10),
        _ => None,
    }
}

pub(super) fn edition_number(raw: &str) -> String {
    let mut digits = String::new();
    for c in raw.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_digit() {
            digits.push(c);
        } else if !digits.is_empty() {
            if let Ok(n) = digits.parse::<u32>()
                && (1..=99).contains(&n)
            {
                return n.to_string();
            }
            digits.clear();
        }
    }
    for token in raw.split(|c: char| c.is_whitespace() || matches!(c, '/' | ',' | ';' | '(' | ')'))
    {
        if let Some(n) = roman_edition(token).or_else(|| word_edition(token)) {
            return n.to_string();
        }
    }
    String::new()
}

pub(super) fn check_book_evidence(d: &mut Draft, text: &str) {
    if matches!(d.book_source, Some(super::BookSource::Other)) {
        return;
    }
    let words = |s: &str| {
        s.split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_lowercase)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let evidence = format!(" {} ", words(text));
    let folded_words: Vec<String> = crate::query::fold(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect();
    let present = |s: &str| !s.trim().is_empty() && evidence.contains(&format!(" {} ", words(s)));
    let mut lines = text
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .peekable();
    let mut seen = Vec::new();
    while let Some(line) = lines.next() {
        // A standalone volume designation often separates the collective and part titles.
        if matches!(d.book_source, Some(super::BookSource::TitlePage))
            && let Some(number) = line.to_lowercase().strip_prefix("volume").map(str::trim)
            && !number.is_empty()
            && number
                .chars()
                .all(|c| c.is_ascii_digit() || c.is_whitespace() || "()ivxlcdm".contains(c))
            && let Some(title) = d.fields.get_mut("title")
            && let Some(index) = title.value.char_indices().map(|(i, _)| i).find(|&i| {
                title
                    .value
                    .get(i..i + line.len())
                    .is_some_and(|s| s.eq_ignore_ascii_case(line))
            })
        {
            let main = title.value[..index].trim_end_matches([' ', ',', ':', '.']);
            let part = title.value[index + line.len()..].trim_start_matches([' ', ',', ':', '.']);
            if !main.is_empty() {
                title.value = if part.is_empty() {
                    main.to_owned()
                } else {
                    format!("{main}: {part}")
                };
            }
        }
        if line.eq_ignore_ascii_case("edited by") {
            if let Some(name) = lines.peek() {
                let parts: Vec<_> = name.split_whitespace().collect();
                if let [first, last] = parts.as_slice()
                    && parts
                        .iter()
                        .all(|w| w.chars().count() > 1 && w.chars().all(char::is_alphabetic))
                    && let Some(p) = d.creators.iter_mut().find(|p| {
                        p["creatorType"] == "editor"
                            && [p["firstName"].as_str(), p["lastName"].as_str()]
                                .into_iter()
                                .flatten()
                                .any(|s| s.eq_ignore_ascii_case(first))
                    })
                {
                    p["firstName"] = json!(name_case(first, true));
                    p["lastName"] = json!(name_case(last, true));
                }
            }
            if matches!(d.book_source, Some(super::BookSource::TitlePage)) {
                for key in ["title", "subtitle"] {
                    if let Some(f) = d.fields.get_mut(key) {
                        f.source_rank = 3;
                    }
                }
            }
        }
        if let Some(value) = line.to_lowercase().strip_prefix("volume").map(str::trim)
            && value.starts_with(|c: char| c.is_ascii_digit())
            && value
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '(' | ')' | ' '))
        {
            d.fields.insert(
                "volume".into(),
                super::Field {
                    value: value.to_owned(),
                    source: format!(
                        "{} · {line}",
                        text.lines()
                            .find(|l| l.trim().starts_with("PDF page"))
                            .unwrap_or("")
                            .trim()
                    ),
                    source_rank: 4,
                    ..Default::default()
                },
            );
        }
    }
    d.creators.retain(|p| {
        let name = p["name"].as_str();
        let first = p["firstName"].as_str().unwrap_or("");
        let last = p["lastName"].as_str().unwrap_or("");
        let grounded = name.map_or_else(
            || {
                last.chars().filter(|c| c.is_alphabetic()).count() > 1
                    && (present(&format!("{first} {last}"))
                        || present(&format!("{last} {first}"))
                        || person_grounded(first, last, &folded_words))
            },
            present,
        );
        if grounded && !seen.contains(p) {
            seen.push(p.clone());
            true
        } else {
            false
        }
    });
    if d.creators.is_empty() {
        d.creator_source.clear();
    }
}

pub(super) fn finish(d: &mut Draft) {
    let subtitle = d
        .fields
        .remove("subtitle")
        .map(|f| f.value)
        .unwrap_or_default();
    for key in ["title", "bookTitle"] {
        if let Some(f) = d.fields.get_mut(key) {
            let mut parts: Vec<String> = f
                .value
                .split(':')
                .filter(|s| !s.trim().is_empty())
                .map(title_part)
                .collect();
            if key == "title" && !subtitle.trim().is_empty() {
                let sub = title_part(&subtitle);
                if let Some(main) = parts.last_mut()
                    && main.to_lowercase().ends_with(&sub.to_lowercase())
                    && let Some((cut, _)) = main.char_indices().rev().nth(sub.chars().count() - 1)
                    && (cut == 0 || !main[..cut].ends_with(char::is_alphanumeric))
                {
                    *main = main[..cut]
                        .trim_end_matches([' ', '-', '–', '—', '.'])
                        .to_owned();
                }
                parts.retain(|p| !p.is_empty());
                parts.push(sub);
            }
            f.value = parts.join(": ");
        }
    }
    for key in ["publicationTitle", "publisher", "place", "series"] {
        if let Some(field) = d.fields.get_mut(key) {
            field.value = name_case(&field.value, false);
        }
    }
    if let Some(field) = d.fields.get_mut("edition") {
        field.value = edition_number(&field.value);
        if field.value.is_empty() {
            d.fields.remove("edition");
        }
    }
    if let Some(field) = d.fields.get_mut("date") {
        field.value = year_only(&field.value);
        if field.value.is_empty() {
            d.fields.remove("date");
        }
    }
    for p in &mut d.creators {
        normalize_person(p);
    }
}

pub(super) fn isbn_context(text: &str, number: &str) -> Option<String> {
    let needle: String = number
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, 'X' | 'x'))
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if !matches!(needle.len(), 10 | 13) {
        return None;
    }
    let mut page = None;
    for line in text.lines() {
        if let Some(n) = line
            .strip_prefix("PDF page ")
            .and_then(|s| s.strip_suffix(':'))
            .and_then(|s| s.parse::<usize>().ok())
        {
            page = Some(n);
            continue;
        }
        for (start, ch) in line.char_indices() {
            if ch != needle.as_bytes()[0] as char {
                continue;
            }
            let mut count = 0;
            for (offset, c) in line[start..].char_indices() {
                if c.is_whitespace() || matches!(c, '-' | '–' | '‑') {
                    continue;
                }
                if c.to_ascii_uppercase() != needle.as_bytes()[count] as char {
                    break;
                }
                count += 1;
                if count == needle.len() {
                    let before = line[..start]
                        .chars()
                        .rev()
                        .take(50)
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect::<String>();
                    let end = start + offset + c.len_utf8();
                    let after: String = line[end..].chars().take(50).collect();
                    return Some(format!(
                        "{} · {before}{}{after}",
                        page.map_or_else(|| "Wklejony tekst".into(), |n| format!("Strona {n}")),
                        &line[start..end]
                    ));
                }
            }
        }
    }
    None
}

pub(super) fn capture(field: &mut Field, text: &str, images: &[(usize, Vec<u8>)]) {
    if field.value.trim().is_empty() {
        return;
    }
    field.read_value = field.value.clone();
    if let Some(snippet) = isbn_context(text, &field.value) {
        field.snippet = snippet;
    }
    if field.snippet.is_empty() && !text.is_empty() {
        field.unverified_text = text.to_owned();
    }
    if let Some((page, png)) = images.first() {
        field.scan = Some((*page, png.clone()));
    }
}
