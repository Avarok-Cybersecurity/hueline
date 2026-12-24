//! A model of ansi2html's process-global truecolour rule registry (spec 01b), passed into a
//! conversion explicitly. The Python layer owns the real `truecolor_rules` dict and copies it
//! in and out around a call; the core itself holds no global state.

use std::collections::HashMap;

/// What an inline converter needs of a rule: its declaration text (`Rule.kw`) and the value of
/// its first `color` declaration without the first character (from `Rule.kwl`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleData {
    pub kw: Box<str>,
    pub color: Option<Box<str>>,
}

/// Where a registry entry came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// The n-th entry of the registry handed in (the caller keeps that rule object).
    Initial(usize),
    /// Registered by this conversion: `Rule('.' + key, color=value)` or `background_color=`.
    Registered { foreground: bool, value: Box<str> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub key: Box<str>,
    pub rule: RuleData,
    pub source: Source,
}

/// An insertion-ordered map of class name → rule; registering an existing key is a no-op.
#[derive(Debug)]
pub struct Registry {
    entries: Vec<Entry>,
    index: HashMap<Box<str>, usize>,
    changed: bool,
    drained: Vec<Entry>,
}

impl Registry {
    /// A registry holding `initial` in order (keys assumed distinct, as in a dict).
    pub fn new(initial: Vec<(Box<str>, RuleData)>) -> Self {
        let mut reg = Registry {
            entries: Vec::with_capacity(initial.len()),
            index: HashMap::with_capacity(initial.len()),
            changed: false,
            drained: Vec::new(),
        };
        for (i, (key, rule)) in initial.into_iter().enumerate() {
            reg.index.insert(key.clone(), reg.entries.len());
            reg.entries.push(Entry {
                key,
                rule,
                source: Source::Initial(i),
            });
        }
        reg
    }

    /// `add_truecolor_style_rule`: registers `key` with `color: value` (or
    /// `background-color: value`) unless the key is present.
    pub fn register(&mut self, key: &str, foreground: bool, value: String) {
        if self.index.contains_key(key) {
            return;
        }
        let prop = if foreground {
            "color"
        } else {
            "background-color"
        };
        let rule = RuleData {
            kw: format!("{prop}: {value}").into(),
            color: foreground.then(|| value.get(1..).unwrap_or("").into()),
        };
        self.index.insert(key.into(), self.entries.len());
        self.entries.push(Entry {
            key: key.into(),
            rule,
            source: Source::Registered {
                foreground,
                value: value.into(),
            },
        });
        self.changed = true;
    }

    /// Whether `key` is registered.
    pub fn contains(&self, key: &str) -> bool {
        self.index.contains_key(key)
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Empties the registry, handing every entry (in order) to `sink` and remembering it as
    /// drained.
    pub fn drain(&mut self, sink: &mut dyn FnMut(&Entry)) {
        if self.entries.is_empty() {
            return;
        }
        self.index.clear();
        for entry in self.entries.drain(..) {
            sink(&entry);
            self.drained.push(entry);
        }
        self.changed = true;
    }

    /// The entries now held, in order.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Whether anything was registered or drained since construction.
    pub fn changed(&self) -> bool {
        self.changed
    }

    /// Every drained entry, in drain order (a key drained twice appears twice).
    pub fn drained(&self) -> &[Entry] {
        &self.drained
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_registration_wins_and_order_is_kept() {
        let mut r = Registry::new(Vec::new());
        r.register("ansi38-001002003", true, "#010203".into());
        r.register("ansi48-abc", false, "#FF0010".into());
        r.register("ansi38-001002003", true, "#FFFFFF".into());
        let keys: Vec<&str> = r.entries().iter().map(|e| &*e.key).collect();
        assert_eq!(keys, ["ansi38-001002003", "ansi48-abc"]);
        assert_eq!(&*r.entries()[0].rule.kw, "color: #010203");
        assert_eq!(r.entries()[0].rule.color.as_deref(), Some("010203"));
        assert_eq!(&*r.entries()[1].rule.kw, "background-color: #FF0010");
        assert!(r.changed());
    }

    #[test]
    fn drain_empties_and_records() {
        let rule = RuleData {
            kw: "color: #000001".into(),
            color: Some("000001".into()),
        };
        let mut r = Registry::new(vec![("ansi38-000000001".into(), rule)]);
        let mut seen = Vec::new();
        r.drain(&mut |e| seen.push(e.key.to_string()));
        assert!(r.is_empty());
        assert_eq!(seen, ["ansi38-000000001"]);
        assert_eq!(r.drained()[0].source, Source::Initial(0));
        r.register("ansi38-000000001", true, "#000001".into());
        assert_eq!(r.entries().len(), 1);
    }
}
