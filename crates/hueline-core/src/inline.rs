//! An inline converter's style table (spec 04 §6, 06 §2): the static sheet's declarations,
//! frozen at construction, plus the truecolour rules drained into it from the registry.

use crate::classes::{static_id, write_class, STATIC_CLASSES};
use crate::registry::{Entry, RuleData};
use crate::sheet::{decls, order, Entry as SheetEntry, SheetParams};
use crate::state::Class;
use crate::used::static_id_of;
use std::collections::HashMap;
use std::sync::Arc;

/// A class's declaration text and the first `color` value without `#`.
type Slot = (Box<str>, Option<Box<str>>);

#[derive(Clone, Debug)]
pub struct InlineStyles {
    /// Per static class id: the declaration text and the first `color` value without `#`.
    /// Immutable, so converters built with the same options share it.
    table: Arc<[Slot]>,
    overrides: HashMap<Box<str>, RuleData>,
    /// Whether an override replaced a static class's rule.
    shadows_static: bool,
}

impl InlineStyles {
    /// Builds the table from the sheet of `p` (the converter's options at construction).
    pub fn new(p: &SheetParams<'_>) -> Self {
        let mut table: Vec<Slot> = vec![(Box::from(""), None); STATIC_CLASSES];
        for &entry in order() {
            if let SheetEntry::Class(id) = entry {
                let d = decls(p, entry);
                let kw: Vec<String> = d.iter().map(|(k, v)| format!("{k}: {v}")).collect();
                let color = d
                    .iter()
                    .find(|(k, _)| *k == "color")
                    .map(|(_, v)| v.get(1..).unwrap_or("").into());
                table[id] = (kw.join("; ").into(), color);
            }
        }
        InlineStyles {
            table: table.into(),
            overrides: HashMap::new(),
            shadows_static: false,
        }
    }

    /// A table for another converter with the same options: the static part shared, nothing
    /// drained yet.
    pub fn fresh(&self) -> Self {
        InlineStyles {
            table: Arc::clone(&self.table),
            overrides: HashMap::new(),
            shadows_static: false,
        }
    }

    /// Merges a drained registry entry (it replaces any rule of the same class name).
    pub fn absorb(&mut self, entry: &Entry) {
        if static_id_of(&entry.key).is_some() {
            self.shadows_static = true;
        }
        self.overrides.insert(entry.key.clone(), entry.rule.clone());
    }

    /// The rule of a class as `(declarations, first color without '#')`, if it has one.
    /// `scratch` is reused to spell names when overrides must be consulted.
    pub fn lookup<'s>(
        &'s self,
        class: &Class<'_>,
        scratch: &mut Vec<u8>,
    ) -> Option<(&'s str, Option<&'s str>)> {
        let id = static_id(class);
        if !self.overrides.is_empty() && (id.is_none() || self.shadows_static) {
            scratch.clear();
            write_class(scratch, class);
            if let Some(rule) = std::str::from_utf8(scratch)
                .ok()
                .and_then(|name| self.overrides.get(name))
            {
                return Some((&rule.kw, rule.color.as_deref()));
            }
        }
        id.map(|id| {
            let (kw, color) = &self.table[id];
            (&**kw, color.as_deref())
        })
    }
}
