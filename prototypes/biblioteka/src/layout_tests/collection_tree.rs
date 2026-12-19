use super::*;

#[test]
fn selected_publication_reveals_memberships_and_child_menu_uses_clicked_parent()
-> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("demo.db");
    let mut app = Browser::new(
        Ok(Library::open(&path, true)?),
        true,
        settings::Layout::load(dir.path().join("settings.json")),
    )?;
    let ctx = egui::Context::default();
    catalog::theme(&ctx);
    ctx.style_mut(|s| s.animation_time = 0.);
    draw(&ctx, &mut app, vec![]);
    let rows = draw(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, rows["Warsztat bibliografa"].center());
    let rows = draw(&ctx, &mut app, vec![]);
    let marks = |app: &mut Browser| {
        frame(&ctx, app, vec![])
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Rect(r) if r.fill == catalog::TEAL && r.rect.width() > 80. => {
                    Some(r.rect.center().y)
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let highlights = marks(&mut app);
    assert_eq!(highlights.len(), 2);
    for label in ["Bibliografia", "Metody badawcze"] {
        assert!(
            highlights
                .iter()
                .any(|y| (rows[label].center().y - y).abs() < 2.)
        );
    }
    let pos = rows["Bibliografia"].center();
    for pressed in [true, false] {
        draw(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    pressed,
                    button: egui::PointerButton::Secondary,
                    modifiers: Default::default(),
                },
            ],
        );
    }
    let menu = draw(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, menu["Utwórz podkolekcję"].center());
    let form = draw(&ctx, &mut app, vec![]);
    assert!(app.scope == Scope::All);
    assert!(form.contains_key("Nowa kolekcja"));
    assert!(
        form.keys()
            .any(|text| text.contains("Metody badawcze") && text.contains("Bibliografia"))
    );
    click(&ctx, &mut app, form["Anuluj"].center());
    assert_eq!(app.selection.active(), Some("A"));
    let rows = draw(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, rows["Indeksy rzeczowe"].center());
    assert!(marks(&mut app).is_empty());
    app.selection.clear();
    app.selection.open_card("B".into());
    assert_eq!(marks(&mut app).len(), 1);
    Ok(())
}

#[test]
fn arrows_navigate_visible_collections_and_return_to_table() -> anyhow::Result<()> {
    use egui::Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("demo.db");
    Library::open(&path, true)?;
    changes::database(&path)?.execute("INSERT INTO collection VALUES ('Z','Zbiór',NULL)", [])?;
    let mut app = Browser::new(
        Ok(Library::open(&path, true)?),
        true,
        settings::Layout::load(dir.path().join("settings.json")),
    )?;
    let ctx = egui::Context::default();
    catalog::theme(&ctx);
    ctx.style_mut(|s| s.animation_time = 0.);
    draw(&ctx, &mut app, vec![]);
    let rows = draw(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, rows["Metody badawcze"].center());
    let arrow = |app: &mut Browser, key| {
        for pressed in [true, false] {
            draw(
                &ctx,
                app,
                vec![egui::Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed,
                    repeat: false,
                    modifiers: Default::default(),
                }],
            );
        }
    };
    for (key, expected) in [
        (ArrowUp, "K"),
        (ArrowDown, "Z"),
        (ArrowDown, "Z"),
        (ArrowUp, "K"),
        (ArrowRight, "K"),
        (ArrowRight, "P"),
        (ArrowDown, "E"),
        (ArrowUp, "P"),
        (ArrowLeft, "K"),
        (ArrowLeft, "K"),
        (ArrowDown, "Z"),
        (ArrowUp, "K"),
    ] {
        arrow(&mut app, key);
        assert!(
            app.scope == Scope::Collection(expected.into()),
            "{key:?} → {expected}"
        );
    }
    let rows = draw(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, rows["Reading across collections"].center());
    assert_eq!(app.selection.active(), Some("B"));
    arrow(&mut app, ArrowDown);
    assert!(app.scope == Scope::Collection("K".into()));
    assert_eq!(app.selection.active(), Some("A"));
    let rows = draw(&ctx, &mut app, vec![]);
    click(&ctx, &mut app, rows["Metody badawcze"].center());
    arrow(&mut app, ArrowDown);
    // Publication A revealed this child when the table selection moved to it.
    assert!(app.scope == Scope::Collection("P".into()));
    Ok(())
}

