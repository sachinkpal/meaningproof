use super::presence::{gate, slot, Gate, Slot};
use crate::contract::{MonetaryRule, Representation};
use crate::decimal::{self, DecimalError};
use crate::outcome::Outcome;
use crate::report::{ReasonCode, RuleResult};
use rust_decimal::Decimal;
use serde_json::Value;

const KIND: &str = "monetary";

/// Verifies that a monetary amount and its currency are preserved.
///
/// Both amounts are normalized to major units exactly. The currency must be
/// present in both documents and identical. The target must equal the source
/// after the contract's rounding policy; no tolerance is applied.
pub(super) fn evaluate(rule: &MonetaryRule, source: &Value, target: &Value) -> RuleResult {
    let fail =
        |outcome, code, message: String| RuleResult::new(&rule.id, KIND, outcome, code, message);

    let (src_raw, tgt_raw) = match gate(
        slot(source, &rule.source.amount),
        slot(target, &rule.target.amount),
        rule.optional,
        rule.nullable,
    ) {
        Gate::Done(outcome, code, message) => return fail(outcome, code, message.to_owned()),
        Gate::Proceed(s, t) => (s, t),
    };

    let src = match major(src_raw, rule.source.representation) {
        Ok(d) => d,
        Err(e) => {
            return fail(
                Outcome::Error,
                ReasonCode::MalformedValue,
                format!("source amount: {}", e.describe()),
            )
        }
    };
    let tgt = match major(tgt_raw, rule.target.representation) {
        Ok(d) => d,
        Err(e) => {
            return fail(
                Outcome::Error,
                ReasonCode::MalformedValue,
                format!("target amount: {}", e.describe()),
            )
        }
    };

    let src_currency = currency(slot(source, &rule.source.currency), "source");
    let tgt_currency = currency(slot(target, &rule.target.currency), "target");
    let (sc, tc) = match (src_currency, tgt_currency) {
        (Err(e), _) | (_, Err(e)) => return fail(e.0, e.1, e.2),
        (Ok(s), Ok(t)) => (s, t),
    };
    if sc != tc {
        return fail(
            Outcome::Fail,
            ReasonCode::CurrencyMismatch,
            "currency differs between source and target".to_owned(),
        )
        .with_values(
            format!("{src} {sc}"),
            format!("{src} {sc}"),
            format!("{tgt} {tc}"),
        );
    }

    let expected = decimal::apply_rounding(src, rule.rounding.mode());
    let shown = |d: &Decimal| format!("{d} {sc}");
    if expected == tgt {
        return fail(
            Outcome::Pass,
            ReasonCode::Ok,
            "amount and currency preserved".into(),
        )
        .with_values(shown(&src), shown(&expected), shown(&tgt));
    }
    let (code, message) = if !expected.is_zero() && tgt == -expected {
        (ReasonCode::SignChange, "amount sign changed")
    } else {
        (
            ReasonCode::ValueMismatch,
            "target amount differs from the expected value",
        )
    };
    fail(Outcome::Fail, code, message.into()).with_values(
        shown(&src),
        shown(&expected),
        shown(&tgt),
    )
}

fn major(value: &Value, representation: Representation) -> Result<Decimal, DecimalError> {
    let parsed = decimal::parse_value(value)?;
    match representation {
        Representation::Decimal {} => Ok(parsed),
        Representation::MinorUnits { exponent } => decimal::minor_to_major(parsed, exponent),
    }
}

type CurrencyProblem = (Outcome, ReasonCode, String);

/// A currency code must be present and consist of three uppercase ASCII letters.
/// Membership in the ISO 4217 list is not checked by this version.
fn currency(slot: Slot<'_>, side: &str) -> Result<String, CurrencyProblem> {
    match slot {
        Slot::Absent | Slot::Null => Err((
            Outcome::Fail,
            ReasonCode::CurrencyMissing,
            format!("{side} currency is missing"),
        )),
        Slot::Value(Value::String(s))
            if s.len() == 3 && s.bytes().all(|b| b.is_ascii_uppercase()) =>
        {
            Ok(s.clone())
        }
        Slot::Value(_) => Err((
            Outcome::Error,
            ReasonCode::MalformedValue,
            format!("{side} currency must be three uppercase ASCII letters"),
        )),
    }
}
