# br-runner-wiring-example

An end-to-end wiring example for a runner author. Not published (`publish = false`), not a library.

It wires the toolkit (`TestHost` over a graph with one programmatic node), the jobs adapters, the Threads adapter and the harness, over the in-process doubles the crates ship. Two variants run the same flow:

| Variant | Wiring |
|---|---|
| `Harness` | `NodeEntry::with_mail` gives the mail port; the harness takes the mail port and the Threads adapter as its history (`HarnessHistory`); the harness incoming port marks a mail read only when `stored` of the history answers `Stored` |
| `Gate` | `NodeEntry::with_inbox` with a `MarkGate` made from `ThreadAccessAdapter::entry_stored` (`Stored` or `Dropped`); no harness |

The node lists the unread mail, writes it as an input turn to the thread, marks it read, and waits until the listing no longer holds it.

`cargo run -p br-runner-wiring-example --example end_to_end` runs both variants. `cargo test -p br-runner-wiring-example` proves: a mail is marked read in jobs only after the thread entry is stored, a mail stays unread while the thread write is not taken, a mail stays unread when the store fails, and the toolkit drives the run.

## Compaction

`src/compaction` wires a ReAct node of `br-agentic-nodes` on the harness of `br-agentic-harness`, the way a runner wires it: the harness client adapter around the model client (`Harness::client`), the harness incoming adapter as the node's incoming port (no mail port: it serves compaction only), the run opened with a `CompactionPolicy` and closed for its reports, and the compaction order call (`CompactionOrderCall::compact`). The model client is the mock of `br-llm-clients-mock`, built with or without the native compaction capability. The thread is served to the reads of the Threads adapter from a conversation built with `br-llm-messages`; the writes are read back from the Threads test double.

`cargo test -p br-runner-wiring-example --test compaction` proves: an order makes one summary call and stores the Compaction entry in a new AI turn closed Completed, and no node runs; an empty thread is not compacted; a threshold crossed after a tool round compacts at the boundary, and the next request starts at the checkpoint; a threshold crossed by a final answer stores the entry in a new input turn and starts no new pass; a client that declares native compaction gets a native request, one that does not gets a text request with tool calls forbidden; a summary answer that is a tool call or is cut by the output limit is not made, and the reply goes on with no second summary call; a run with no policy, or no threshold, behaves as before; a keep other than zero is refused at open.

`examples/live_compaction` runs the same wiring on a real provider (`br-llm-clients-anthropic` or `br-llm-clients-gcp-vertex`), run by hand with credentials in the environment: a low threshold crossed by a tool round, the summary call (native, or text when `LIVE_SUMMARY=text` hides the native capability), and the step after it. The cache lifetime is set through the cache options of the client settings (`LIVE_TTL=5m|1h`). It prints the request id, usage and raw usage of every call and the compaction reports. The head of `examples/live_compaction/main.rs` lists the variables. `examples/live_tool_ban` sends, per round, a warm-up request, then the text summary request without and with the ban on tool calls, and prints the cache read and write tokens of each call (`LIVE_CONTROL=1` sends the warm-up twice instead).

## Pins

| Crate | Tag |
|---|---|
| `br-agentic-contract` | `br-agentic-contract/v0.3.0` |
| `br-agentic-harness-contract` | `br-agentic-harness-contract/v0.2.0` |
| `br-agentic-harness` | `br-agentic-harness/v0.2.0` |
| `br-runner-jobs-client` | `br-runner-jobs-client/v0.1.1` |
| `br-runner-jobs` | `br-runner-jobs/v0.5.0` |
| `br-runner-threads` | `br-runner-threads/v0.8.0` |
| `br-runner-toolkit` | `br-runner-toolkit/v0.3.1` |
