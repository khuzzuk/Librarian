use anyhow::{Result, ensure};
use rusqlite::{Connection, TransactionBehavior, params};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Clone, Default)]
pub struct Tree(BTreeMap<String, Option<String>>);

impl Tree {
    pub fn load(db: &Connection) -> rusqlite::Result<Self> {
        Ok(Self(
            db.prepare("SELECT name,parent FROM tag_node")?
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?,
        ))
    }
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }
    pub fn parent(&self, name: &str) -> Option<&str> {
        self.0.get(name)?.as_deref()
    }
    pub fn path<'a>(&'a self, name: &'a str) -> Vec<&'a str> {
        let mut path = vec![name];
        while path.len() < 3
            && let Some(parent) = self.parent(path.last().unwrap())
        {
            path.push(parent);
        }
        path.reverse();
        path
    }
    pub fn expand<'a>(&'a self, names: BTreeSet<&'a str>) -> BTreeSet<&'a str> {
        names.into_iter().flat_map(|name| self.path(name)).collect()
    }
    fn validate(&self) -> Result<()> {
        for name in self.names() {
            let path = self.path(name);
            ensure!(
                self.parent(path[0]).is_none(),
                "To powiązanie tworzy cykl lub przekracza trzy poziomy."
            );
        }
        Ok(())
    }
    pub fn can_move_under(&self, name: &str, parent: &str) -> bool {
        if self.parent(name) == Some(parent) {
            return false;
        }
        let mut proposed = self.clone();
        proposed.0.insert(name.into(), Some(parent.into()));
        proposed.validate().is_ok()
    }
    pub fn place(path: &Path, name: &str, parent: Option<&str>) -> Result<()> {
        let name = name.trim();
        ensure!(!name.is_empty(), "Wpisz nazwę tagu.");
        let mut db = crate::changes::database(path)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(p) = parent {
            tx.execute("INSERT OR IGNORE INTO tag_node(name) VALUES(?)", [p])?;
        }
        tx.execute("INSERT INTO tag_node(name,parent) VALUES(?,?) ON CONFLICT(name) DO UPDATE SET parent=excluded.parent",params![name,parent])?;
        Self::load(&tx)?.validate()?;
        tx.commit()?;
        Ok(())
    }
    pub fn merge(tx: &rusqlite::Transaction, from: &BTreeSet<String>, to: &str) -> Result<()> {
        let old = Self::load(tx)?;
        if !from.iter().any(|name| old.0.contains_key(name)) {
            return Ok(());
        }
        let mut parents = BTreeSet::new();
        for name in from.iter().map(String::as_str).chain(std::iter::once(to)) {
            if let Some(p) = old.parent(name)
                && p != to
                && !from.contains(p)
            {
                parents.insert(p);
            }
        }
        ensure!(
            parents.len() <= 1,
            "Przed ujednoliceniem przenieś tagi do wspólnego rodzica."
        );
        for name in from {
            tx.execute(
                "UPDATE tag_node SET parent=? WHERE parent=?",
                params![to, name],
            )?;
            tx.execute("DELETE FROM tag_node WHERE name=?", [name])?;
        }
        tx.execute("INSERT INTO tag_node(name,parent) VALUES(?,?) ON CONFLICT(name) DO UPDATE SET parent=excluded.parent",params![to,parents.first()])?;
        Self::load(tx)?.validate()
    }
}
