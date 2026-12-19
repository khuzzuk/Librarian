use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

struct Fields {
    names: BTreeSet<&'static str>,
    aliases: BTreeMap<String, Option<&'static str>>,
    native: BTreeMap<&'static str, BTreeSet<&'static str>>,
}

fn normalized(label: &str) -> String {
    label
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

static FIELDS: LazyLock<Fields> = LazyLock::new(|| {
    let schema = crate::record::schema();
    let mut names = BTreeSet::new();
    let mut aliases = BTreeMap::new();
    let mut native = BTreeMap::new();
    for ty in schema["itemTypes"].as_array().unwrap() {
        let kind = ty["itemType"].as_str().unwrap();
        if matches!(kind, "annotation" | "attachment" | "note") {
            continue;
        }
        let fields: BTreeSet<_> = ty["fields"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|f| f["field"].as_str())
            .collect();
        names.extend(fields.iter().copied());
        native.insert(kind, fields);
    }
    for &key in &names {
        if let Some(label) = schema["locales"]["pl-PL"]["fields"][key].as_str() {
            aliases
                .entry(normalized(label))
                .and_modify(|v| {
                    if *v != Some(key) {
                        *v = None;
                    }
                })
                .or_insert(Some(key));
        }
    }
    for &key in &names {
        aliases.insert(normalized(key), Some(key));
    }
    Fields {
        names,
        aliases,
        native,
    }
});

pub fn names() -> &'static BTreeSet<&'static str> {
    &FIELDS.names
}

// Only lines with a recognized, unambiguous label become fields. Keep the
// source text of unmatched blocks, including conflicting values and notes.
fn read(data: &Value, native_only: bool) -> Value {
    let mut view = data.clone();
    let Some(native) = data["itemType"]
        .as_str()
        .and_then(|kind| FIELDS.native.get(kind))
    else {
        return view;
    };
    let Some(extra) = data["extra"].as_str() else {
        return view;
    };
    let mut rest = Vec::new();
    let mut changed = false;
    let mut lines = extra.split('\n').peekable();
    while let Some(line) = lines.next() {
        let Some((key, value)) = line.split_once(':') else {
            rest.push(line);
            continue;
        };
        let Some(&Some(key)) = FIELDS.aliases.get(&normalized(key)) else {
            rest.push(line);
            continue;
        };
        if key == "extra" || (native_only && !native.contains(key)) {
            rest.push(line);
            continue;
        }
        let mut block = vec![line];
        let mut value = value.trim().to_owned();
        while lines.peek().is_some_and(|s| s.starts_with('\t')) {
            let next = lines.next().unwrap();
            value.push('\n');
            value.push_str(next[1..].trim_end_matches('\r'));
            block.push(next);
        }
        if value.trim().is_empty() {
            rest.extend(block);
            continue;
        }
        let current = view[key].as_str().unwrap_or("");
        if current.trim().is_empty() || current == value {
            view[key] = json!(value);
            changed = true;
        } else {
            rest.extend(block);
        }
    }
    if changed {
        view["extra"] = json!(rest.join("\n"));
    }
    view
}

pub fn view(data: &Value) -> Value {
    read(data, false)
}
pub fn promote_native(data: &Value) -> Value {
    read(data, true)
}

pub fn wire(mut view: Value) -> Value {
    let Some(native) = view["itemType"]
        .as_str()
        .and_then(|kind| FIELDS.native.get(kind))
    else {
        return view;
    };
    let object = view.as_object_mut().unwrap();
    let keys: Vec<_> = object
        .keys()
        .filter(|k| {
            object[*k].is_string()
                && FIELDS.names.contains(k.as_str())
                && !native.contains(k.as_str())
        })
        .cloned()
        .collect();
    let mut lines = Vec::new();
    for key in keys {
        if let Some(Value::String(value)) = object.remove(&key)
            && !value.is_empty()
        {
            lines.push(format!("{key}: {}", value.replace('\n', "\n\t")));
        }
    }
    if !lines.is_empty() {
        if let Some(extra) = object
            .get("extra")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            lines.push(extra.to_owned());
        }
        object.insert("extra".into(), json!(lines.join("\n")));
    }
    view
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_bibliographic_types_round_trip_all_field_names() {
        for (&kind, native) in &FIELDS.native {
            let mut item = json!({"itemType":kind,"extra":"Notatka bez etykiety"});
            for &key in names() {
                if key != "extra" {
                    item[key] = json!(format!("test {key}"));
                }
            }
            let saved = wire(item.clone());
            assert!(
                saved
                    .as_object()
                    .unwrap()
                    .keys()
                    .all(|key| key == "itemType" || native.contains(key.as_str()))
            );
            assert_eq!(view(&saved), item, "{kind}");
        }
    }
}
