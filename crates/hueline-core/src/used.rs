//! The set of classes placed on opened spans: a bitset over the static classes plus the
//! names of the others (truecolour, bare 38/48, indexes of 256 and above).

use crate::classes::{static_id, static_name, write_class, STATIC_CLASSES};
use crate::state::Class;
use std::collections::HashSet;
use std::sync::OnceLock;

const WORDS: usize = STATIC_CLASSES.div_ceil(64);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Used {
    bits: [u64; WORDS],
    extra: HashSet<Box<str>>,
}

fn static_ids() -> &'static std::collections::HashMap<String, usize> {
    static IDS: OnceLock<std::collections::HashMap<String, usize>> = OnceLock::new();
    IDS.get_or_init(|| {
        (0..STATIC_CLASSES)
            .map(|id| (static_name(id), id))
            .collect()
    })
}

/// The static id of a class name, if the static sheet has a rule for it.
pub fn static_id_of(name: &str) -> Option<usize> {
    static_ids().get(name).copied()
}

impl Used {
    /// Records a class; `scratch` is reused to spell non-static names.
    pub fn add(&mut self, class: &Class<'_>, scratch: &mut Vec<u8>) {
        if let Some(id) = static_id(class) {
            self.bits[id / 64] |= 1 << (id % 64);
            return;
        }
        scratch.clear();
        write_class(scratch, class);
        let name = String::from_utf8_lossy(scratch);
        if !self.extra.contains(name.as_ref()) {
            self.extra.insert(name.into());
        }
    }

    /// Whether the static class `id` was used.
    pub fn has_static(&self, id: usize) -> bool {
        self.bits[id / 64] & (1 << (id % 64)) != 0
    }

    /// Whether a class name was used.
    pub fn contains(&self, name: &str) -> bool {
        match static_id_of(name) {
            Some(id) => self.has_static(id),
            None => self.extra.contains(name),
        }
    }

    /// Every used class name, in no particular order.
    pub fn names(&self) -> Vec<String> {
        let mut out: Vec<String> = (0..STATIC_CLASSES)
            .filter(|&id| self.has_static(id))
            .map(static_name)
            .collect();
        out.extend(self.extra.iter().map(|n| n.to_string()));
        out
    }
}
