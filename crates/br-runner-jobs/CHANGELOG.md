# Changelog

## 0.8.1

Patch of the line 0.8. It follows `br-llm-clients-core` 0.8. No code change.

### Changed

- Depends on `br-agentic-contract` 0.5.1, `br-agentic-harness-contract` 0.4.1 and `br-runner-jobs-client` 0.4.1, each pinned by its git tag. An importer that names a type of these libraries moves its own pins to the same tags with this version: two versions of one library give two copies of its types.

## 0.8.0

The adapters meet the ports as `br-agentic-contract` 0.5.0 and `br-agentic-harness-contract` 0.4.0 state them, on `br-runner-jobs-client` 0.4.0: the versions that follow `br-llm-clients-core` 0.7. No source change in this crate.

### Changed

- Breaking: the dependencies are `br-agentic-contract` 0.5.0, `br-agentic-harness-contract` 0.4.0 and `br-runner-jobs-client` 0.4.0 (per-crate pins, also in the dev-dependencies). The ports, the agent book and the errors that the adapters name are those of these versions, so a runner that gives a book lookup of `br-runner-jobs-client` 0.3, or gives the adapters to a node or a harness on the earlier contracts, no longer compiles: two versions give two copies of these types. `tests/harness_contract_pin.rs` follows the new versions and checks that the dependency graph holds one copy of `br-runner-jobs-client` 0.4.0 and of `br-llm-clients-core` 0.7.0.

## 0.7.0

The adapters build on `br-runner-jobs-client` 0.3.0, which reads the work of version 3 of jobs and its context. No change of the public surface of this crate.

### Changed

- The dependency on `br-runner-jobs-client` is 0.3.0 (per-crate pin), also in the dev-dependencies, and the dev-dependency `contract-jobs` is 0.10.0. The adapters and their tests run unchanged.

## 0.6.0

The adapters meet the ports as `br-agentic-contract` 0.4.0 and `br-agentic-harness-contract` 0.3.0 state them. No change of the public surface of this crate.

### Changed

- The dependencies are `br-agentic-contract` 0.4.0, `br-agentic-harness-contract` 0.3.0, `br-llm-messages` 2.2.0 and `br-runner-jobs-client` 0.2.0 (per-crate pins). The ports it adapts are the same, so the adapters and their tests run unchanged. The pin test follows the new versions.

## 0.5.0

The adapter of the harness mail port meets the port as `br-agentic-harness-contract` 0.2.0 states it. No source change of this crate; `MailPortAdapter` now implements the `MailPort` of `br-agentic-harness-contract` 0.2.0, so a consumer moves to that contract version together with this crate.

### Changed

- The dependency on `br-agentic-harness-contract` is 0.2.0 (per-crate pin). The mail port is the same as in 0.1.0, so `MailPortAdapter` is unchanged and its tests run unchanged.

## 0.4.0

Adds the adapter of the harness mail port of `br-agentic-harness-contract` 0.1.0 and the fixes of the audit of 0.3.0.

### Added

- `MailPortAdapter`, the adapter of the `MailPort` (`items`, `mark_read`, `send`, `documents`), given by `NodeEntry::mail_port`. Listing and marking are those of the incoming adapter, on the same agent book map. Marking hands over the finish of a "Run completed" call notice and then the marker, with no gate. Sending hands the mail into the delivery queue and returns at once, always as the agent of the context: the mail value carries no sender, so the sender rule of the intent has no case to apply. Documents makes one read of the mail and one fetch for each attachment.
- `NodeEntry::with_mail(node, lookup, label)`, the entry of a node that has an inbox for a runner that uses the harness, with no mark gate. An entry made with a gate gives no mail adapter, and an entry made without one gives no incoming adapter.
- The example `agent_and_mail`.
- The dependency on `br-agentic-harness-contract` 0.1.0 (per-crate pin).
- CI step: `check-bus-access.sh br-runner-jobs --none` fails if the Cargo.toml of the crate lists the bus client or a bus crate directly (plain, table or renamed form), or if the source names a subject. The check is direct only; the client crate carries the bus.
- Tests for the sentences that had none: a marker held by a gate, delivered, or removed after `Dropped` leaves the item out of the listing and a later Run lists it again; the node entry makes no call to jobs; the constructors of the adapters are not public; the text forms show no Passport, token, credential or Job id of the Work.

