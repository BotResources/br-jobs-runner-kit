use serde_json::json;

use super::*;
use crate::error::Error;
use crate::model::JobContext;

fn entries(pairs: &[(&str, &str)]) -> JobContext {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn given_a_trigger_of_version_3_with_a_context_when_read_then_the_work_gives_it_as_received() {
    let value = trigger_with(&[(
        "context",
        json!({ "conversation": "c-1", "application": "a-2" }),
    )]);
    let work = work_of(&jobs(), value);
    assert_eq!(
        work.context(),
        &entries(&[("application", "a-2"), ("conversation", "c-1")])
    );
    assert!(work.unknown_fields().is_empty());
}

#[test]
fn given_a_trigger_with_an_empty_or_a_missing_context_when_read_then_the_context_is_empty() {
    assert!(work(&jobs()).context().is_empty());
    assert!(
        work_of(&jobs(), trigger_without("context"))
            .context()
            .is_empty()
    );
}

#[test]
fn given_a_context_whose_value_is_not_text_when_read_then_the_trigger_is_unreadable() {
    let value = trigger_with(&[("context", json!({ "conversation": 7 }))]);
    match work_from_trigger(&jobs(), value) {
        Err(unreadable) => {
            assert!(matches!(unreadable.error, Error::Unreadable(_)));
            assert_eq!(unreadable.run_id, Some(id(RUN)));
        }
        Ok(_) => panic!("a Work was made"),
    }
}
