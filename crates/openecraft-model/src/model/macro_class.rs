//! What makes a macro a component class (roadmap 2.49, ADR 0017): its parameters, the
//! bindings that carry them to its children, and the combinations it allows. Evaluated in
//! `crate::macro_class`.

use super::symlib::{InputKind, SymbolInput};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Values by the name of their parameter, as texts (`true`, `3`, `16 A`).
pub type Values = BTreeMap<String, String>;

/// What a parameter takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParameterKind {
    /// `true` or `false`.
    #[default]
    Bool,
    /// A number, also with a unit (`16 A`).
    Number,
    Text,
    /// A part number.
    Part,
}

/// A parameter of a macro.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Parameter {
    /// The name bindings and the inputs of symbols read it by.
    pub name: String,
    pub kind: ParameterKind,
    /// The value of an insertion that gives none and that no combination gives; missing: it has to be given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    /// The values it takes; empty: every one of its kind.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
}

impl Parameter {
    /// The parameter as an input of a symbol, which has the same rules for its values.
    pub fn input(&self) -> SymbolInput {
        let kind = match self.kind {
            ParameterKind::Bool => InputKind::Bool,
            ParameterKind::Number => InputKind::Number,
            ParameterKind::Text | ParameterKind::Part => InputKind::Text,
        };
        SymbolInput { name: self.name.clone(), kind, default: self.default.clone(), values: self.values.clone() }
    }

    /// `text` as the parameter keeps it, or why it does not take it.
    pub fn check(&self, text: &str) -> Result<String, String> {
        self.input().check(text)
    }

    /// Whether the values `a` and `b` are the same one (`3` and `3.0`).
    pub fn same(&self, a: &str, b: &str) -> bool {
        a == b || self.check(a).is_ok_and(|a| self.check(b).is_ok_and(|b| a == b))
    }
}

/// Writes a property of a child from the parameters.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Binding {
    /// The key of the child ([`Child`]); empty: the macro itself.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub child: String,
    /// `input.<name>`, `part`, `text`, a key of the property list, or `variant` for the macro.
    pub property: String,
    /// An expression of the format language over the parameters and `part`.
    pub value: String,
}

/// Values that go together, with the part they stand for.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Combination {
    /// Values by parameter; a parameter that is not named is free.
    pub values: Values,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub part: String,
}

/// The kind of a child: the IDs of a clip are unique within a kind only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChildKind {
    #[default]
    Symbol,
    Text,
}

/// The item of a drawing a child key names. The same key in two variants is the same child.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Child {
    pub kind: ChildKind,
    pub item: u64,
}

/// The children of a drawing by key.
pub type Children = BTreeMap<String, Child>;
