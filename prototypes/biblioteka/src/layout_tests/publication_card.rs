use super::*;

#[test]
fn accessible_publication_row_opens_its_named_card() -> anyhow::Result<()> {
    use egui::accesskit::{Action, ActionRequest, Role, Toggled};

    let dir = tempfile::tempdir()?;
    let path = dir.path().join("demo.db");
    let mut app = Browser::new(
        Ok(Library::open(&path, true)?),
        true,
        settings::Layout::load(dir.path().join("settings.json")),
    )?;
    let ctx = egui::Context::default();
    catalog::theme(&ctx);
    ctx.enable_accesskit();
    let tree = |app: &mut Browser, events| {
        frame(&ctx, app, events)
            .platform_output
            .accesskit_update
            .unwrap()
    };
    let title = "Warsztat bibliografa";
    tree(&mut app, vec![]);
    let before = tree(&mut app, vec![]);
    let (row_id, row) = before
        .nodes
        .iter()
        .find(|(_, node)| node.role() == Role::Button && node.label() == Some(title))
        .expect("brak nazwanego wiersza publikacji w drzewie dostępności");
    assert!(row.supports_action(Action::Click));
    assert!(before.nodes.iter().any(|(_, node)| node.role() == Role::Button && node.label() == Some("Cała biblioteka")));
    assert!(
        before
            .nodes
            .iter()
            .any(|(_, node)| node.label() == Some("Sortuj według: Tytuł"))
    );
    tree(
        &mut app,
        vec![egui::Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target: *row_id,
            data: None,
        })],
    );
    assert_eq!(app.selection.active(), Some("A"));
    let after = tree(&mut app, vec![]);
    assert!(
        after
            .nodes
            .iter()
            .any(|(id, node)| id == row_id && node.toggled() == Some(Toggled::True))
    );
    assert!(after.nodes.iter().any(|(id, node)| id != row_id
        && node.role() == Role::Button
        && node.label() == Some("Tytuł: Warsztat bibliografa")
        && node.description() == Some("Edytuj pole")));
    Ok(())
}

