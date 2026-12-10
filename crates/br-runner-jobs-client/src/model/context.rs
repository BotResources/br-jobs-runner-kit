use std::collections::BTreeMap;

use contract_jobs::context::{
    CONTEXT_KEY_MAX_LEN, CONTEXT_MAX_BYTES, CONTEXT_MAX_KEYS, CONTEXT_VALUE_MAX_CHARS,
};
use contract_jobs::event_v2::{
    REASON_CONTEXT_CONFLICT, REASON_CONTEXT_TOO_LARGE, REASON_INVALID_CONTEXT,
};

use crate::error::Error;

/// The context of a Job: a map of texts, ids only, that whoever asked for the
/// Job gave. A child Job starts with the context of its parent; its creator
/// may add keys, never change or remove one.
pub type JobContext = BTreeMap<String, String>;

fn refused(code: &str, text: &str) -> Error {
    Error::invalid(format!("{code}: {text}"))
}

fn key_is_valid(key: &str) -> bool {
    let mut chars = key.chars();
    let starts_well = chars.next().is_some_and(|first| first.is_ascii_lowercase());
    let rest_well = chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    starts_well && rest_well && key.len() <= CONTEXT_KEY_MAX_LEN
}

fn value_is_valid(value: &str) -> bool {
    let chars = value.chars().count();
    (1..=CONTEXT_VALUE_MAX_CHARS).contains(&chars) && !value.chars().any(char::is_control)
}

/// Checks the keys that a creation adds below a Job whose context is `held`,
/// with the rules and the reason codes of the jobs service. The text of an
/// error starts with the reason code; it names a conflicting key, never a
/// value.
pub(crate) fn check_additions(held: &JobContext, additions: &JobContext) -> Result<(), Error> {
    let mut merged = held.clone();
    for (key, value) in additions {
        if !key_is_valid(key) {
            return Err(refused(
                REASON_INVALID_CONTEXT,
                "a key of the context breaks the rule of keys",
            ));
        }
        if !value_is_valid(value) {
            return Err(refused(
                REASON_INVALID_CONTEXT,
                "a value of the context breaks the rule of values",
            ));
        }
        match held.get(key) {
            Some(kept) if kept == value => {}
            Some(_) => {
                return Err(refused(
                    REASON_CONTEXT_CONFLICT,
                    &format!("the context of the Work holds the key {key} with another value"),
                ));
            }
            None => {
                merged.insert(key.clone(), value.clone());
            }
        }
    }
    let keys = merged.len();
    let bytes: usize = merged
        .iter()
        .map(|(key, value)| key.len() + value.len())
        .sum();
    if keys > CONTEXT_MAX_KEYS || bytes > CONTEXT_MAX_BYTES {
        return Err(refused(
            REASON_CONTEXT_TOO_LARGE,
            &format!(
                "the merged context holds {keys} keys and {bytes} bytes, \
                 above {CONTEXT_MAX_KEYS} keys or {CONTEXT_MAX_BYTES} bytes"
            ),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
