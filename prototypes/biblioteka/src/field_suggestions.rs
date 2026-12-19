use crate::Library;
use eframe::egui::{self, Id, Key, Modifiers, Response, Ui};
use std::collections::BTreeMap;

pub fn supports(field: &str) -> bool {
    !source_columns(field).is_empty()
}

fn source_columns(field: &str) -> &'static [&'static str] {
    match field {
        "series" | "seriesTitle" => &["field:series", "field:seriesTitle"],
        "publicationTitle" => &["field:publicationTitle"],
        "bookTitle" => &["field:bookTitle"],
        "place" => &["field:place"],
        "publisher" => &["publisher"],
        "language" => &["field:language"],
        _ => &[],
    }
}

fn matches(lib: &Library, field: &str, text: &str) -> Vec<String> {
    let query = text.trim().to_lowercase();
    if query.is_empty() {
        return vec![];
    }
    let columns: Vec<_> = crate::columns::ALL
        .iter()
        .enumerate()
        .filter(|(_, column)| source_columns(field).contains(&column.key.as_str()))
        .map(|(index, _)| index)
        .collect();
    let mut names = BTreeMap::new();
    for record in &lib.publications {
        if lib.trash.contains_key(&record.id) {
            continue;
        }
        for &column in &columns {
            let value = record.cell(column).trim();
            let lower = value.to_lowercase();
            if lower.contains(&query) && value != text {
                names
                    .entry((!lower.starts_with(&query), lower))
                    .or_insert(value);
            }
        }
    }
    names.into_values().map(str::to_owned).collect()
}

#[derive(Clone, Default)]
struct List {
    names: Vec<String>,
    selected: Option<usize>,
}

pub fn edit(
    ui: &mut Ui,
    lib: &Library,
    field: &str,
    id: Id,
    text: &mut String,
    lock_tab: bool,
) -> Response {
    let state_id = id.with("suggestions");
    let mut list = ui
        .data_mut(|d| d.remove_temp::<List>(state_id))
        .unwrap_or_default();
    let focused = ui.memory(|m| m.has_focus(id));
    let mut choice = None;
    if focused && !list.names.is_empty() {
        let last = list.names.len() - 1;
        ui.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                list.selected = Some(list.selected.map_or(0, |n| (n + 1).min(last)));
            }
            if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                list.selected = Some(list.selected.map_or(last, |n| n.saturating_sub(1)));
            }
            if let Some(n) = list.selected
                && i.consume_key(Modifiers::NONE, Key::Enter)
            {
                choice = Some(n);
            }
        });
    }
    let mut response = ui.add(
        egui::TextEdit::singleline(text)
            .id(id)
            .lock_focus(lock_tab)
            .return_key(None)
            .desired_width(f32::INFINITY),
    );
    if response.changed() {
        list.names = matches(lib, field, text);
        list.selected = None;
        choice = None;
    }
    if choice.is_none() && (response.has_focus() || response.lost_focus()) && !list.names.is_empty()
    {
        let start = list.selected.unwrap_or(0).saturating_sub(5);
        for (index, name) in list.names.iter().enumerate().skip(start).take(6) {
            if ui
                .selectable_label(list.selected == Some(index), name)
                .clicked()
            {
                choice = Some(index);
            }
        }
    }
    if let Some(index) = choice {
        text.clone_from(&list.names[index]);
        response.mark_changed();
        response.request_focus();
    } else if response.has_focus() && !list.names.is_empty() {
        ui.data_mut(|d| d.insert_temp(state_id, list));
    }
    response
}
