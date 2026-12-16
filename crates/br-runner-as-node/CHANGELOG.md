# Changelog

## 0.6.1

Patch of the line 0.6. It follows `br-llm-clients-core` 0.8. No code change.

### Changed

- Depends on `br-runner-jobs-client` 0.4.1, pinned by its git tag. An importer that names a type of this library moves its own pin to the same tag with this version: two versions of one library give two copies of its types.

## 0.6.0

The library builds on `br-runner-jobs-client` 0.4.0, which follows `br-agentic-contract` 0.5 and `br-llm-clients-core` 0.7. No source change in this crate.

### Changed

- Breaking: the dependency on `br-runner-jobs-client` is 0.4.0 (per-crate pin, also in the dev-dependencies). The types of `br-runner-jobs-client` that the node names (the runner type, the caller handle, the content and the context of a child Job) are those of 0.4.0, so a runner on `br-runner-jobs-client` 0.3 no longer compiles with this crate: two versions give two copies of these types. `tests/contract_pin.rs` checks the pin by tag and that the dependency graph holds one copy of `br-agentic-contract` 0.5.0, `br-llm-clients-core` 0.7.0 and `br-runner-jobs-client` 0.4.0.

## 0.5.0

A child Job made by the node can add keys to the context it inherits.

### Added

- `JobSpec::with_context(context)` and the field `JobSpec::context`: the keys that the child Job adds to the context it inherits from the Job of the run, ids only. Empty, the default, adds none. The create carries them; the caller handle of `br-runner-jobs-client` refuses a key of the run's context given another value. Tests in `tests/request.rs`.

### Changed

- The dependency on `br-runner-jobs-client` is 0.3.0 (per-crate pin), also in the dev-dependencies. `tests/contract_pin.rs` follows it.

## 0.4.0

The library builds on `br-runner-jobs-client` 0.2.0, so a runner that uses it holds one copy of `br-agentic-contract` 0.4.0. No change of the public surface or of the behaviour.

### Changed

- The dependency on `br-runner-jobs-client` is 0.2.0 (per-crate pin), also in the dev-dependencies. New test `tests/contract_pin.rs` checks the pin and that the dependency graph holds one copy of `br-agentic-contract` and of `br-llm-clients-core`.

## 0.3.1

Released 2026-11-24.

Re-pin on `br-runner-jobs-client` 0.1.1 (was 0.1.0), also in the dev-dependencies. No change of the public surface or of the behaviour. A caller of this crate moves to the same tag of `br-runner-jobs-client`, or the types are two copies.

## 0.3.0

The node builds on `br-runner-jobs-client` 0.1.0 and no longer depends on `br-runner-jobs`.

### Breaking

- `RunnerType` is re-exported from `br-runner-jobs-client`. `RunnerAsNode::new` takes that `RunnerType`, and the caller source gives the `CallerHandle` of `br-runner-jobs-client` 0.1.0. A caller of this crate moves to the same tag of `br-runner-jobs-client`, or the types are two copies.
- Of the libraries of the platform, the crate imports `br-graph-contract` and `br-runner-jobs-client` only. `br-runner-jobs` is no longer a dependency, also in the dev-dependencies: the tests use the `test-double` feature of `br-runner-jobs-client`.

## 0.2.0

Released 2026-11-02.

The node builds on `br-runner-jobs` 0.2.0 and no longer carries a pin of `contract-jobs`.

### Breaking

- `RunnerType` of `br-runner-jobs` replaces the re-export of `SubjectSegment`: `RunnerAsNode::new` takes a `RunnerType`, made with `RunnerType::new("analyst")`. Of the libraries of the platform, the crate imports `br-graph-contract` and `br-runner-jobs` only, and no public type comes from the wire library of jobs.
- The crate uses the types of `br-runner-jobs` 0.2.0, so a caller source gives the `CallerHandle` of that line (the one that `RunContext::caller_handle` of `br-runner-toolkit` 0.1.1 gives).