#[test]
fn card_tags_filter_and_remove_without_resizing_the_card() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("demo.db");
    Library::open(&path, true)?;
    let db = changes::database(&path)?;
    let old = changes::data(&db, "A")?;
    let mut book = old.clone();
    book["title"] =
        serde_json::json!("The Neuropsychological Basis of Religions, or Why God Won't Go Away");
    let previous_tag = "Długa nazwa tagu zawierająca więcej tekstu niż mieści się na karcie";
    book["tags"] =
        serde_json::json!([{"tag":"religia","type":1},{"tag":"mózg"},{"tag":previous_tag}]);
    changes::save(&path, &old, book)?;
    let mut app = Browser::new(
        Ok(Library::open(&path, true)?),
        true,
        settings::Layout::load(dir.path().join("settings.json")),
    )?;
    let ctx = egui::Context::default();
    catalog::theme(&ctx);
    let draw = |app: &mut Browser, events| draw(&ctx, app, events);
    let click = |app: &mut Browser, pos| click(&ctx, app, pos);
    draw(&mut app, vec![]);
    let empty = draw(&mut app, vec![]);
    assert!(empty["Szukaj publikacji…"].top() < empty["Biblioteka (3)"].top());
    app.selection.open_card("A".into());
    let active = draw(&mut app, vec![]);
    assert!(!empty.contains_key("Karta publikacji") && !active.contains_key("Karta publikacji"));
    assert_eq!(empty["Data dodania"], active["Data dodania"]);
    assert!((active["religia"].top() - active["mózg"].top()).abs() < 1.);
    app.search.select_tag(previous_tag.into());
    let tagged = draw(&mut app, vec![]);
    click(&mut app, tagged["religia"].center());
    let filtered = draw(&mut app, vec![]);
    assert!(app.search.view.selected.contains(previous_tag));
    assert!(app.search.view.selected.contains("religia"));
    assert!(filtered.contains_key("Biblioteka (1)") && filtered.contains_key("Wyczyść tagi"));
    let hovered = draw(
        &mut app,
        vec![egui::Event::PointerMoved(filtered["mózg"].center())],
    );
    let x = hovered["×"].center();
    assert!((x.y - filtered["mózg"].center().y).abs() < 4.);
    click(&mut app, x);
    let updated = draw(&mut app, vec![]);
    assert!(!updated.contains_key("mózg"));
    assert!(updated.contains_key("Biblioteka (1)"));
    let tags = changes::data(&db, "A")?["tags"].clone();
    assert_eq!(tags.as_array().unwrap().len(), 2);
    assert_eq!(tags[0], serde_json::json!({"tag":"religia","type":1}));
    assert_eq!(
        changes::history(&db, "A")?[0]["tags"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    Ok(())
}

#[test]
fn card_tag_from_special_view_starts_a_filter_in_library_or_trash() -> anyhow::Result<()> {
    for (scope, trashed, expected, heading) in [
        (Scope::Problems, false, Scope::All, "Biblioteka (1)"),
        (Scope::Duplicates, true, Scope::Trash, "Kosz (1)"),
    ] {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("demo.db");
        Library::open(&path, true)?;
        let db = changes::database(&path)?;
        let old = changes::data(&db, "A")?;
        let mut book = old.clone();
        book["tags"] = serde_json::json!([{"tag": "źródła"}]);
        if trashed {
            book["deleted"] = serde_json::json!(1);
        }
        changes::save(&path, &old, book)?;
        let mut app = Browser::new(
            Ok(Library::open(&path, true)?),
            true,
            settings::Layout::load(dir.path().join("settings.json")),
        )?;
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        app.scope = scope;
        app.selection.open_card("A".into());
        app.search.submit_query("poprzednie zapytanie", false);
        app.search.select_tag("inny tag".into());

        draw(&ctx, &mut app, vec![]);
        let card = draw(&ctx, &mut app, vec![]);
        click(&ctx, &mut app, card["źródła"].center());
        let filtered = draw(&ctx, &mut app, vec![]);
        assert!(app.scope == expected);
        assert!(filtered.contains_key(heading));
        assert_eq!(app.search.view.selected, ["źródła".to_owned()].into());
        assert_eq!(app.selection.active(), Some("A"));
    }
    Ok(())
}

#[test]
fn delete_trashes_only_the_card_and_restore_reopens_the_number_issue() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("demo.db");
    let mut lib = Library::open(&path, true)?;
    let db = changes::database(&path)?;
    for id in ["A", "B"] {
        let old = changes::data(&db, id)?;
        let mut numbered = old.clone();
        numbered["archiveLocation"] = serde_json::json!("0042");
        changes::save(&path, &old, numbered)?;
    }
    std::fs::write(dir.path().join("0042.pdf"), b"material")?;
    lib.materials.configure(&path, dir.path())?;
    let mut app = Browser::new(
        Ok(Library::open(&path, true)?),
        true,
        settings::Layout::load(dir.path().join("settings.json")),
    )?;
    let ctx = egui::Context::default();
    catalog::theme(&ctx);
    let draw = |app: &mut Browser, events| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1000., 650.),
                )),
                events,
                ..Default::default()
            },
            |ctx| app.show(ctx),
        )
        .shapes
    };
    let delete = || egui::Event::Key {
        key: egui::Key::Delete,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    };
    app.scope = Scope::Problems;
    let rows = app.library.as_ref().unwrap().rows(&app.scope);
    app.selection.click("A", &rows, egui::Modifiers::NONE);
    app.selection.click("B", &rows, egui::Modifiers::CTRL);
    app.selection.open_card("A".into());
    assert_eq!(rows.len(), 2);
    let old = changes::data(&db, "C")?;
    let mut revised = old.clone();
    revised["title"] = serde_json::json!("Nowy tytuł C");
    changes::save(&path, &old, revised)?;
    app.dirty = true;
    let shapes = draw(&mut app, vec![]);
    assert!(
        app.library
            .as_ref()
            .unwrap()
            .publications
            .iter()
            .any(|p| p.id == "C" && p.title == "Nowy tytuł C")
    );
    assert_eq!(app.selection.active(), Some("A"));
    assert_eq!(app.selection.keys(), ["A", "B"]);
    let titles: Vec<_> = shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(t)
                if t.pos.x < 730.
                    && matches!(
                        t.galley.text(),
                        "Warsztat bibliografa" | "Reading across collections"
                    ) =>
            {
                Some(t.pos)
            }
            _ => None,
        })
        .collect();
    assert_eq!(titles.len(), 2);
    assert!((titles[0].y - titles[1].y).abs() < 2. && (titles[0].x - titles[1].x).abs() > 100.);
    draw(&mut app, vec![delete()]);
    draw(&mut app, vec![]);
    let lib = app.library.as_ref().unwrap();
    assert_eq!(lib.trash.len(), 1);
    assert!(lib.trash.contains_key("A"));
    assert!(lib.rows(&Scope::Problems).is_empty());
    assert!(app.selection.active().is_none());
    assert!(app.selection.keys().is_empty());
    assert_eq!(lib.materials.orphans().count(), 0);
    assert_eq!(std::fs::read(dir.path().join("0042.pdf"))?, b"material");
    app.scope = Scope::Trash;
    app.selection.restore("A", &Default::default());
    draw(&mut app, vec![delete()]);
    let old = changes::data(&db, "A")?;
    assert_eq!(old["deleted"], 1);
    let mut restored = old.clone();
    restored.as_object_mut().unwrap().remove("deleted");
    changes::save(&path, &old, restored)?;
    app.dirty = true;
    draw(&mut app, vec![]);
    assert_eq!(
        app.library.as_ref().unwrap().rows(&Scope::Problems).len(),
        2
    );
    assert!(app.selection.active().is_none() && app.selection.keys().is_empty());
    Ok(())
}