### Changed

- The listing reads jobs once for the unread items and once for each new direct mail, all inside the wait (the intent now says so; one test proves the bound).
- The listing reads the unread items with `unread_sequenced` of `br-runner-jobs-client` 0.1.1. The cursor holds the seq and the item id of the last item of the page (it was the item id alone; a cursor of 0.3.0 is no longer valid and is an error of the port). When the item of a cursor is no longer unread and the adapter holds no earlier read, the listing goes on from the position that the item held in the order of jobs (the items of a fresh read with a seq above the seq of the cursor). It no longer compares item ids (a bug of 0.3.0: jobs orders by sequence number, not by item id).
- The dependency on `br-runner-jobs-client` is 0.1.1 (per-crate pin).
- The `IncomingPortAdapter` holds its mark gate itself.


## 0.3.0

Splits the crate and adapts the incoming port of `br-agentic-contract` 0.3.0. The client part moved to `br-runner-jobs-client` 0.1.0; this crate keeps only the adapters.

### Added

- `IncomingPortAdapter`, the adapter of the incoming port (`items` and `mark_read`), given by `NodeEntry::incoming_port`. It lists the unread items of an agent as `IncomingItem` (a mail item, or a runtime notice for a call notice or a mail notice) and marks them read through the agent book, with the mark gate.

### Changed

- The unit tests of the client moved with it to `br-runner-jobs-client`; the adapter tests stay here.
- The crate depends on `br-runner-jobs-client` 0.1.0 and on `br-agentic-contract` 0.3.0 (per-crate pin).
- `NodeEntry::inbox_port` is `NodeEntry::incoming_port`. `BookLookup` and `book_lookup` are the seam of `br-runner-jobs-client`, taken by `NodeEntry::new` and `NodeEntry::with_inbox`.
- The example `agent_and_inbox` is `agent_and_incoming`.
- A call notice of a kind that this library does not know, and an unread item of a kind that the client does not know, are errors of the port.

### Removed

- Everything that moved to `br-runner-jobs-client` 0.1.0: `JobsClient`, `Work`, `DeliveryQueue` and its types, `AgentBook`, `CallerHandle`, `MailHandle`, the feeds, `Error` and its types, `RefusalReason`, `RunnerType`, the model types, the test double, and the examples `run_one_work` and `call_a_runner`. This crate no longer re-exports any of them; import them from `br-runner-jobs-client`.
- `InboxPortAdapter` and `NodeEntry::inbox_port`: the inbox port of `br-agentic-contract` 0.2 is gone. Sending a mail, giving the documents of a mail and waiting for an item are not in the incoming port; the adapter of the harness mail port is the next minor.

### Breaking

- Every public name listed under Removed, `InboxPortAdapter`, `NodeEntry::inbox_port` and the types of the 0.2 contract.

## 0.2.0

Moves the crate to the wire library `contract-jobs` 0.8.0: the started fact becomes a request with a typed reply, the arrival feed reads the version 2 doorbell through an ephemeral consumer, and the unread read gives the mail notice, the cancel notice and the refusal notice.

### Added

