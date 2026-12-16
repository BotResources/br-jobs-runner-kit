# Changelog

## 0.4.1

Patch of the line 0.4. It follows `br-llm-clients-core` 0.8. No code change.

### Changed

- Depends on `br-agentic-contract` 0.5.1, each pinned by its git tag. An importer that names a type of these libraries moves its own pins to the same tags with this version: two versions of one library give two copies of its types.

## 0.4.0

The library follows `br-agentic-contract` 0.5, which follows `br-llm-clients-core` 0.7. No code change.

### Changed

- Breaking: the dependency on `br-agentic-contract` is 0.5.0 (was 0.4.0). The error of a port (`PortError`) and the future that the book lookup gives (`PortFuture`) are those of that version, so a book lookup or an adapter library written against `br-agentic-contract` 0.4 no longer compiles with this crate: two versions give two copies of the error of a port. `contract-jobs` stays 0.10.0. `tests/contract_pin.rs` checks the pin and that the dependency graph holds one copy of `br-agentic-contract` 0.5.0 and of `br-llm-clients-core` 0.7.0.

## 0.3.0

The work of version 3 of the jobs service, which carries the context of the Job, and the create of a child Job with a context. Built on `contract-jobs` 0.10.0 (jobs 0.11). Deploy jobs 0.11 first.

### Changed

- Breaking: the trigger feed reads `jobs.trigger.v3.{runner_type}` through a new durable, `runner_jobs_trigger_v3_{runner_type}`, beside the version 2 durable `runner_jobs_trigger_{runner_type}` of earlier releases, which this crate neither uses nor deletes. A claim is a `ClaimV3` on `jobs.claim.v3.{runner_type}`, answered with a `ClaimReplyV3`. The crate reads no work of version 2. See the README, section "Work of version 3 and its context", for the rolling update and the rollback.
- Breaking: a child Job is created with `integration.cmd.jobs.job.create.v4` (`CreateJobV4`, envelope version 4); the making of the jobs client checks the command stream with the coordinates of `create.v4`.
- Breaking: `CreateChild` has a new public field `context`; `CreateChildInput` (`#[non_exhaustive]`) has a new public field `context`, empty by default.
- The dependency on `contract-jobs` is 0.10.0. `tests/contract_pin.rs` checks the pin and the one copy in the lock.

### Added

- `Work::context()` and `JobContext` (`BTreeMap<String, String>`): the context of the Job as the work carries it, empty when the Job has none. A context with a value that is not text makes the trigger or the claim reply `Unreadable`.
- `CallerHandle::create_child` checks the keys that `CreateChildInput::context` adds against the context of the Work, with the rules and the reason codes of jobs (`invalid_context`, `context_conflict`, `context_too_large`): a refusal is `InvalidInput` whose text starts with the code, names a conflicting key and never a value, and nothing is handed over.
- `RefusalReason::QuotaExhausted`, `ContextConflict`, `InvalidContext` and `ContextTooLarge`: the creation refusals that `contract-jobs` 0.10.0 names.
- Test double: `trigger_json` gives a trigger of version 3 with an empty context; `trigger_json_with_context` gives one with a context; `memory_caller_with_context` gives a memory caller whose Work carries a context.

## 0.2.0

The types of `br-agentic-contract` that this library names are those of `br-agentic-contract` 0.4.0. Nothing else changes.

### Changed

- The dependency on `br-agentic-contract` is 0.4.0 (per-crate pin). New test `tests/contract_pin.rs` checks the pin and the one copy in the lock.

## 0.1.1

### Added

- `NewMailInput::new(mail_id, from_address, author, source_conversation, subject, body)`: `NewMailInput` is `#[non_exhaustive]` and had no way to be made outside this crate, so an adapter library could not send a mail. The recipients and attachments start empty and the public fields set them.
- The jobs seq of an unread item: `MailHandle::unread_sequenced(address) -> Result<Vec<SequencedItem>, Error>`, and `SequencedItem { seq: i64, item: UnreadItem }` (`#[non_exhaustive]`, public fields). `seq` is the `seq` that the wire of the unread items carries for every item (its identity in insert order; jobs orders the unread items by it), in the order of the wire. It is decoded with the other fields: an item whose `seq` is missing, null or not an integer that fits an `i64` makes the read `Unreadable`. `UnreadItem` and `MailHandle::unread` are unchanged (adding a field to the variants of `UnreadItem` would break its exhaustive variants), so `unread` still reads an item whose `seq` is absent.

## 0.1.0

New library: the typed client of the jobs service for a runner, and the machinery that a runner needs around it. It is the client part of `br-runner-jobs` 0.2.0, copied as it is, with its unit tests, its test double and its examples `run_one_work` and `call_a_runner`. `br-runner-jobs` is unchanged by this release.

### Added

- The client, the Work, the delivery queue, the agent book, the caller handle, the mail handle, the end wait, the feeds, the bus transport, the errors (`Error`, `RefusalReason`) and `RunnerType`, with the behaviour of `br-runner-jobs` 0.2.0.
- The seams `BookLookup` (with `book_lookup`) and `QueueObserver`, both with no default.
- Public surface for adapter libraries, with the same shape as in `br-runner-jobs` 0.2.0 and nothing added: `Backend` and the wire items of its calls (`Fact`, `LogRecord`, `CreateChild`, `ChildCommand`), the raw feed and trigger source it gives (`RawFeed`, `TriggerSource`), and the types its signatures name (`TriggerDelivery`, `IncomingTrigger`, `ChildSession`, `BoxFuture`); `WorkCore` (public type, private fields, read access only: `ids`, `run_id` and `mail_handle`, the one call added to the surface; no access to the parent Job, the Initial Job, the Passport or the `Backend`, other than the Job that `ids` carries, and none to the once-guards of the delivery queue and of the agent book; this limit holds for `WorkCore` only) and `WorkIds`; `Write` and `QueueWriter` (the trusted-adapter path: a holder of `AgentBook::queue_writer()` can queue a create with any Passport and Job ids through `Write::Create` and the public fields of `CreateChild`; nothing validates them); `BookedAgentRef`, `RegistrationEnd`, `EntryKind`, `MailEntry`, `Recipients`, `ItemWatch` and `Wake`; and the methods of `AgentBook` that the adapters call (`agent_for`, `holds_inbox`, `key_of`, `registration_end`, `registration_queued`, `arrival_state`, `queue_writer`, `core`, `record_listed`, `listed`, `take_mail`, `mark`, `keep_snapshot`, `snapshot`, `drop_snapshot`, `keep_recipients`, `recipients`, `marked_items`, `subscribe_items`).
- `ChildCommand::Create` keeps the 0.2 shape `Create(CreateChild)`; the enum carries one `#[allow(clippy::large_enum_variant)]`, the only allowance of the crate.
- Feature `test-double`: the scripted jobs and the in-memory caller side.

### Not in this library

- The adapters of the agent port and of the incoming port, the node entry and the mark gate stay in `br-runner-jobs`.