#[test]
fn card_reserves_space_before_selection_and_after_clear() -> anyhow::Result<()> {
    for width in [840., 1240.] {
        let dir = tempfile::tempdir()?;
        let mut lib = Library::open(&dir.path().join("demo.db"), true)?;
        let file = dir.path().join("0042.pdf");
        std::fs::write(&file, pdf::tests::fixture())?;
        lib.materials.files.insert(42, vec![file]);
        lib.materials
            .numbers
            .insert("A".into(), materials::Number::Valid(42));
        let mut app = Browser::new(
            Ok(lib),
            true,
            settings::Layout::load(dir.path().join("settings.json")),
        )?;
        let ctx = egui::Context::default();
        catalog::theme(&ctx);
        let render = |app: &mut Browser, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 600.),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| app.show(ctx),
            )
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) if s.clip_rect.contains(t.pos) => {
                    Some((t.galley.text().to_owned(), t.pos))
                }
                _ => None,
            })
            .collect::<BTreeMap<_, _>>()
        };
        let click = |app: &mut Browser, pos| {
            for pressed in [true, false] {
                render(
                    app,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        };
        render(&mut app, vec![]);
        let empty = render(&mut app, vec![]);
        let panel_width = || {
            egui::containers::panel::PanelState::load(&ctx, egui::Id::new("details"))
                .unwrap()
                .rect
                .width()
        };
        let empty_width = panel_width();
        let header = empty["Autorzy"];
        let date = empty["Data dodania"];
        assert!(date.x + 76. < header.x);
        click(&mut app, empty["Warsztat bibliografa"] + egui::vec2(4., 6.));
        let selected = render(&mut app, vec![]);
        assert_eq!(app.selection.active(), Some("A"));
        assert!(!selected.contains_key("Karta publikacji"));
        assert_eq!(panel_width(), empty_width);
        assert_eq!(selected["Data dodania"], date);
        assert!(selected.contains_key("0042.pdf"));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !render(&mut app, vec![]).contains_key("Liczba stron") {
            assert!(std::time::Instant::now() < deadline, "brak metadanych PDF");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let arrow = |app: &mut Browser, key| {
            for pressed in [true, false] {
                render(
                    app,
                    vec![egui::Event::Key {
                        key,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    }],
                );
            }
        };
        for (key, expected) in [
            (egui::Key::ArrowDown, "C"),
            (egui::Key::ArrowDown, "C"),
            (egui::Key::ArrowUp, "A"),
            (egui::Key::ArrowUp, "B"),
            (egui::Key::ArrowUp, "B"),
        ] {
            arrow(&mut app, key);
            assert_eq!(app.selection.active(), Some(expected));
            assert_eq!(app.selection.keys(), [expected]);
        }
        assert!(render(&mut app, vec![]).contains_key("Studia Przykładowe"));
        assert!(render(&mut app, vec![]).contains_key("Brak powiązanego pliku PDF."));
        let current = render(&mut app, vec![]);
        click(&mut app, current["×"] + egui::vec2(3., 6.));
        arrow(&mut app, egui::Key::ArrowDown);
        let cleared = render(&mut app, vec![]);
        assert!(app.selection.active().is_none() && app.selection.keys().is_empty());
        assert_eq!(panel_width(), empty_width);
        assert_eq!(cleared["Autorzy"], empty["Autorzy"]);
        assert_eq!(cleared["Data dodania"], date);
        let handle = egui::Id::new("pdf_metadata_bar").with("__resize");
        let edge = ctx.read_response(handle).unwrap().rect;
        assert_eq!(edge.width(), width);
        let start = edge.center();
        let end = egui::pos2(start.x, 460.);
        for (pos, pressed) in [
            (start, Some(true)),
            (end, None),
            (end, None),
            (end, Some(false)),
        ] {
            let mut events = vec![egui::Event::PointerMoved(pos)];
            if let Some(pressed) = pressed {
                events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                });
            }
            render(&mut app, events);
        }
        app.layout.save();
        let saved = settings::Layout::load(dir.path().join("settings.json"));
        assert!((saved.value.pdf_metadata_height - 140.).abs() < 0.5);
        let reopened = egui::Context::default();
        catalog::theme(&reopened);
        app.layout = saved;
        let _ = reopened.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, 600.),
                )),
                ..Default::default()
            },
            |ctx| app.show(ctx),
        );
        let restored_edge = reopened.read_response(handle).unwrap().rect;
        assert_eq!(restored_edge.width(), width);
        assert!((restored_edge.center().y - end.y).abs() < 0.5);
        app.library.as_mut().unwrap().visible[..8].fill(true);
        render(&mut app, vec![]);
        let pointer = date + egui::vec2(-40., 40.);
        render(
            &mut app,
            vec![
                egui::Event::PointerMoved(pointer),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(-1600., 0.),
                    modifiers: Default::default(),
                },
            ],
        );
        let mut scrolled = render(&mut app, vec![]);
        for _ in 0..15 {
            scrolled = render(&mut app, vec![]);
        }
        assert!(scrolled["DOI"].x < header.x);
    }
    Ok(())
}

