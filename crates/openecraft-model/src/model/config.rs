//! Data of `crate::config` that the project file holds (see `docs/architecture.md`).


use crate::model::macro_box::MadeBy;
use crate::model::{BTreeMap, Project};
use serde::{Deserialize, Serialize};
use openecraft_i18n::tr_fmt;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Configuration {
    pub options: Vec<ConfigOption>,
    pub rules: Vec<Rule>,
}

/// Inserts a page macro when the condition holds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Rule {
    /// Names the rule in what it generates; stays when rules are added or removed. Empty until the
    /// first run in projects of older versions.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub key: String,
    #[serde(rename = "macro")]
    pub macro_name: String,
    /// Variant of the macro; empty: its first variant.
    pub variant: String,
    /// Placeholder values `KEY=value; KEY2=value` (may use `{OPTION}`).
    pub values: String,
    /// `OPTION=value`, `OPTION!=value`, `OPTION=a|b`, joined by `&`; empty: always.
    pub condition: String,
}

/// An option with its choices and the chosen value.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ConfigOption {
    pub name: String,
    /// Allowed values; empty: any value.
    pub choices: Vec<String>,
    pub value: String,
}

impl Configuration {
    pub fn is_empty(&self) -> bool {
        self.options.is_empty() && self.rules.is_empty()
    }

    pub fn option(&self, name: &str) -> Option<&ConfigOption> {
        self.options.iter().find(|o| o.name == name)
    }

    /// The rule that generated something, with its number from 1; none once it is deleted.
    pub fn rule(&self, by: &MadeBy) -> Option<(usize, &Rule)> {
        self.rules.iter().enumerate().find(|(_, r)| by.instance == 0 && r.key == by.path).map(|(i, r)| (i + 1, r))
    }

    /// Option values by name.
    pub fn values(&self) -> BTreeMap<String, String> {
        self.options.iter().map(|o| (o.name.clone(), o.value.clone())).collect()
    }

    /// Whether a condition holds for the chosen option values.
    pub fn holds(&self, condition: &str) -> Result<bool, String> {
        for clause in condition.split('&').map(str::trim).filter(|c| !c.is_empty()) {
            let (name, values, negated) = match clause.split_once("!=") {
                Some((n, v)) => (n, v, true),
                None => match clause.split_once('=') {
                    Some((n, v)) => (n, v, false),
                    None => return Err(tr_fmt!("Condition '{}' needs OPTION=value", clause)),
                },
            };
            // `A == b` is a typo of `A=b`, not a comparison with "= b".
            if name.trim().is_empty() || values.trim_start().starts_with('=') {
                return Err(tr_fmt!("Condition '{}' needs OPTION=value", clause));
            }
            let Some(o) = self.option(name.trim()) else { return Err(tr_fmt!("Unknown option {}", name.trim())) };
            let any = values.split('|').any(|v| v.trim() == o.value.trim());
            if any == negated {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

impl Project {
    /// A key for a new rule: none a rule has, nor one of a deleted rule whose page is still there.
    pub fn new_rule_key(&self) -> String {
        let used = |key: &str| self.configuration.rules.iter().any(|r| r.key == key) || self.whole_pages().filter_map(|p| p.made_by.as_ref()).any(|by| by.instance == 0 && by.path == key);
        (1..).map(|n| format!("rule{n}")).find(|key| !used(key)).unwrap_or_default()
    }

    /// Gives the rules without a key one, and the later of two rules that have the same (merged projects).
    pub fn name_rules(&mut self) {
        for i in 0..self.configuration.rules.len() {
            let key = &self.configuration.rules[i].key;
            if key.is_empty() || self.configuration.rules[..i].iter().any(|r| r.key == *key) {
                self.configuration.rules[i].key = self.new_rule_key();
            }
        }
    }
}
