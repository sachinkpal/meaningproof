//! Semantic contract model (format version 0.1.0) and its validation.
//!
//! This module is the only definition of the contract structure. Structural
//! problems (unknown fields, wrong types, unknown rule kinds) are rejected by
//! deserialization; value-level problems are rejected by [`Contract::validate`].
//! Validation messages are fixed text; anything quoted from the contract goes
//! into `Invalid::detail`, which only full disclosure shows.

use crate::decimal::{self, RoundingMode};
use crate::{CONTRACT_FORMAT, CONTRACT_VERSION};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeSet;

pub(crate) const MAX_RULES: usize = 1000;
pub(crate) const MAX_MINOR_EXPONENT: u32 = 18;
pub(crate) const MAX_ROUND_SCALE: u32 = 28;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Contract {
    pub format: String,
    pub version: String,
    pub id: String,
    pub rules: Vec<Rule>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum Rule {
    Identity(IdentityRule),
    Monetary(MonetaryRule),
    Quantity(QuantityRule),
    /// Reserved: requires exchange-rate evidence, which this version cannot consume.
    CurrencyConversion(ReservedRule),
    /// Reserved: relationship preservation is not implemented in this version.
    Relationship(ReservedRule),
}

impl Rule {
    pub(crate) fn id(&self) -> &str {
        match self {
            Rule::Identity(r) => &r.id,
            Rule::Monetary(r) => &r.id,
            Rule::Quantity(r) => &r.id,
            Rule::CurrencyConversion(r) | Rule::Relationship(r) => &r.id,
        }
    }

    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Rule::Identity(_) => "identity",
            Rule::Monetary(_) => "monetary",
            Rule::Quantity(_) => "quantity",
            Rule::CurrencyConversion(_) => "currency_conversion",
            Rule::Relationship(_) => "relationship",
        }
    }
}

