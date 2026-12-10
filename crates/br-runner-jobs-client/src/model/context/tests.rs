use super::{JobContext, check_additions};
use crate::error::Error;

fn context(entries: &[(&str, &str)]) -> JobContext {
    entries
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

fn code_of(result: Result<(), Error>) -> String {
    match result {
        Err(Error::InvalidInput(text)) => text.split(':').next().unwrap_or_default().to_owned(),
        other => panic!("not an invalid input: {other:?}"),
    }
}

#[test]
fn given_no_addition_then_any_held_context_passes() {
    let held = context(&[("conversation", "c-1")]);
    assert!(check_additions(&held, &JobContext::new()).is_ok());
}

#[test]
fn given_a_new_key_and_a_held_key_with_the_same_value_then_it_passes() {
    let held = context(&[("a", "1")]);
    assert!(check_additions(&held, &context(&[("a", "1"), ("b", "2")])).is_ok());
}

#[test]
fn given_a_held_key_with_another_value_then_context_conflict_names_the_key_and_not_the_values() {
    let held = context(&[("application", "held-value")]);
    let result = check_additions(&held, &context(&[("application", "other-value")]));
    let Err(Error::InvalidInput(text)) = &result else {
        panic!("{result:?}");
    };
    assert!(text.starts_with("context_conflict: "), "{text}");
    assert!(text.contains("application"), "{text}");
    assert!(
        !text.contains("held-value") && !text.contains("other-value"),
        "{text}"
    );
}

#[test]
fn given_a_key_that_breaks_the_grammar_then_invalid_context() {
    let long = "k".repeat(65);
    for key in ["1a", "Ab", "a-b", "", "é", long.as_str()] {
        let result = check_additions(&JobContext::new(), &context(&[(key, "v")]));
        assert_eq!(code_of(result), "invalid_context", "{key}");
    }
    let longest = "k".repeat(64);
    for key in ["a", "a_1", "z9", longest.as_str()] {
        assert!(
            check_additions(&JobContext::new(), &context(&[(key, "v")])).is_ok(),
            "{key}"
        );
    }
}

#[test]
fn given_a_value_that_breaks_the_rule_then_invalid_context() {
    let long = "é".repeat(257);
    for value in ["", "a\nb", "\u{7f}", long.as_str()] {
        let result = check_additions(&JobContext::new(), &context(&[("k", value)]));
        assert_eq!(code_of(result), "invalid_context");
    }
    let longest = "é".repeat(256);
    assert!(check_additions(&JobContext::new(), &context(&[("k", longest.as_str())])).is_ok());
}

#[test]
fn given_33_keys_once_merged_then_context_too_large_and_32_pass() {
    let held: JobContext = (0..16).map(|i| (format!("h{i}"), "v".to_owned())).collect();
    let sixteen: JobContext = (0..16).map(|i| (format!("a{i}"), "v".to_owned())).collect();
    assert!(check_additions(&held, &sixteen).is_ok());
    let seventeen: JobContext = (0..17).map(|i| (format!("a{i}"), "v".to_owned())).collect();
    assert_eq!(
        code_of(check_additions(&held, &seventeen)),
        "context_too_large"
    );
}

#[test]
fn given_more_than_4096_bytes_once_merged_then_context_too_large_and_4096_pass() {
    // 16 entries of key "kNN" (3 bytes) and a value of 253 bytes: 4096 bytes.
    let at_limit: JobContext = (10..26)
        .map(|i| (format!("k{i}"), "v".repeat(253)))
        .collect();
    assert!(check_additions(&JobContext::new(), &at_limit).is_ok());
    let held = context(&[("x", "y")]);
    assert_eq!(
        code_of(check_additions(&held, &at_limit)),
        "context_too_large"
    );
}
