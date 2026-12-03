//! Strict JSON parsing at the trust boundary.
//!
//! Differences from a general-purpose parser, all deliberate:
//! - duplicate object keys are rejected;
//! - only integer numbers that fit `i64`/`u64` are accepted. Fractions,
//!   exponents and out-of-range integers are rejected; decimal quantities
//!   must be written as JSON strings;
//! - input size and nesting depth are bounded.

use crate::error::{ErrorCode, ErrorInfo, InputRole};
use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};
use std::fmt;

const TAG_DUPLICATE: &str = "mp:duplicate_key";
const TAG_NUMBER: &str = "mp:unsupported_number";

struct Strict(Value);

impl<'de> Deserialize<'de> for Strict {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(StrictVisitor)
    }
}

struct StrictVisitor;

impl<'de> Visitor<'de> for StrictVisitor {
    type Value = Strict;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_bool<E>(self, v: bool) -> Result<Strict, E> {
        Ok(Strict(Value::Bool(v)))
    }

    fn visit_i64<E>(self, v: i64) -> Result<Strict, E> {
        Ok(Strict(Value::Number(v.into())))
    }

    fn visit_u64<E>(self, v: u64) -> Result<Strict, E> {
        Ok(Strict(Value::Number(v.into())))
    }

    fn visit_f64<E: de::Error>(self, _v: f64) -> Result<Strict, E> {
        Err(E::custom(TAG_NUMBER))
    }

    fn visit_str<E>(self, v: &str) -> Result<Strict, E> {
        Ok(Strict(Value::String(v.to_owned())))
    }

    fn visit_string<E>(self, v: String) -> Result<Strict, E> {
        Ok(Strict(Value::String(v)))
    }

    fn visit_none<E>(self) -> Result<Strict, E> {
        Ok(Strict(Value::Null))
    }

    fn visit_unit<E>(self) -> Result<Strict, E> {
        Ok(Strict(Value::Null))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Strict, A::Error> {
        let mut items = Vec::new();
        while let Some(Strict(item)) = seq.next_element()? {
            items.push(item);
        }
        Ok(Strict(Value::Array(items)))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Strict, A::Error> {
        let mut object = Map::new();
        while let Some(key) = map.next_key::<String>()? {
            if object.contains_key(&key) {
                return Err(de::Error::custom(format!(
                    "{TAG_DUPLICATE}:{}",
                    truncate(&key)
                )));
            }
            let Strict(value) = map.next_value()?;
            object.insert(key, value);
        }
        Ok(Strict(Value::Object(object)))
    }
}

fn truncate(key: &str) -> String {
    key.chars().take(64).collect()
}

/// Parses `bytes` as strict JSON, enforcing `max_bytes`.
pub(crate) fn parse_strict(
    bytes: &[u8],
    max_bytes: usize,
    role: InputRole,
) -> Result<Value, ErrorInfo> {
    if bytes.len() > max_bytes {
        return Err(ErrorInfo::new(
            ErrorCode::InputTooLarge,
            role,
            "input exceeds the size limit",
        )
        .with_detail(format!(
            "input is {} bytes; the limit is {max_bytes}",
            bytes.len()
        )));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| {
        ErrorInfo::new(ErrorCode::InvalidEncoding, role, "input is not valid UTF-8")
    })?;
    match serde_json::from_str::<Strict>(text) {
        Ok(Strict(value)) => Ok(value),
        Err(err) => Err(classify(&err, role)),
    }
}

fn classify(err: &serde_json::Error, role: InputRole) -> ErrorInfo {
    let text = err.to_string();
    let message = text.as_str();
    if let Some(rest) = message.strip_prefix(TAG_DUPLICATE) {
        let key = rest.trim_start_matches(':');
        let key = key.split(" at line ").next().unwrap_or(key);
        return ErrorInfo::new(ErrorCode::DuplicateKey, role, "duplicate object key")
            .with_detail(format!("key \"{key}\""));
    }
    if message.starts_with(TAG_NUMBER) {
        return ErrorInfo::new(
            ErrorCode::UnsupportedNumber,
            role,
            "only integers within the 64-bit range are accepted as JSON numbers; write decimals as strings",
        );
    }
    if message.starts_with("recursion limit exceeded") {
        return ErrorInfo::new(
            ErrorCode::NestingTooDeep,
            role,
            "nesting depth limit exceeded",
        );
    }
    ErrorInfo::new(
        ErrorCode::InvalidJson,
        role,
        format!(
            "input is not valid JSON (line {}, column {})",
            err.line(),
            err.column()
        ),
    )
    .with_detail(text)
}
