# Changelog

## 0.4.1

Patch of the line 0.4. It follows `br-llm-clients-core` 0.8. No code change.

### Changed

- Depends on `br-llm-clients-core` 0.8.0 and `br-llm-clients-common-call` 0.5.1, each pinned by its git tag. An importer that names a type of these libraries moves its own pins to the same tags with this version: two versions of one library give two copies of its types.

## 0.4.0

The envelope follows `br-llm-clients-core` 0.7 and `br-llm-clients-common-call` 0.5. No change of the source: the envelope gives the outcome of the wrapped client unchanged, and the record has the same fields.

### Changed

- Breaking: the dependencies are `br-llm-clients-core` 0.7.0 (was 0.6.0, the tag that `br-agentic-nodes` 0.6 uses) and `br-llm-clients-common-call` 0.5.0 (was 0.4.0). A host that wraps a client of `br-llm-clients-common-call` 0.4, or gives the envelope to a node on `br-llm-clients-core` 0.6, no longer compiles: two versions give two copies of these types. A `ClientError` of core 0.7 that carries the provider's `detail` passes through the envelope unchanged.

### Added

- Test `tests/dependency_pin.rs`: the manifest pins core 0.7.0 on the tag of the nodes and common-call 0.5.0, and the dependency graph holds one copy of each.
- Test `a_refusal_keeps_the_text_of_the_provider_through_the_envelope` in `tests/envelope.rs`: a call refused with 429 gives, through the envelope, the outcome of the wrapped client alone, a `RateLimited` whose `detail` is the provider's message. The replay dialect of the tests reads that message (`Dialect::error_message`).
- The README names `br-llm-clients-common-call` 0.5 as the call loop of the tests (it named 0.3).

## 0.3.0

The entries of the context of a Job as labels of the records.

### Added

- `ModelCallContext::with_context_labels(entries)`: adds each entry as a label unless a label with its key is set already. It never replaces a label, so a label that the host sets itself (`runner`, `role`) keeps its value whatever the context holds and whatever the order of the calls. `with_label` is unchanged and still replaces. Tests in `tests/context_labels.rs`.

## 0.2.0

The envelope gives the capabilities of the wrapped client.

### Added

- `MeteredClient` forwards `Client::capabilities` to the wrapped client. A test checks that it gives the capabilities of the wrapped client, not a default.

### Changed

- The dependencies are `br-llm-clients-core` 0.6.0 and `br-llm-clients-common-call` 0.4.0.

## 0.1.0

The envelope around any model client of a runner: one model call record per call, published on the bus as the integration command of a consuming service. Registry: library `br-runner-model-calls`, minor 0.1.

### Added

- `ModelCallContext` (`new`, `with_user`, `with_label`): the job id, run id, attempt and initial job id of the trigger, the user the work runs for, and labels.
- `RecordCommand`: the seam through which the host gives the coordinates and the `IntegrationCommand` of the consuming contract for a `ModelCallRecord`. The library depends on no contract of a consuming service.
- `PublishSettings` (default 3 attempts, a wait of 2 s, a first pause of 200 ms that doubles) and `SettingsError` (zero attempts, zero wait).
- `ModelCallRecorder` (`new`, `wrap`, `published`, `failed_publishes`, `flush`): publishes through the `Fabric` of `br-util-nats-fabric` with the call id as the message id, each attempt bounded by the wait; a failure is a warning and a counter, never a panic and never a failure of the model call.
- `MeteredClient`: a `Client` of `br-llm-clients-core` 0.5 (deliberately not an `ObservedClient`) with `endpoint()`. A UUIDv7 call id per call, deltas and outcome passed through unchanged, the record handed to a task of its own; a call dropped by a timeout or a cancellation is recorded as abandoned when a usage is known, and not at all otherwise.
- `ModelCallRecord`: ids, labels, endpoint, requested and answered model, raw usage and common `Usage`, the context facts `service_tier`, `inference_geo`, `speed` and the provider cost read from the top level of the raw usage, `started_at` in UTC, duration, time to first token, success and abandoned flags.
- Re-exports of `ObservedClient`, `RawUsageCell` and `CallEndpoint` of `br-llm-clients-common-call` 0.3.
