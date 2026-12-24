//! Copying ansi2html's process-global `truecolor_rules` dict (owned by `hueline.style`) into the
//! core's registry model before a conversion, and the model's changes back into it after.

use hueline_core::{Registry, RuleData, Source};
use pyo3::prelude::*;
use pyo3::types::PyDict;

pub struct Bridge<'py> {
    pub model: Registry,
    initial: Vec<Bound<'py, PyAny>>,
    dict: Bound<'py, PyDict>,
    factory: Bound<'py, PyAny>,
    /// Inline conversions read and drain the registry: it is mirrored whole.
    mirrored: bool,
}

fn rule_data(rule: &Bound<'_, PyAny>) -> PyResult<RuleData> {
    let kw: String = rule.getattr("kw")?.extract()?;
    let kwl: Vec<(String, String)> = rule.getattr("kwl")?.extract()?;
    let color = kwl
        .into_iter()
        .find(|(prop, _)| prop == "color")
        .map(|(_, v)| v.into());
    Ok(RuleData {
        kw: kw.into(),
        color,
    })
}

impl<'py> Bridge<'py> {
    /// `factory(key, is_foreground, value)` builds the `Rule` of a new registration.
    pub fn load(
        dict: &Bound<'py, PyDict>,
        factory: &Bound<'py, PyAny>,
        mirrored: bool,
    ) -> PyResult<Self> {
        let mut initial = Vec::new();
        let mut entries = Vec::new();
        if mirrored {
            for (key, rule) in dict.iter() {
                entries.push((key.extract::<String>()?.into_boxed_str(), rule_data(&rule)?));
                initial.push(rule);
            }
        }
        Ok(Bridge {
            model: Registry::new(entries),
            initial,
            dict: dict.clone(),
            factory: factory.clone(),
            mirrored,
        })
    }

    fn object(&self, key: &str, source: &Source) -> PyResult<Bound<'py, PyAny>> {
        match source {
            Source::Initial(i) => Ok(self.initial[*i].clone()),
            Source::Registered { foreground, value } => {
                self.factory.call1((key, *foreground, &**value))
            }
        }
    }

    /// Writes the model back: new registrations (and, when mirrored, drains) into the dict,
    /// drained rules into the converter's `styles` dict.
    pub fn store(&self, styles: Option<&Bound<'py, PyDict>>) -> PyResult<()> {
        if !self.model.changed() {
            return Ok(());
        }
        if self.mirrored {
            self.dict.clear();
            for e in self.model.entries() {
                self.dict
                    .set_item(&*e.key, self.object(&e.key, &e.source)?)?;
            }
            if let Some(styles) = styles {
                for e in self.model.drained() {
                    styles.set_item(&*e.key, self.object(&e.key, &e.source)?)?;
                }
            }
        } else {
            for e in self.model.entries() {
                if !self.dict.contains(&*e.key)? {
                    self.dict
                        .set_item(&*e.key, self.object(&e.key, &e.source)?)?;
                }
            }
        }
        Ok(())
    }
}