- `RunnerType`: the runner type as a value that the wire accepts (`RunnerType::new`, `InvalidInput` for a bad text).
- `RefusalReason`: the typed reason of a `Refusal`, one case for each word of the wire that `contract-jobs` names and `MailNotYours`, with `Unknown(UnknownWord)` for any other word; `RefusalReason::as_str` and `RefusalReason::from_word` (also `From<&str>` and `From<String>`). `UnknownWord` can only be made by `from_word`, so `Unknown` never holds a known word. It compares with a `str`.
- Public makers for the failures: `Error::refused`, `Refusal::new`, `Refusal::with_retry_after_ms`, `Failure::new` and `CredentialFailure::new`, so that code that stands in for the client can build `Refused`, `Lost` and `Unavailable`.
- Test double: `Call::Started` and `ScriptedJobs::answer_started`.
- `ArrivalSettings`: the acknowledgement wait (`ack_wait`) and the inactivity limit (`inactivity_limit`) of the arrival consumer, given by the importer to `Work::arrival_feed`.

### Changed

- The crate now produces, from the wire, the variants `UnreadItem::MailNotice` (from an unread item of the kind `MAIL_NOTICE`), `CallNoticeKind::JobCancelled` and `CallNoticeKind::Refused` (from the notice types `JOB_CANCELLED` and `REFUSED`), `SyncEnd::Cancelled` (from a cancel notice of a sync call) and `ItemKind::MailNotice` (from the arrival feed).
- The started fact is a request on `jobs.runner.started.{runner_type}` with one reply. It is still the first write of the delivery queue. The queue sends it again, with the same start id, after `Lost`, `Unavailable`, `Unreadable` and the refusal `instance_unknown`; every other refusal is final. The crate no longer publishes a started fact on the status stream.
- The arrival feed reads `integration.evt.jobs.run.item_arrived.v2`. Each feed creates its own ephemeral consumer that starts at new messages, before the replay read. The feed ends with `Lost` when its consumer is gone from the server, and with `InfraMissing` when the stream is gone. The consumer asks for an acknowledgement of each event (wait: the one the importer gives), so an event that the bus wrote to a connection that was then cut is given again after the connection returns: the feed gives it, or ends with `Lost`. An event can come more than once, and the importer removes duplicates by item id. A cut of about 30 seconds or more ends the feed with `Lost`, and a pull error during a shorter cut can end it with `Lost` too. Dropping a feed does not delete its consumer: the server removes it after the inactivity limit that the importer gives, in which nobody pulls it. Every open feed of the process receives and acknowledges every item-arrived event of the platform.
- The arrival consumer is no longer durable and the Fabric creates no consumer for the arrival feed: the one durable consumer that the crate creates is the one of the triggers. Every feed reads every item-arrived event of the platform, so an event that cannot be read gives an `Unreadable` error event on every open feed, and each feed goes on.

### Breaking

- `Work::arrival_feed` takes an `ArrivalSettings`, the acknowledgement wait and the inactivity limit of the arrival consumer. The crate has no default for either value, and a zero value is `InvalidInput` at `Work::arrival_feed`.
- `JobsClient::new` and `ScriptedJobs::new` take a `RunnerType` where they took a `&str`, and `CreateChildInput::new` where it took an `impl Into<String>`; the public field `CreateChildInput::runner_type` is a `RunnerType` where it was a `String`; `CreateChild::runner_type`, `ListedAgent::runner_type` and `JobsClient::runner_type()` are a `RunnerType`.
- `Refusal::reason` is a `RefusalReason` where it was a `String`.
- `Fact::Started` is removed: the started fact is not a publish any more, and the test double records it as `Call::Started`.
- The crate depends on `contract-jobs` 0.8.0, and needs the version 2 doorbell on the event stream.
- The crate needs a jobs server that answers the started request on `jobs.runner.started.{runner_type}` (jobs 0.7). With a server that has no listener on that subject, the started fact fails with `Unavailable`, the queue sends it again with no maximum, and every other write of the Run waits behind it.
- An unread item of the kind `MAIL_NOTICE` without a `message`, and a call notice of the type `JOB_CANCELLED` without a `jobId`, make `MailHandle::unread` and the inbox listing `Unreadable`; in 0.1.0 these kinds were kept as `Unknown`.
- A server that ran 0.1.0 keeps the durable arrival consumers that 0.1.0 created, named `runner_jobs_arrivals_{length of the runner type}_{runner type}_{instance key}`. They have no inactivity limit, so they stay on the server: 0.2.0 neither uses nor deletes them, and an operator deletes them.

