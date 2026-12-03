use super::presence::{gate, slot, Gate, Slot};
use crate::contract::QuantityRule;
use crate::decimal;
use crate::outcome::Outcome;
use crate::report::{ReasonCode, RuleResult};
use serde_json::Value;

const KIND: &str = "quantity";

/// Verifies `target = round(source * factor)` for a quantity whose unit labels
/// are declared in the contract.
///
/// The factor is supplied by the contract author. This version does not
/// validate it against a unit registry such as UCUM.
pub(super) fn evaluate(rule: &QuantityRule, source: &Value, target: &Value) -> RuleResult {
    let result =
        |outcome, code, message: String| RuleResult::new(&rule.id, KIND, outcome, code, message);

    let (src_raw, tgt_raw) = match gate(
        slot(source, &rule.source.value),
        slot(target, &rule.target.value),
        rule.optional,
        rule.nullable,
    ) {
        Gate::Done(outcome, code, message) => return result(outcome, code, message.to_owned()),
        Gate::Proceed(s, t) => (s, t),
    };

    let src = match decimal::parse_value(src_raw) {
        Ok(d) => d,
        Err(e) => {
            return result(
                Outcome::Error,
                ReasonCode::MalformedValue,
                format!("source value: {}", e.describe()),
            )
        }
    };
    let tgt = match decimal::parse_value(tgt_raw) {
        Ok(d) => d,
        Err(e) => {
            return result(
                Outcome::Error,
                ReasonCode::MalformedValue,
                format!("target value: {}", e.describe()),
            )
        }
    };
    let factor = match decimal::parse_literal(&rule.factor) {
        Ok(d) => d,
        Err(e) => {
            return result(
                Outcome::Error,
                ReasonCode::MalformedValue,
                format!("factor: {}", e.describe()),
            )
        }
    };

    for (side, document, unit_pointer, expected) in [
        (
            "source",
            source,
            &rule.source.unit,
            &rule.source.expected_unit,
        ),
        (
            "target",
            target,
            &rule.target.unit,
            &rule.target.expected_unit,
        ),
    ] {
        match slot(document, unit_pointer) {
            Slot::Value(Value::String(actual)) if actual == expected => {}
            Slot::Value(Value::String(actual)) => {
                return result(
                    Outcome::Fail,
                    ReasonCode::UnitMismatch,
                    format!("{side} unit does not match the unit declared in the contract"),
                )
                .with_detail(format!(
                    "data has \"{actual}\", contract expects \"{expected}\""
                ));
            }
            Slot::Value(_) => {
                return result(
                    Outcome::Error,
                    ReasonCode::MalformedValue,
                    format!("{side} unit must be a string"),
                );
            }
            Slot::Absent | Slot::Null => {
                return result(
                    Outcome::Fail,
                    ReasonCode::UnitMismatch,
                    format!("{side} unit is missing"),
                );
            }
        }
    }

    let Some(scaled) = decimal::exact_mul(src, factor) else {
        return result(
            Outcome::Error,
            ReasonCode::NumericOverflow,
            "the exact product is outside the supported range or precision".into(),
        );
    };
    let expected = decimal::apply_rounding(scaled, rule.rounding.mode());
    let (su, tu) = (&rule.source.expected_unit, &rule.target.expected_unit);
    if expected == tgt {
        result(
            Outcome::Pass,
            ReasonCode::Ok,
            "quantity preserved under the declared conversion".into(),
        )
    } else {
        let (code, message) = if !expected.is_zero() && tgt == -expected {
            (ReasonCode::SignChange, "quantity sign changed")
        } else {
            (
                ReasonCode::ValueMismatch,
                "target quantity differs from the expected value",
            )
        };
        result(Outcome::Fail, code, message.into())
    }
    .with_values(
        format!("{src} {su}"),
        format!("{expected} {tu}"),
        format!("{tgt} {tu}"),
    )
}