/// Reserved rule: exactly `kind` and `id`. Any other member is rejected: a
/// reserved rule has no defined body, so nothing in it can be interpreted, and
/// silently ignoring it would hide a declaration that the verifier cannot honor.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReservedRule {
    pub id: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct IdentityRule {
    pub id: String,
    /// JSON Pointer (RFC 6901) into the source document.
    pub source: String,
    /// JSON Pointer (RFC 6901) into the target document.
    pub target: String,
    #[serde(default)]
    pub optional: bool,
    #[serde(default)]
    pub nullable: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MonetaryRule {
    pub id: String,
    pub source: MonetarySide,
    pub target: MonetarySide,
    #[serde(default)]
    pub rounding: Rounding,
    #[serde(default)]
    pub optional: bool,
    #[serde(default)]
    pub nullable: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MonetarySide {
    pub amount: String,
    pub currency: String,
    pub representation: Representation,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Representation {
    /// Integer count of minor units; `exponent` is the number of minor-unit digits.
    MinorUnits { exponent: u32 },
    /// Decimal string or integer in major units. Written as an empty struct
    /// variant, not a unit variant: `deny_unknown_fields` has no effect on a unit
    /// variant of an internally tagged enum, which would let `{"type":"decimal",
    /// "exponent":2}` through with the extra member silently ignored.
    Decimal {},
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct QuantityRule {
    pub id: String,
    pub source: QuantitySide,
    pub target: QuantitySide,
    /// Exact decimal: `target = round(source * factor)`.
    pub factor: String,
    #[serde(default)]
    pub rounding: Rounding,
    #[serde(default)]
    pub optional: bool,
    #[serde(default)]
    pub nullable: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct QuantitySide {
    pub value: String,
    pub unit: String,
    /// The unit label the data must carry at `unit`.
    pub expected_unit: String,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Rounding {
    /// Exact comparison. An empty struct variant for the same reason as
    /// `Representation::Decimal`.
    None {},
    HalfEven {
        scale: u32,
    },
    HalfUp {
        scale: u32,
    },
}

impl Default for Rounding {
    fn default() -> Self {
        Rounding::None {}
    }
}

impl Rounding {
    pub(crate) fn mode(self) -> RoundingMode {
        match self {
            Rounding::None {} => RoundingMode::None,
            Rounding::HalfEven { scale } => RoundingMode::HalfEven { scale },
            Rounding::HalfUp { scale } => RoundingMode::HalfUp { scale },
        }
    }

    fn scale(self) -> Option<u32> {
        match self {
            Rounding::None {} => None,
            Rounding::HalfEven { scale } | Rounding::HalfUp { scale } => Some(scale),
        }
    }
}

/// A contract problem. `message` is fixed text; `detail` may quote the
/// contract and is shown only with full disclosure.
#[derive(Debug)]
pub(crate) struct Invalid {
    pub message: &'static str,
    pub detail: Option<String>,
}

impl Invalid {
    fn new(message: &'static str) -> Self {
        Self {
            message,
            detail: None,
        }
    }

    fn with(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    fn in_rule(mut self, id: &str) -> Self {
        let prefix = format!("rule \"{id}\"");
        self.detail = Some(match self.detail {
            Some(d) => format!("{prefix}: {d}"),
            None => prefix,
        });
        self
    }
}

impl Contract {
    /// Validates version, identifiers, pointers and numeric parameters.
    pub(crate) fn validate(&self) -> Result<(), Invalid> {
        if self.format != CONTRACT_FORMAT {
            return Err(
                Invalid::new("contract format identifier is not supported").with(format!(
                    "format is \"{}\"; expected \"{CONTRACT_FORMAT}\"",
                    self.format
                )),
            );
        }
        if self.id.is_empty() {
            return Err(Invalid::new("contract id must not be empty"));
        }
        if self.rules.is_empty() {
            return Err(Invalid::new("a contract must declare at least one rule"));
        }
        if self.rules.len() > MAX_RULES {
            return Err(
                Invalid::new("a contract declares more rules than the limit allows").with(format!(
                    "{} rules; the limit is {MAX_RULES}",
                    self.rules.len()
                )),
            );
        }
        let mut seen = BTreeSet::new();
        for rule in &self.rules {
            let id = rule.id();
            if id.is_empty() {
                return Err(Invalid::new("rule id must not be empty"));
            }
            if !seen.insert(id) {
                return Err(Invalid::new("two rules share an id")
                    .with(format!("duplicate rule id \"{id}\"")));
            }
            validate_rule(rule).map_err(|e| e.in_rule(id))?;
        }
        Ok(())
    }
}

/// Why the envelope of a contract (stage S2) was refused.
pub(crate) enum EnvelopeError {
    /// The contract is not an object, or `format` or `version` is missing, is not
    /// a string, or `format` is not the contract format identifier.
    Invalid(Invalid),
    /// `version` is a string that this engine does not support. The version-specific
    /// structure of the contract is not examined: unknown members are defined
    /// relative to a version, and an unsupported version has no structure here.
    UnsupportedVersion(String),
}

/// Stage S2: reads only `format` and `version` from the parsed contract, in that
/// order, before any other member is examined. A version can only be read from a
/// document that parsed as JSON, so this runs after stage S1.
pub(crate) fn check_envelope(contract: &Value) -> Result<(), EnvelopeError> {
    let Some(object) = contract.as_object() else {
        return Err(EnvelopeError::Invalid(
            Invalid::new("contract structure is invalid")
                .with("the contract must be a JSON object"),
        ));
    };
    match object.get("format") {
        Some(Value::String(format)) if format == CONTRACT_FORMAT => {}
        Some(Value::String(format)) => {
            return Err(EnvelopeError::Invalid(
                Invalid::new("contract format identifier is not supported").with(format!(
                    "format is \"{format}\"; expected \"{CONTRACT_FORMAT}\""
                )),
            ));
        }
        _ => {
            return Err(EnvelopeError::Invalid(
                Invalid::new("contract structure is invalid")
                    .with("member `format` is missing or is not a string"),
            ));
        }
    }
    match object.get("version") {
        Some(Value::String(version)) if version == CONTRACT_VERSION => Ok(()),
        Some(Value::String(version)) => Err(EnvelopeError::UnsupportedVersion(version.clone())),
        _ => Err(EnvelopeError::Invalid(
            Invalid::new("contract structure is invalid")
                .with("member `version` is missing or is not a string"),
        )),
    }
}

fn validate_rule(rule: &Rule) -> Result<(), Invalid> {
    match rule {
        Rule::Identity(r) => {
            pointer(&r.source)?;
            pointer(&r.target)
        }
        Rule::Monetary(r) => {
            for side in [&r.source, &r.target] {
                pointer(&side.amount)?;
                pointer(&side.currency)?;
                if let Representation::MinorUnits { exponent } = side.representation {
                    if exponent > MAX_MINOR_EXPONENT {
                        return Err(Invalid::new(
                            "minor-unit exponent is above the supported maximum",
                        )
                        .with(format!("the limit is {MAX_MINOR_EXPONENT}")));
                    }
                }
            }
            rounding(r.rounding)
        }
        Rule::Quantity(r) => {
            for side in [&r.source, &r.target] {
                pointer(&side.value)?;
                pointer(&side.unit)?;
                if side.expected_unit.is_empty() {
                    return Err(Invalid::new("expected_unit must not be empty"));
                }
            }
            let factor: Decimal = decimal::parse_literal(&r.factor).map_err(|e| {
                Invalid::new("factor is not a valid decimal").with(format!(
                    "factor \"{}\": {}",
                    r.factor,
                    e.describe()
                ))
            })?;
            if factor <= Decimal::ZERO {
                return Err(Invalid::new("factor must be greater than zero"));
            }
            rounding(r.rounding)
        }
        Rule::CurrencyConversion(_) | Rule::Relationship(_) => Ok(()),
    }
}

fn rounding(r: Rounding) -> Result<(), Invalid> {
    match r.scale() {
        Some(s) if s > MAX_ROUND_SCALE => Err(Invalid::new(
            "rounding scale is above the supported maximum",
        )
        .with(format!("the limit is {MAX_ROUND_SCALE}"))),
        _ => Ok(()),
    }
}

/// Checks RFC 6901 syntax: empty, or starts with `/`, with `~` followed by `0` or `1`.
fn pointer(p: &str) -> Result<(), Invalid> {
    let bad = || Invalid::new("a location is not a valid JSON Pointer").with(format!("\"{p}\""));
    if !p.is_empty() && !p.starts_with('/') {
        return Err(bad());
    }
    let mut chars = p.chars();
    while let Some(c) = chars.next() {
        if c == '~' && !matches!(chars.next(), Some('0' | '1')) {
            return Err(bad());
        }
    }
    Ok(())
}