## 0.1.0

First release. The jobs side of a runner: a typed client of the jobs service, a delivery queue for each Run, and the adapters of the agent port and of the inbox port of `br-agentic-contract`.

### Added

- `JobsClient`, built from a runner type, an instance key, a reply wait and a `Connection`: `triggers(ack_wait)` and `TriggerFeed` (one `Work` for each trigger, an `Unreadable` error event for a trigger that cannot be read), `claim(claim_id, wait)`, `dispatch_modes()`, `cancel_orders()`, `publish_presence`, `delete_presence` and `presence_time_to_live`. Every wait is a required `Duration`; zero is `InvalidInput`. A missing stream or bucket is `InfraMissing`.
- `Feed<T>` with the events `ModeEvent` and `CancelEvent`: a feed ends only when it is dropped or with a typed error, and a single event that cannot be read is an `Unreadable` error event.
- `Work`, the one door to the calls that belong to a Run: the fields of the wire as received (unknown fields of the trigger kept), `ack`, `give_back` and `terminate` for a trigger, `payload`, `saved_state`, `read_result`, `cancel_own_job`, `log`, and the makers `delivery_queue`, `mail_handle`, `arrival_feed` and `agent_book`.
- `DeliveryQueue` with `QueueSettings`, `QueueObserver`, `IgnoreReports`, `QueueReport`, `QueueState`, `WriteEnd` and `Removal`: first in, first out for each Run, a write is sent again on `Unavailable`, `Lost`, `Unreadable` and a credential fetch failure, dependencies between writes, read markers held behind a mark gate, `drained()` and `state()`. Writes: the started fact (first write), the registrations of agents, mails, read markers, uploads, creates, finishes and cancels of child Jobs, the answer, the saved state, and the plan declared, step started, completed and failed facts.
- `AgentBook`, `CallerHandle`, `CreateChildInput` and `EndWait`: the agents of a Run by key, the calls of the caller side that write into the queue, and the end of a sync call by child Job id.
- `MailHandle` (send, unread items, read one mail, attachment, read marker, agent list) and `ArrivalFeed` with `Arrival`.
- `NodeEntry`, `AgentPortAdapter`, `InboxPortAdapter`, `BookLookup`, `MarkGate` and their helpers `book_lookup`, `mark_gate`, `mark_gate_stored`.
- One error type, `Error`, with `Failure`, `Cause`, `Refusal`, `Operation`, `CredentialFailure` and `CredentialKind`.
- Bus access: `src/runner_transport/` is the one module of the library code that names `async-nats`. It carries the `jobs.*` runner transport and the jobs requests on the bus connection of the `Connection`; the names, frames and ids come from `contract-jobs`. Integration traffic and the published language go through `br-util-nats-fabric`. Streams and buckets are bound and never created. The crate creates the durable consumer of the triggers of the runner type; the Fabric creates the arrival consumer.
- Feature `test-double`: `test_double::ScriptedJobs` with `Call`, `Delivery` and `PresenceRecord`, `trigger_json`, `work_from_trigger`, `memory_caller` with `MemoryScript`, `MemoryCall`, `Answer` and `result_ref`, and the recorded types `ChildCommand`, `CreateChild`, `Fact` and `LogRecord`.
- Three examples: `run_one_work` (the quickstart of the README, checked word for word by a test), `call_a_runner` and `agent_and_inbox`; the tests run all three.
- The tests of the live client run against a real `nats-server -js` and are `#[ignore]`d: `cargo test -p br-runner-jobs -- --ignored --test-threads=1`.

### Behavior

