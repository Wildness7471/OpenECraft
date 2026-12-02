//! Typed value of a property, see `PropDef::parse`.

use crate::units::Unit;

#[derive(Clone, Debug, PartialEq)]
pub enum PropValue {
    None,
    Bool(bool),
    Int(i64),
    Decimal(f64),
    Text(String),
    /// `YYYY-MM-DD`.
    Date(String),
    /// `YYYY-MM-DDTHH:MM`.
    DateTime(String),
    /// Text in several languages.
    Multi(String),
    /// In the SI base unit of the unit group of the property.
    Quantity(f64),
    /// File name or URL.
    Link(String),
}

impl PropValue {
    /// The stored text; "" for none.
    pub fn to_text(&self) -> String {
        match self {
            PropValue::None => String::new(),
            PropValue::Bool(b) => b.to_string(),
            PropValue::Int(n) => n.to_string(),
            PropValue::Decimal(v) => v.to_string(),
            PropValue::Quantity(v) => round_significant(*v).to_string(),
            PropValue::Text(s) | PropValue::Date(s) | PropValue::DateTime(s) | PropValue::Multi(s) | PropValue::Link(s) => s.clone(),
        }
    }

    /// A quantity shown in `unit` ("5.5 kW"); `None` for other values.
    pub fn display_in(&self, unit: &Unit) -> Option<String> {
        let PropValue::Quantity(si) = self else { return None };
        let v = (unit.from_si(*si) * 1e6).round() / 1e6;
        Some(format!("{v} {}", unit.symbol))
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            PropValue::Int(n) => Some(*n as f64),
            PropValue::Decimal(v) | PropValue::Quantity(v) => Some(*v),
            _ => None,
        }
    }
}

/// Rounded to 12 significant digits, which drops the noise of the conversion to SI (2.01 kW is 2010 W, not 2009.9999999999998 W).
fn round_significant(v: f64) -> f64 {
    if !v.is_finite() || v == 0.0 {
        return v;
    }
    format!("{v:.11e}").parse().unwrap_or(v)
}

#[cfg(test)]
mod tests;
