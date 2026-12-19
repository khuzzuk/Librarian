use crate::{changes, query};
use anyhow::{Result, ensure};
use rusqlite::{Connection, Transaction};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Name {
    family_key: String,
    last: String,
    given: String,
}

impl Name {
    fn read(person: &Value) -> Option<Self> {
        if person.get("name").is_some() || person["institution"] == true {
            return None;
        }
        let last = person["lastName"].as_str()?.trim();
        let given = person["firstName"].as_str()?.trim();
        let family_key = query::fold(last);
        if family_key.is_empty() || given.is_empty() {
            return None;
        }
        Some(Self {
            family_key,
            last: last.into(),
            given: given.into(),
        })
    }

    fn parts(&self) -> Vec<String> {
        query::fold(&self.given)
            .split(|c: char| c == '.' || c.is_whitespace())
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect()
    }

    fn similar(&self, other: &Self) -> bool {
        if self.family_key != other.family_key || self == other {
            return false;
        }
        let a = self.parts();
        let b = other.parts();
        !a.is_empty()
            && !b.is_empty()
            && a.iter().zip(&b).all(|(x, y)| {
                x == y
                    || (x.chars().count() == 1 && y.starts_with(x))
                    || (y.chars().count() == 1 && x.starts_with(y))
            })
    }

    fn expands(&self, short: &Self) -> bool {
        if self.family_key != short.family_key {
            return false;
        }
        let a = short.parts();
        let b = self.parts();
        !a.is_empty()
            && a.len() <= b.len()
            && a.iter()
                .zip(&b)
                .all(|(x, y)| x == y || (x.chars().count() == 1 && y.starts_with(x)))
            && (b.len() > a.len()
                || a.iter()
                    .zip(&b)
                    .any(|(x, y)| x.chars().count() == 1 && y.chars().count() > 1))
    }

    fn richness(&self) -> (usize, usize) {
        let parts = self.parts();
        let chars = parts.iter().map(|p| p.chars().count()).sum();
        (parts.len(), chars)
    }

