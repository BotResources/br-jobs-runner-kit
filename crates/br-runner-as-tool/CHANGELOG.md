# Changelog

## 0.6.1

Patch of the line 0.6. It follows `br-llm-clients-core` 0.8. No code change.

### Changed

- Depends on `br-llm-clients-core` 0.8.0, `br-agentic-contract` 0.5.1 and `br-runner-jobs-client` 0.4.1, each pinned by its git tag. An importer that names a type of these libraries moves its own pins to the same tags with this version: two versions of one library give two copies of its types.

## 0.6.0

The library builds on `br-runner-jobs-client` 0.4.0, `br-agentic-contract` 0.5.0 and `br-llm-clients-core` 0.7.0. No source change in this crate.

### Changed

- Breaking: the dependencies are `br-runner-jobs-client` 0.4.0 (also in the dev-dependencies), `br-agentic-contract` 0.5.0 and `br-llm-clients-core` 0.7.0 (per-crate pins). The caller handle, the `Tool`, the `ToolSpec` and the argument schema are those of these versions, so a runner that gives a caller handle of `br-runner-jobs-client` 0.3 or an argument schema of `br-llm-clients-core` 0.6, or that lists the `Tool` for a node on `br-agentic-contract` 0.4, no longer compiles: two versions give two copies of these types. `tests/dependencies.rs` checks the three pins by tag and version, that the dependency graph holds one copy of each at that version, and that it holds no `br-runner-jobs`.

## 0.5.0

The child Jobs of a tool can add keys to the context they inherit.

### Added

- `RunnerTool::context(context)`: the keys that every child Job of the tool adds to the context it inherits from the Job of the run, ids only. Without it the create adds none. The caller handle of `br-runner-jobs-client` refuses a key of the run's context given another value. Tests in `tests/sync_waits.rs`.

### Changed

- The dependency on `br-runner-jobs-client` is 0.3.0 (per-crate pin), also in the dev-dependencies. `tests/dependencies.rs` follows it.

## 0.4.0

The library builds on `br-agentic-contract` 0.4.0 and `br-runner-jobs-client` 0.2.0. No change of the public surface of this crate.

### Changed

- The dependencies are `br-agentic-contract` 0.4.0, `br-runner-jobs-client` 0.2.0 (per-crate pins), `br-llm-clients-core` 0.6.0 and `br-llm-messages` 2.2.0. The tool, its call and their tests are unchanged.

## 0.3.2

Released 2026-11-25.

### Fixed

- A failed child now gives its cause: when its failure report holds a diagnostic, the error flag of a SYNC call ends with a line `Cause: <reason code>: <diagnostic text>` (one line, at most 500 characters). The message of jobs holds only the reason code, so the agent did not see why the child failed.

## 0.3.1

Released 2026-11-24.

Re-pin on `br-runner-jobs-client` 0.1.1 (was 0.1.0). No change of the public surface or of the behavior.

## 0.3.0

Uses `br-runner-jobs-client` 0.1.0 and `br-agentic-contract` 0.3.0. The crate no longer depends on `br-runner-jobs`. The behavior of a call is the one of 0.2.0.

### Breaking

- `RunnerTool::new` takes the `CallerHandle` of `br-runner-jobs-client`, the runner type is the `RunnerType` of `br-runner-jobs-client`, the result processor takes its `Content`, and `RunnerToolError`, `CreateRemoved` and `UnknownEnd` hold its types; the crate no longer resolves `br-runner-jobs`.
- The `Tool` is the `Tool` of `br-agentic-contract` 0.3.0.

### Added

- A test that proves the crate has no dependency on `br-runner-jobs`.

## 0.2.0

### Changed

- The runner type is a `br_runner_jobs::RunnerType` that the caller gives to `RunnerTool::new`. The library checks nothing about it, and `build()` fails only with `RunnerToolError::Spec`.
- The acknowledgement of a background call says that the notice "refused" tells the agent that jobs refused the create, and that the answer comes later by mail. It still names the runner type and the child Job id, and says that the create is not confirmed until the notice "accepted" reaches the agent.

### Breaking

- `RunnerTool::new` takes a `RunnerType` in place of a text, and the variant `RunnerToolError::RunnerType` is removed.

## 0.1.1

Uses `br-runner-jobs` 0.2.0.

### Changed

- The build makes the runner type value of `br-runner-jobs` (`RunnerType`) and gives its error unchanged as `RunnerToolError::RunnerType`.
- A sync call whose child Job is cancelled by someone else ends with an error flag that names the runner type and the outcome `cancelled`: `br-runner-jobs` 0.2.0 gives that end. When the same cancel removes the caller, jobs gives no end.

### Breaking

- `RunnerTool::new` takes the `CallerHandle` of `br-runner-jobs` 0.2.0, the result processor takes its `Content`, and `RunnerToolError::RunnerType` holds its `Error`; the crate no longer resolves `br-runner-jobs` 0.1.0 or `contract-jobs` 0.7.0.

## 0.1.0

First release. A runner type as a tool for the agentic contract.

### Added

- `RunnerTool`: built with the runner type, the tool name, the tool description, the argument schema (`Parameters`), the `ToolMode` and the `CallerHandle` of `br-runner-jobs`; optional `config`, `max_attempts`, `payload_kind`, `keep_result`, `payload_builder` and `result_processor`. `build()` gives the `Tool` or a `RunnerToolError` (`Spec` or `RunnerType`).
- `ToolMode` (`Sync`, `Background { caller_address }`), `PayloadKind` (`Inline`, `Kept`), `Payload` (`Content`, `Reference`), `AuthorFailure` (`refused`, `fault`), `CreateRemoved` and `UnknownEnd`.
- Three examples, run by the tests: `sync_tool`, `background_tool`, `builder_and_processor`.

### Behavior

- A sync call mints a UUIDv7 child Job id and a new command id for each command, opens the end wait, hands over the upload (kept payload) and the create, and waits together for the end of the create and the end of the sync call. A completed end gives the Result (inline, or read with the reference and the keep flag), hands over the finish whatever the read gave, then runs the result processor.
- A background call hands over the upload (kept payload) and the create and returns an acknowledgement that names the runner type and the child Job id; it waits for nothing after the payload builder.
- A refused create, a failed or cancelled child Job, a refused Result read, a refusal of an author function and a cancel give an error flag; every unknown or infrastructure outcome gives a fault with the error as cause, except `UnknownEnd` and `CreateRemoved`, the two causes this crate makes.
- A cancel view that triggers after the create was handed over, and a fault after the create and before the end of the sync call, hand over one cancel, except for a create that ended `Refused` or was removed. The finish and the cancel are never awaited.
- A Result with attachments gives one extra text block for each attachment; a Result with a blank message (empty or only white space) and no attachment gives one text block that says the runner returned nothing.

### Limits

- The runner type is checked at build time with the segment rule of the jobs wire.
- The crate adds no timeout, no limit and no retry.
- A sync call whose child Job is cancelled by someone else gets no end from the jobs service. The call then ends at the cancel view, or as a fault when the book of the run is dropped.
- A completed end that holds neither an inline Result nor a reference is given by the live `br-runner-jobs` as `Unreadable`, not as an end of the sync call. The call then gives a fault and one cancel.