#[test]
fn collection_outline_follows_drag_and_disappears_after_drop() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("demo.db");
    let mut app = Browser::new(
        Ok(Library::open(&path, true)?),
        true,
        settings::Layout::load(dir.path().join("settings.json")),
    )?;
    app.initially_open_collections.push("K".into());
    let ctx = egui::Context::default();
    catalog::theme(&ctx);
    draw(&ctx, &mut app, vec![]);
    let rows = draw(&ctx, &mut app, vec![]);
    let from = rows["Reading across collections"].center();
    let parent = rows["Metody badawcze"].center();
    let child = rows["Do przeczytania"].center();
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        pressed,
        button: egui::PointerButton::Primary,
        modifiers: Default::default(),
    };
    let start_drag = |app: &mut Browser, pos| {
        draw(
            &ctx,
            app,
            vec![egui::Event::PointerMoved(pos), button(pos, true)],
        );
        draw(
            &ctx,
            app,
            vec![egui::Event::PointerMoved(pos + egui::vec2(12., 0.))],
        );
    };
    start_drag(&mut app, from);
    let outlines = |frame: egui::FullOutput| {
        frame
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Rect(r) if r.stroke == egui::Stroke::new(2.0_f32, catalog::TEAL) => {
                    Some(r.rect)
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    for (pos, target) in [
        (parent, Some(parent)),
        (child, Some(child)),
        (from, None),
        (child, Some(child)),
    ] {
        let output = frame(&ctx, &mut app, vec![egui::Event::PointerMoved(pos)]);
        for label in ["Reading across collections", "2025"] {
            let texts: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t)
                        if t.galley.text() == label && s.clip_rect.contains(t.pos) =>
                    {
                        Some(t)
                    }
                    _ => None,
                })
                .collect();
            assert!(texts.len() >= 2, "{label}");
            let preview = texts.last().unwrap();
            assert!((pos.y + 12. ..pos.y + 56.).contains(&preview.pos.y));
            assert!(preview.fallback_color.a() < 255, "{label}");
        }
        let rects = outlines(output);
        assert_eq!(rects.len(), usize::from(target.is_some()));
        if let Some(target) = target {
            assert!(rects[0].contains(target));
        }
    }
    let db = changes::database(&path)?;
    assert!(changes::history(&db, "B")?.is_empty());
    draw(&ctx, &mut app, vec![button(child, false)]);
    let finished = frame(&ctx, &mut app, vec![]);
    assert!(egui::DragAndDrop::payload::<catalog::DraggedPublications>(&ctx).is_none());
    assert!(outlines(finished).is_empty());
    assert_eq!(
        changes::data(&db, "B")?["collections"],
        serde_json::json!(["K", "E"])
    );
    let publications = app.library.as_ref().unwrap().rows(&Scope::All);
    app.selection
        .click("C", &publications, egui::Modifiers::NONE);
    app.selection
        .click("B", &publications, egui::Modifiers::CTRL);
    let rows = draw(&ctx, &mut app, vec![]);
    let from = rows["Reading across collections"].center();
    let bibliography = rows["Bibliografia"].center();
    start_drag(&mut app, from);
    draw(
        &ctx,
        &mut app,
        vec![egui::Event::PointerMoved(bibliography)],
    );
    assert!(egui::DragAndDrop::payload::<catalog::DraggedPublications>(&ctx).is_some());
    let canceled = frame(
        &ctx,
        &mut app,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert!(outlines(canceled).is_empty());
    assert!(egui::DragAndDrop::payload::<catalog::DraggedPublications>(&ctx).is_none());
    draw(&ctx, &mut app, vec![button(bibliography, false)]);
    assert_eq!(
        changes::data(&db, "B")?["collections"],
        serde_json::json!(["K", "E"])
    );
    assert_eq!(
        changes::data(&db, "C")?["collections"],
        serde_json::json!([])
    );

    start_drag(&mut app, from);
    draw(
        &ctx,
        &mut app,
        vec![egui::Event::PointerMoved(bibliography)],
    );
    draw(&ctx, &mut app, vec![button(bibliography, false)]);
    assert_eq!(
        changes::data(&db, "B")?["collections"],
        serde_json::json!(["K", "E", "P"])
    );
    assert_eq!(
        changes::data(&db, "C")?["collections"],
        serde_json::json!(["P"])
    );
    Ok(())
}

#[test]
fn short_window_reaches_tag_rows_below_collections() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let mut app = Browser::new(
        Ok(Library::open(&dir.path().join("demo.db"), true)?),
        true,
        settings::Layout::load(dir.path().join("settings.json")),
    )?;
    let ctx = egui::Context::default();
    catalog::theme(&ctx);
    let mut render = |events| {
        ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(840., 480.),
                )),
                events,
                ..Default::default()
            },
            |ctx| app.show(ctx),
        )
        .shapes
        .into_iter()
        .filter_map(|s| match s.shape {
            egui::Shape::Text(t) => {
                let rect = egui::Rect::from_min_size(t.pos, t.galley.size());
                s.clip_rect
                    .contains_rect(rect)
                    .then(|| (t.galley.text().to_owned(), rect))
            }
            _ => None,
        })
        .collect::<BTreeMap<_, _>>()
    };
    render(vec![]);
    let screen = render(vec![]);
    let pointer = screen["Kolekcje"].center();
    render(vec![
        egui::Event::PointerMoved(pointer),
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0., -400.),
            modifiers: Default::default(),
        },
    ]);
    let mut screen = render(vec![]);
    for _ in 0..30 {
        if screen.contains_key("bibliografia") {
            break;
        }
        screen = render(vec![]);
    }
    let pos = screen["bibliografia"].center();
    for pressed in [true, false] {
        render(vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            },
        ]);
    }
    assert!(render(vec![]).contains_key("Biblioteka (1)"));
    assert!(app.search.view.selected.contains("bibliografia"));
    Ok(())
}
