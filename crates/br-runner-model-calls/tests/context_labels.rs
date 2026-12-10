use std::collections::BTreeMap;

use br_runner_model_calls::ModelCallContext;
use uuid::Uuid;

fn context() -> ModelCallContext {
    ModelCallContext::new(Uuid::now_v7(), Uuid::now_v7(), 1, Uuid::now_v7())
}

fn job_context() -> BTreeMap<String, String> {
    [
        ("conversation", "c-1"),
        ("application", "a-1"),
        ("runner", "from-the-context"),
        ("role", "from-the-context"),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_owned(), value.to_owned()))
    .collect()
}

fn label<'a>(context: &'a ModelCallContext, key: &str) -> Option<&'a str> {
    context.labels().get(key).map(String::as_str)
}

#[test]
fn given_the_labels_of_the_host_first_then_the_entries_of_the_context_never_replace_them() {
    let context = context()
        .with_label("runner", "ru-example")
        .with_label("role", "drafter")
        .with_context_labels(&job_context());
    assert_eq!(label(&context, "runner"), Some("ru-example"));
    assert_eq!(label(&context, "role"), Some("drafter"));
    assert_eq!(label(&context, "conversation"), Some("c-1"));
    assert_eq!(label(&context, "application"), Some("a-1"));
    assert_eq!(context.labels().len(), 4);
}

#[test]
fn given_the_entries_of_the_context_first_then_the_labels_of_the_host_replace_them() {
    let context = context()
        .with_context_labels(job_context())
        .with_label("runner", "ru-example")
        .with_label("role", "drafter");
    assert_eq!(label(&context, "runner"), Some("ru-example"));
    assert_eq!(label(&context, "role"), Some("drafter"));
    assert_eq!(label(&context, "conversation"), Some("c-1"));
}

#[test]
fn given_an_empty_context_then_the_labels_are_unchanged() {
    let context = context()
        .with_label("runner", "ru-example")
        .with_context_labels(BTreeMap::<String, String>::new());
    assert_eq!(context.labels().len(), 1);
}