#[test]
fn applying_search_clears_a_hidden_card_before_delete() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("demo.db");
    let mut app = Browser::new(
        Ok(Library::open(&path, true)?),
        true,
        settings::Layout::load(dir.path().join("settings.json")),
    )?;
    let ctx = egui::Context::default();
    catalog::theme(&ctx);
    draw(&ctx, &mut app, vec![]);
    let screen = draw(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, screen["Warsztat bibliografa"].center());
    let card = draw(&ctx, &mut app, vec![]);
    assert_eq!(app.selection.active(), Some("A"));
    click(&ctx, &mut app, card["Szukaj publikacji…"].center());
    draw(&ctx, &mut app, vec![egui::Event::Text("Indeksy".into())]);
    assert_eq!(app.selection.active(), Some("A"));
    let key = |key, pressed| egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Default::default(),
    };
    draw(&ctx, &mut app, vec![key(egui::Key::Enter, true)]);
    let screen = draw(&ctx, &mut app, vec![key(egui::Key::Enter, false)]);
    assert!(screen.contains_key("Biblioteka (1)") && screen.contains_key("Indeksy rzeczowe"));
    assert!(!screen.contains_key("Warsztat bibliografa"));
    assert!(app.selection.active().is_none() && app.selection.ids.is_empty());
    draw(&ctx, &mut app, vec![key(egui::Key::Delete, true)]);
    draw(&ctx, &mut app, vec![key(egui::Key::Delete, false)]);
    assert!(Library::open(&path, true)?.trash.is_empty());
    Ok(())
}

#[test]
fn tag_filter_keeps_only_matching_members_of_a_selection() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let mut app = Browser::new(
        Ok(Library::open(&dir.path().join("demo.db"), true)?),
        true,
        settings::Layout::load(dir.path().join("settings.json")),
    )?;
    let ctx = egui::Context::default();
    catalog::theme(&ctx);
    let lib = app.library.as_ref().unwrap();
    let rows = lib.rows(&Scope::All);
    app.selection.click("B", &rows, egui::Modifiers::NONE);
    app.selection.click("A", &rows, egui::Modifiers::CTRL);
    app.search.select_tag("bibliografia".into());
    draw(&ctx, &mut app, vec![]);
    assert_eq!(app.selection.active(), Some("A"));
    assert_eq!(app.selection.keys(), ["A"]);
    Ok(())
}

#[test]
fn saving_a_new_record_reveals_it_after_a_conflicting_search() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("demo.db");
    let mut app = Browser::new(
        Ok(Library::open(&path, true)?),
        true,
        settings::Layout::load(dir.path().join("settings.json")),
    )?;
    let ctx = egui::Context::default();
    catalog::theme(&ctx);
    app.scope = Scope::Collection("K".into());
    app.search.submit_query("poprzednie kryterium", false);
    app.search.select_tag("bibliografia".into());
    let lib = app.library.as_ref().unwrap();
    app.sort = Some((0, true));
    for n in 1..=24 {
        changes::create(
            &path,
            "book",
            &format!("Książka {n:02}"),
            Some("K"),
            n,
            false,
            &lib.materials.files,
        )?;
    }
    let id = changes::create(
        &path,
        "book",
        "Ostatni nowy opis",
        Some("K"),
        25,
        false,
        &lib.materials.files,
    )?;
    app.editor.created = Some(id.clone());
    app.dirty = true;
    // Allow the table's animated scroll to reach the new row.
    for _ in 0..40 {
        draw(&ctx, &mut app, vec![]);
    }
    let screen = draw(&ctx, &mut app, vec![]);
    assert!(app.scope == Scope::Collection("K".into()));
    assert_eq!(app.selection.active(), Some(id.as_str()));
    assert_eq!(app.selection.keys(), [id]);
    assert!(
        app.search
            .matching_ids(app.library.as_ref().unwrap())
            .is_none()
    );
    assert!(
        screen["Ostatni nowy opis"].left() < screen["Data dodania"].left(),
        "utworzony wiersz powinien być widoczny w tabeli"
    );
    Ok(())
}
