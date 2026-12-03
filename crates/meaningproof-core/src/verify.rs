use crate::contract::Contract;
use crate::error::{ErrorCode, ErrorInfo, InputRole};
use crate::evaluate;
use crate::json::parse_strict;
use crate::outcome::aggregate;
use crate::report::{ContractRef, Disclosure, Report};

/// Resource limits applied to each input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Maximum size in bytes of each of the contract, source and target documents.
    pub max_input_bytes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_input_bytes: 8 * 1024 * 1024,
        }
    }
}

/// Verification options. The default discloses no input-derived values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub limits: Limits,
    pub disclosure: Disclosure,
}

impl From<Limits> for Options {
    fn from(limits: Limits) -> Self {
        Self {
            limits,
            disclosure: Disclosure::default(),
        }
    }
}

/// Verifies `target` against `source` under the semantic `contract`.
///
/// All three arguments are raw JSON bytes and are treated as untrusted. The
/// function never panics on malformed input and never performs I/O. Passing a
/// [`Limits`] value uses the default (redacted) disclosure.
#[must_use]
pub fn verify(
    contract: &[u8],
    source: &[u8],
    target: &[u8],
    options: impl Into<Options>,
) -> Report {
    let options = options.into();
    verify_inner(contract, source, target, options.limits).with_disclosure(options.disclosure)
}

fn verify_inner(contract: &[u8], source: &[u8], target: &[u8], limits: Limits) -> Report {
    let contract_value = match parse_strict(contract, limits.max_input_bytes, InputRole::Contract) {
        Ok(v) => v,
        Err(e) => return Report::failed(None, e),
    };
    let contract: Contract = match serde_json::from_value(contract_value) {
        Ok(c) => c,
        Err(e) => {
            return Report::failed(
                None,
                ErrorInfo::new(
                    ErrorCode::InvalidContract,
                    InputRole::Contract,
                    "contract structure is invalid",
                )
                .with_detail(e.to_string()),
            )
        }
    };
    if !contract.version_supported() {
        return Report::failed(
            None,
            ErrorInfo::new(
                ErrorCode::UnsupportedContractVersion,
                InputRole::Contract,
                "contract version is not supported by this engine",
            )
            .with_detail(format!("contract version is \"{}\"", contract.version)),
        );
    }
    if let Err(invalid) = contract.validate() {
        let mut error = ErrorInfo::new(
            ErrorCode::InvalidContract,
            InputRole::Contract,
            invalid.message,
        );
        if let Some(detail) = invalid.detail {
            error = error.with_detail(detail);
        }
        return Report::failed(None, error);
    }
    let reference = ContractRef {
        id: contract.id.clone(),
        version: contract.version.clone(),
    };

    let source = match parse_strict(source, limits.max_input_bytes, InputRole::Source) {
        Ok(v) => v,
        Err(e) => return Report::failed(Some(reference), e),
    };
    let target = match parse_strict(target, limits.max_input_bytes, InputRole::Target) {
        Ok(v) => v,
        Err(e) => return Report::failed(Some(reference), e),
    };

    let results: Vec<_> = contract
        .rules
        .iter()
        .map(|rule| evaluate::evaluate_rule(rule, &source, &target))
        .collect();
    let outcome = aggregate(results.iter().map(|r| r.outcome));
    Report::evaluated(reference, outcome, results)
}