- Opening an arrival feed does not wait for another feed that waits for an event.
- For each child create, finish and cancel, one outcome subscription is opened before the first publish and kept for all the attempts of the write; the queue looks for the outcome (20 ms, or a quarter of what is left of the attempt wait when that is less) before it sends the command again.
- The status facts (started, plan declared, step started, completed, failed) carry a message id (a UUIDv7 that the crate makes when the fact is handed over; for the started fact, derived from the Run id and the start id); a resend carries the same id, and the broker drops a repeat only inside the duplicate window of the status stream.
- The replay read and the run-level read of the arrival feed decode each item alone. A notice type or an item kind that is not known is kept as `Unknown` (`CallNoticeKind::Unknown` with `CallNotice::notice_type`, `ItemKind::Unknown`, `UnreadItem::Unknown`). A bad item ends only the wait of its own child Job.
- A background create depends on the registration of the calling agent.
- Making the delivery queue checks the waits and the async runtime before it spends the single making of the `Work`.
- `Unreadable` errors carry the class and the position of a parse failure and never a value of the payload.
- The `Debug` form of a recorded `CreateChild` hides the Passport.
- The observer of the queue is not called while the agent book holds its lock.
- If the async runtime stops before the queue task has run, the writes left are reported `LeftUnsent` and `drained()` returns.
- The CI fails when `br-runner-jobs` can reach a library of the `br-llm-clients` family other than `br-llm-clients-core`.

### Limits

- Started fact: a publish on the status stream with a message id built from the Run id and the start id. A refusal of the start by jobs does not reach the crate (a later write that jobs refuses ends with the cause `Refused`); the queue sends again a started fact refused with `instance_unknown`.
- The wire carries no fact id for the step started, the completed and the failed facts.
- Outcome of a child create, finish and cancel: no event within the outcome wait is `Lost`; the queue looks for the outcome, then sends the command again, with no maximum, and holds every later write. A cut of the bus session, or a subscription that the bus drops because it is slow, loses the events published during the gap.
- A create whose first send was applied and whose outcome was missed is sent again and keeps being sent again, because jobs gives no event for a repeat it absorbs. A finish sent again after an applied first send reads `Lost` inside the duplicate window of the command stream and ends with the cause `Refused` (`job_terminal`) after it. A cancel sent again after an applied first send reads `Lost` inside the window; after it, jobs accepts it and changes nothing.
- The `Mail` of an `UnreadItem::DirectMail` has empty `to` and `cc`. Attachments of a sent mail go as `text/plain` with an attachment id derived from the mail id and the position.
- The wire gives no notice of a cancelled or refused call and no item for a mail notice. `SyncEnd::Cancelled`, `JobCancelled`, `Refused` and `MailNotice` are never produced from the wire. The end wait of a cancelled sync child Job stays pending until the book is dropped, with no time limit.
- In `MailHandle::unread` and in the inbox listing of an address, one item that cannot be read makes the whole read `Unreadable`. A reply that is malformed as a whole is `Unreadable`, and the queue sends a write again for it with no maximum.
- The arrival consumer is durable, is never deleted, holds the instance key in its name, sees the events of every Run, and its first open replays the whole retained history; each new instance key replays it again. An event for a Run with no open feed is acknowledged and dropped. The size of the replay is the retention of the integration event stream. A `next` dropped during the acknowledgement delays that arrival by the acknowledgement wait; a process that stops between the acknowledgement and the routing loses that live event until the next replay. The replay and the live events can give the same item twice.
- The dispatch mode feed ends with `Lost` after an entry that is not JSON, after an `Unreadable` event.
- The queue is in memory: a crash loses the writes still queued.
- A `Work` from a claim has no trigger: `ack`, `give_back` and `terminate` are `InvalidInput`.
- `delivery_queue` and `agent_book` can be made once for a `Work`.
- Restart data holds `restart_of_run_id` only.
- Feature `test-double`: `ScriptedJobs`, `trigger_json`, `work_from_trigger`, `Delivery`, `PresenceRecord`, `memory_caller`, `MemoryScript`, `MemoryCall`, `Answer` and `result_ref` are off by default and check no wire.
