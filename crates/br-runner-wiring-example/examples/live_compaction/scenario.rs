//! The texts of the live run: a system prompt long enough to be cached, a lookup result long
//! enough to cross the threshold, and a request that needs one lookup.

use std::fmt::Write;

pub const ASK: &str = "Use the lookup tool once to get the quarterly figures. Then give the revenue of row 7 in one short sentence.";
/// The further reply: its answer is in the thread only through the compaction of the first.
pub const FURTHER: &str = "Without the tool, what was the revenue of row 7 again?";
pub const BASE: &str = "Summarize the conversation. Quote the pending human request word for word, then the facts found and the work that remains.";

/// About 4 900 tokens: above the smallest cacheable prefix of the current Claude models.
pub fn prompt() -> String {
    let mut text = String::from(
        "You are the analyst. Use the lookup tool for figures. Answer in one short sentence.\n\nGlossary of the report:\n",
    );
    for n in 1..=150 {
        let _ = writeln!(
            text,
            "Term {n}: the reporting measure number {n}, counted per region and per quarter, code M{n:04}."
        );
    }
    text
}

/// About 3 000 tokens.
pub fn tool_result() -> String {
    let mut text = String::from("Quarterly figures:\n");
    for n in 1..=100 {
        let _ = writeln!(
            text,
            "Row {n}: region R{r}, quarter Q{q}, revenue {rev} thousand, cost {cost} thousand.",
            r = n % 7,
            q = n % 4 + 1,
            rev = 100 + n * 3,
            cost = 50 + n * 2
        );
    }
    text
}