    fn variant(&self, count: usize) -> Variant {
        Variant {
            first: self.given.clone(),
            last: self.last.clone(),
            count,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Variant {
    pub first: String,
    pub last: String,
    pub count: usize,
}

impl Variant {
    pub fn matches_person(&self, person: &Value) -> bool {
        person["firstName"].as_str().map(str::trim) == Some(self.first.as_str())
            && person["lastName"].as_str().map(str::trim) == Some(self.last.as_str())
    }

    pub fn apply(&self, person: &mut Value) {
        person["firstName"] = json!(self.first);
        person["lastName"] = json!(self.last);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Match {
    pub index: usize,
    pub family_key: String,
    pub ai: Variant,
    pub library: Vec<Variant>,
}

impl Match {
    pub fn applies(&self, people: &[Value]) -> bool {
        people
            .get(self.index)
            .and_then(Name::read)
            .is_some_and(|n| n.family_key == self.family_key)
    }
}

pub(super) struct Reconciled {
    pub matches: Vec<Match>,
    pub offers: Vec<Offer>,
    pub notes: Vec<String>,
}

type Index = BTreeMap<Name, BTreeSet<String>>;

fn index(db: &Connection) -> Result<Index> {
    let mut result = Index::new();
    let mut stmt = db.prepare("SELECT z.id, json_extract(z.body,'$.data.creators') FROM zotero_record z WHERE json_type(z.body,'$.data.creators')='array' AND NOT EXISTS(SELECT 1 FROM trash WHERE item=z.id) ORDER BY z.id")?;
    for row in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (id, creators) = row?;
        for person in serde_json::from_str::<Vec<Value>>(&creators)? {
            if let Some(name) = Name::read(&person) {
                result.entry(name).or_default().insert(id.clone());
            }
        }
    }
    Ok(result)
}

fn best<'a>(short: &Name, names: impl Iterator<Item = &'a Name>) -> Option<&'a Name> {
    let options: Vec<_> = names.filter(|n| n.expands(short)).collect();
    options.iter().copied().find(|n| {
        options
            .iter()
            .all(|other| n.parts() == other.parts() || n.expands(other))
    })
}

pub(super) struct Offer {
    short: Name,
    full: Name,
    ids: BTreeSet<String>,
    pub selected: bool,
}
impl Offer {
    pub fn applies(&self, people: &[Value]) -> bool {
        people.iter().filter_map(Name::read).any(|p| p == self.full)
    }
    pub fn label(&self) -> String {
        format!(
            "Rozszerz „{} {}” do „{} {}” w bibliotece (publikacje: {})",
            self.short.given,
            self.short.last,
            self.full.given,
            self.full.last,
            self.ids.len()
        )
    }
}

pub(super) fn reconcile(db: &Connection, people: &mut [Value]) -> Result<Reconciled> {
    let library = index(db)?;
    let mut names: BTreeSet<_> = library.keys().cloned().collect();
    names.extend(people.iter().filter_map(Name::read));
    let mut matches = Vec::new();
    let mut offers = Vec::new();
    let mut notes = Vec::new();
    for (idx, p) in people.iter_mut().enumerate() {
        let Some(name) = Name::read(p) else {
            continue;
        };
        let mut similar: Vec<(&Name, usize)> = library
            .iter()
            .filter(|(other, _)| other.similar(&name))
            .map(|(other, ids)| (other, ids.len()))
            .collect();
        similar.sort_by(|(a, ca), (b, cb)| {
            b.richness()
                .cmp(&a.richness())
                .then_with(|| cb.cmp(ca))
                .then_with(|| a.cmp(b))
        });
        if !similar.is_empty() {
            matches.push(Match {
                index: idx,
                family_key: name.family_key.clone(),
                ai: name.variant(0),
                library: similar.iter().map(|(n, count)| n.variant(*count)).collect(),
            });
        }
        if let Some(full) = best(&name, names.iter()).filter(|n| library.contains_key(n)) {
            notes.push(format!(
                "Z biblioteki: {} {} → {} {}",
                name.given, name.last, full.given, full.last
            ));
            p["firstName"] = json!(full.given);
            p["lastName"] = json!(full.last);
            continue;
        } else if library.keys().any(|other| other.expands(&name))
            && best(&name, names.iter()).is_none()
        {
            notes.push(format!(
                "{} {} — kilka pasujących zapisów w bibliotece, wybierz właściwy poniżej.",
                name.given, name.last
            ));
        }
        for (short, ids) in library.iter().filter(|(short, _)| name.expands(short)) {
            if best(short, names.iter()).is_some_and(|n| n.parts() == name.parts())
                && !offers
                    .iter()
                    .any(|o: &Offer| o.short == *short && o.full == name)
            {
                offers.push(Offer {
                    short: short.clone(),
                    full: name.clone(),
                    ids: ids.clone(),
                    selected: false,
                });
            }
        }
    }
    Ok(Reconciled {
        matches,
        offers,
        notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reconciles_both_directions_and_rechecks_ambiguity() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let path = tmp.path().join("library.db");
        let lib = crate::Library::open(&path, false)?;
        let mut db = changes::database(&path)?;
        let person =
            |first: &str| json!({"firstName":first,"lastName":"Kowalski","creatorType":"editor"});
        let add = |first: &str, number| -> Result<String> {
            let id = changes::create(
                &path,
                "book",
                "Test",
                None,
                number,
                false,
                &lib.materials.files,
            )?;
            let conn = changes::database(&path)?;
            let old = changes::data(&conn, &id)?;
            let mut next = old.clone();
            next["creators"] = json!([person(first)]);
            changes::save(&path, &old, next)?;
            Ok(id)
        };
        let id = add("Y.", 1)?;
        let mut full = [person("Yuri Michael")];
        let rec = reconcile(&db, &mut full)?;
        assert_eq!(rec.offers.len(), 1);
        assert!(!rec.offers[0].selected);
        assert_eq!(rec.matches.len(), 1);
        assert_eq!(rec.matches[0].ai.first, "Yuri Michael");
        assert_eq!(rec.matches[0].library[0].first, "Y.");
        assert_eq!(changes::data(&db, &id)?["creators"][0]["firstName"], "Y.");
        let tx = db.transaction()?;
        Updates(vec![&rec.offers[0]], &full).apply(&tx)?;
        tx.commit()?;
        let saved = changes::data(&db, &id)?;
        assert_eq!(saved["creators"][0], full[0]);
        assert_eq!(changes::history(&db, &id)?[0]["creators"][0], person("Y."));
        let mut short = [
            person("Y.M."),
            json!({"name":"Y. Kowalski","creatorType":"author"}),
        ];
        let rec_short = reconcile(&db, &mut short)?;
        assert_eq!(short[0], full[0]);
        assert_eq!(short[1]["name"], "Y. Kowalski");
        assert_eq!(rec_short.matches.len(), 1);
        assert_eq!(rec_short.matches[0].ai.first, "Y.M.");
        assert_eq!(rec_short.matches[0].library[0].first, "Yuri Michael");
        add("Yvonne", 2)?;
        let mut ambiguous = [person("Y.")];
        let rec_amb = reconcile(&db, &mut ambiguous)?;
        assert_eq!(ambiguous[0], person("Y."));
        assert_eq!(rec_amb.matches.len(), 1);
        assert_eq!(rec_amb.matches[0].library.len(), 2);
        let tx = db.transaction()?;
        assert!(Updates(vec![&rec.offers[0]], &full).apply(&tx).is_err());
        Ok(())
    }

    #[test]
    fn offers_choice_for_middle_initials_and_polish_diacritics() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let path = tmp.path().join("library.db");
        let lib = crate::Library::open(&path, false)?;
        let db = changes::database(&path)?;
        let add = |first: &str, last: &str, number| -> Result<String> {
            let id = changes::create(
                &path,
                "book",
                "Test",
                None,
                number,
                false,
                &lib.materials.files,
            )?;
            let conn = changes::database(&path)?;
            let old = changes::data(&conn, &id)?;
            let mut next = old.clone();
            next["creators"] = json!([{"firstName":first,"lastName":last,"creatorType":"author"}]);
            changes::save(&path, &old, next)?;
            Ok(id)
        };
        add("J.", "Kowalski", 1)?;
        add("Jan", "Kowalski", 2)?;
        add("Jan", "Łukasiewicz", 3)?;

        // AI read richer "Jan K. Kowalski" and ASCII "Jan Lukasiewicz"
        let mut people = [
            json!({"firstName":"Jan K.","lastName":"Kowalski","creatorType":"author"}),
            json!({"firstName":"Jan","lastName":"Lukasiewicz","creatorType":"author"}),
        ];
        let rec = reconcile(&db, &mut people)?;
        assert_eq!(people[0]["firstName"], "Jan K.");
        assert_eq!(rec.matches.len(), 2);
        assert_eq!(rec.matches[0].ai.first, "Jan K.");
        assert_eq!(
            rec.matches[0]
                .library
                .iter()
                .map(|v| v.first.as_str())
                .collect::<Vec<_>>(),
            vec!["Jan", "J."]
        );
        assert_eq!(rec.offers.len(), 2);
        assert_eq!(rec.matches[1].library[0].last, "Łukasiewicz");

        // Choosing library variant updates both first and last name
        rec.matches[1].library[0].apply(&mut people[1]);
        assert_eq!(people[1]["lastName"], "Łukasiewicz");

        // Switching to library variant "J. Kowalski" makes richer offers stop applying
        rec.matches[0].library[1].apply(&mut people[0]);
        assert_eq!(people[0]["firstName"], "J.");
        assert!(rec.offers.iter().all(|o| !o.applies(&people)));
        Ok(())
    }
}

pub(crate) struct Updates<'a>(pub(super) Vec<&'a Offer>, pub(super) &'a [Value]);
impl Updates<'_> {
    pub fn empty() -> Self {
        Self(vec![], &[])
    }
    pub fn apply(&self, tx: &Transaction) -> Result<()> {
        if self.0.is_empty() {
            return Ok(());
        }
        let library = index(tx)?;
        let mut names: BTreeSet<_> = library.keys().cloned().collect();
        names.extend(self.1.iter().filter_map(Name::read));
        let mut by_id = BTreeMap::<&String, Vec<&Offer>>::new();
        for offer in &self.0 {
            ensure!(
                best(&offer.short, names.iter()).is_some_and(|n| n.parts() == offer.full.parts()),
                "Zmieniły się możliwe rozwinięcia imienia. Przygotuj szkic ponownie."
            );
            if let Some(current) = library.get(&offer.short) {
                for id in current.intersection(&offer.ids) {
                    by_id.entry(id).or_default().push(offer);
                }
            }
        }
        for (id, offers) in by_id {
            let old = changes::data(tx, id)?;
            let mut new = old.clone();
            for person in new["creators"].as_array_mut().into_iter().flatten() {
                if let Some(name) = Name::read(person)
                    && let Some(o) = offers.iter().find(|o| o.short == name)
                {
                    person["firstName"] = json!(o.full.given);
                    person["lastName"] = json!(o.full.last);
                }
            }
            changes::edit(tx, &old, new)?;
        }
        Ok(())
    }
}