### Behavior

- `Outcome::Cancelled` now arrives on a live wire: a child Job cancelled by a party other than the node ends the wait with the cancelled end, from the cancel notice of jobs. Your response function decides what it means, as for a failed end; no finish and no cancel is handed over for it. A cancel that also ends the node is seen as the cancel view (event `Cancelled`); if the end reaches the node first, the response function gets it as cancelled and the cancel view then ends its wait. The limit "jobs sends no end for a child Job cancelled by another party" is removed.
- `Outcome::Refusal` keeps the reason as a `String`: the text of the typed reason of `br-runner-jobs` 0.2.0. No change for the caller.
- Known gap, unchanged: inside a map-reduce the instance never gets its caller handle, so it creates no child Job. The fix belongs to `br-runner-toolkit` and `br-flow-nodes`.

## 0.1.0

Released 2026-10-31.

First release. `RunnerAsNode`: a node of `br-graph-contract` that makes another runner do one step of a graph, by a sync child Job of the jobs service.

### Added

- `RunnerAsNode<F>`: kind `programmatic`, subkind `runner_call`, generic over the fields of its graph. `RunnerAsNode::new(name, runner_type, request, response, caller_source)` cannot fail and keeps nothing from one instance to the next; `with_max_attempts(n)` passes the count of Runs that jobs may make to the create as given.
- `SubjectSegment` (re-exported), the validated runner type, made with `SubjectSegment::runner_type(..)`.
- `JobSpec` and `Payload`: the request function gives the payload (`Inline`, `Kept` or `Reference`) and the configuration. A kept payload is handed over as an upload before the create with the same Job id.
- `Outcome` (`Completed`, `Failed`, `Cancelled`, `Refusal`) and `Refusal` (made with `Refusal::new(reason, message)`): what the response function gets. The library never decodes or fetches a Result.
- `CallerSource` and `CallerFuture`: an async function from the instance id to the `CallerHandle` of `br-runner-jobs`; any matching closure is one.
- `Error` with a case for each fault: `CallerSource`, `Upload`, `Create`, `CreateRemoved`, `EndWait`, `UnknownEnd`. It holds the cause as its source and names no error type of `br-runner-jobs`.
- Example `call_a_runner_as_node`, the quickstart of the README, run by the tests against an in-memory caller handle.

### Behavior

- One instance does one step and sends one event: it closes its input at the first input and uses the last state it was given; it awaits the request function, asks the caller source, opens the end wait, hands over the upload (kept payload) and the create, waits for the end, hands over the finish when the end is completed, awaits the response function and sends the event `Result` or `Failed`. It never sends the event `Refused`.
- The node blocks only on the caller source, the end and the two functions; the cancel view ends every one of those waits. It adds no timeout and no retry count and sends nothing again.
- A create that ends `Refused` (also for a refused upload) gives `Outcome::Refusal`; a create removed after a report is the fault `CreateRemoved`, and a create removed as refused with an error that is not a refusal is `CreateRemoved` too. None of them hands over a cancel, also when the cancel view fires before the node hears the end of the create.
- A cancel of the child Job is handed over once, after the create, when the cancel view fires or the end wait gives an error, and only while the sync call is not settled. No finish is handed over after the cancel view. A dropped instance hands over nothing more.
- If the input end is dropped before any input, or the event end is dropped, the instance ends with no event and hands over nothing. A panic in your request function, your response function or your caller source ends the instance with no event.
- The child Job id and the command ids are UUIDv7, new for each instance.
- Known gap: in a map-reduce, an instance waits on its caller source until the host triggers the cancel view, as long as the host cannot make a caller handle for the instances that a map-reduce creates itself.
- Limit: the jobs service sends no end for a child Job cancelled by another party, so `Outcome::Cancelled` for such a child Job does not arrive on a live wire; the instance waits for the cancel view or for an end wait error. Whether a Result reference stays readable after the finish is decided by the jobs service.
