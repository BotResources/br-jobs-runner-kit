# Changelog

## 0.3.1

Patch of the line 0.3. It follows `br-llm-clients-core` 0.8. No code change.

### Changed

- Depends on `br-agentic-harness-contract` 0.4.1, pinned by its git tag. An importer that names a type of this library moves its own pin to the same tag with this version: two versions of one library give two copies of its types.

## 0.3.0

The adapter of the sandbox port follows `br-agentic-harness-contract` 0.4, which follows `br-agentic-contract` 0.5 and `br-llm-clients-core` 0.7. No code change.

### Changed

- Breaking: the dependency on `br-agentic-harness-contract` is 0.4.0 (was 0.3.0). The port, its values and the error of the port are those of that version, so a runner that gives the adapter to a harness on `br-agentic-harness-contract` 0.3 no longer compiles: two versions give two copies of these types. `tests/contract_pin.rs` checks the pin and that the dependency graph holds one copy of `br-agentic-harness-contract` 0.4.0, `br-agentic-contract` 0.5.0 and `br-llm-clients-core` 0.7.0.

## 0.2.0

The adapter of the sandbox port meets the port as `br-agentic-harness-contract` 0.3.0 states it. No change of the public surface of this crate.

### Changed

- The dependency on `br-agentic-harness-contract` is 0.3.0 (per-crate pin). The sandbox port is the same as in 0.2.0, so the adapter and its tests run unchanged. New test `tests/contract_pin.rs` checks the pin and the one copy in the lock.

## 0.1.3

### Fixed

- The save now reads the exec output of its `bsdtar` at full speed, which avoids the condition that triggers the cut (a slow reader, see Known issues). Before, one read of at most 64 KiB was followed by the hashes, the tar count, the compression and an awaited upload write before the next read. Now a task of its own reads the output and sends each chunk to a queue in memory, and the save future receives the chunks, hashes, counts, compresses and uploads them; the status of the exec and the standard error are read in the save future at the same time, as before. The task is stopped when the save ends, fails, times out (`save_timeout_seconds`) or is dropped. An error of the output stream and a panic of the task are an error of the exec side (the record `failed` with the error `exec`). A failure of the save future (the store, the compression, the tar count) ends the save as before and stops the task. On a runtime with one thread the task and the save future share that thread, so a read can still wait for the work on one chunk. The save keeps the sentences of the intent: zstd in the runner, one part, the two SHA-256 and the counts, the record states, `save_timeout_seconds`. The tar count check fails a stream that ends before the end-of-archive blocks of the tar: inside an entry, between two entries, or inside the end blocks. It says nothing about the bytes of a complete tar. A save with such a stream is a port fault and no manifest is written. The adapter does not retry a cut stream.
- The tar count check was weaker than its text: it accepted a stream that ended between two entries or with no end-of-archive blocks, so a cut on an entry boundary gave a save with the tail missing and no error. `TarCounter::finish` gives `TarError::Truncated` unless the end-of-archive blocks were read, and so does `PartEncoder::finish` (public), which calls it: a stream with no end blocks, an empty stream included, is now an error of `PartEncoder::finish` (`FormatError::Compression` that carries the text of the tar error). The text of `TarError::Truncated` changed from "the tar stream ends inside an entry" to "the tar stream ends before its end-of-archive blocks". The save now also fails a stream that ends between two entries.

### Known issues

- The virtual-host style of the store (`store_path_style` false, the default) builds the object URL with a double slash before the key. A test store refused the request with a 405; the effect on a store that keeps the empty segment was not tested. Use the path style (`store_path_style` true).
- A background `run` returns the id of the shell that runs the command text, not always the id of the command itself: a `kill` with that id may leave the command running, and the processes that the killed process started are not killed by `kill`.
- A save of a large tree can fail, also on a machine with no added load: with the tree of 77.7 MB, 2 of 5 runs failed on 0.1.2 (1-minute load average 5 to 7.7; other work ran on the machine before those runs, 5-minute load average up to 12.7); in a run of growing sizes on 0.1.2 (1-minute load average 5.1 to 13.7 at the saves, with outside work on the machine), a save of 100 MB failed in 3 of 3 runs while saves of 10, 30 and 50 MB passed in 3 of 3 runs each (3 runs for each size, on one machine: a measure, not a safe size). The failure is a port fault and no manifest is written, so no save exists (an uploaded part may remain in the store until the sweep).
- The output of the save that is read and not yet compressed and uploaded is held in memory, and nothing is written to disk by the adapter. Worst case: one save can hold the raw size of the save scope (the whole tar of the work folder) in the memory of the runner, for each save that runs at the same time, because the reader fills the memory with no bound when the upload is slower than the read. The encoder uses memory too. This version sets no limit on the size of a save and keeps no spool on disk.
- The end of the exec output can be lost. In the library runs the loss came before the status of the exec. A second client, other than the Rust library, `kubectl` 1.34 on a test cluster of one node, also lost the end (most often with exit code 0 and nothing on stderr); the order of the status and the last byte was not measured there. So the loss is not specific to the adapter or to the Rust library; which part of the server loses the bytes is not shown, and other clusters were not tried. The pace of the reader triggers it, and the pace that triggers it is not a fixed number. With `kubectl`, a fast reader got all the bytes in 10 of 10 runs; a slow reader (1 KiB reads, a pause of 50 ms for each 256 KiB) got fewer bytes in 18 of 20 runs (12 of the 18 short runs ended with exit code 0 and nothing on stderr, 6 with exit code 1); a reader with a pause of 5 ms for each 256 KiB and no other work lost nothing in 10 runs. With the Rust library that the adapter uses (80 runs), a paced reader that also hashed, compressed and counted the bytes (a pause of 5 ms for each 256 KiB, plus that work) lost bytes in 36 of 40 runs and a fast reader in 0 of 40; in all 36 short runs no byte came after the status of the exec. The two readers differ in more than the pause (the client, the work, the size of the reads), so which part matters is not shown, and no fixed pace is given. The adapter cannot give the lost bytes back: the save reads the output in a task of its own, so the read does not wait for the compression, the hashes or the upload, which avoids the condition; whether the cut still occurs is shown only by the cluster tests. A cut that still occurs is refused by the tar count check when the stream ends before the end-of-archive blocks. The cut of a large save stays a known issue until the cluster tests of the save pass on this version; this version does not claim that the cut is fixed.
- `read` and `run` read the exec output with a fast reader and have no check of the count of bytes. A slow reader of `read` or `run` could lose output with no error: a known open point, not changed in 0.1.3.

## 0.1.2

### Fixed

- A pod that is gone, not `Running` or being deleted while an exec runs is now a port fault (`Error::Cluster(ClusterError::Gone)`), not an exit code, except in one window: the pod is read once at one instant, and a pod that the kubelet is evicting can still show `Running` with no deletion mark, so an exit code can still come back then. The API ends the exec stream of a killed process with a status of 137, and a foreground `run` gave `Ok(Finished)` with exit code 137 and empty streams. When the status of an exec of `run`, `read`, `write`, `list` or `kill` is 128 or more, the adapter reads the pod once; a pod that is not found, that has a deletion timestamp, or whose phase is not exactly `Running` (no phase, `Pending`, `Unknown`, `Failed`, `Succeeded`), is the fault `Gone`. A pod that is `Running` and not being deleted keeps the status as it was: a command that really ends with 137 (`kill -9`, the out-of-memory killer) is still `Ok` with exit code 137 for a foreground `run`, a `read` of a file that cannot be read is still a refusal, and a background `run`, a `write`, a `list` or a `kill` keeps its exec failure.
- When the read of the pod fails, the operation is a port fault (`ClusterError::Call`), not an exit code. A status below 128 reads no pod.
- `save` needed no change: any status other than 0 of the `bsdtar` of a save is already a port fault.

### Known issues

- The virtual-host style of the store (`store_path_style` false, the default) builds the object URL with a double slash before the key. A test store refused the request with a 405; the effect on a store that keeps the empty segment was not tested. Use the path style (`store_path_style` true).
- A background `run` returns the id of the shell that runs the command text, not always the id of the command itself: a `kill` with that id may leave the command running, and the processes that the killed process started are not killed by `kill`.
- A save of a large tree can fail on a node under heavy load, and also on a machine with no added load (2 of 5 runs with a tree of 77.7 MB on this version, 1-minute load average 5 to 7.7; other work ran on the machine before those runs, 5-minute load average up to 12.7); the failure is a port fault and no manifest is written, so no save exists (an uploaded part may remain in the store until the sweep).

## 0.1.1

### Fixed

- A restore no longer fails on the scope root directories (`/work`, `/home/agent`) of a pod whose agent user does not own them. The save keeps the entry of each scope root directory, and `bsdtar` run as the agent user could not set the modification time of a directory that the pod gives to another owner, so the exit code was 1 and every restore ended as `Fresh(RestoreFailed)`. The restore now carries one `--exclude` for the entry of each save scope root (`^work$`, `^home/agent$`), so that entry is not applied; the content under each root is restored as before, and a save made by 0.1.0 is restored the same way.
- An exit code of `bsdtar` other than 0 is still a failed restore. The adapter reads no standard error to accept a warning.
- The tests with the real `bsdtar` print a skip line and pass when `bsdtar` is absent or the user owns the root, so the proof on a pod is the cluster battery.

### Added

- `argv::tar_restore_scoped`: the restore argument list with the scope root entries skipped. `argv::tar_restore` is unchanged and skips nothing. The restore flow uses `tar_restore_scoped` with `save_scope_paths`.

### Changed

- The owner, the mode and the modification time of a scope root directory are those of the pod, not those of the save (see "Not guaranteed" of the README).

## 0.1.0

First release.

### Added

- The configuration of the adapter (`SandboxConfigInput`, `SandboxConfig`, `StoreSettings`, `StoreCredentials`, `NetworkMode`, `NetworkRule`, `AbsolutePath`, `LabelPrefix`, `PoolId`, `DEFAULT_LABEL_PREFIX`, `ConfigError`) with every key, default and rule of the minor.
- The public keys of the pod contract: `PodKeys`; the labels `LABEL_AGENT`, `LABEL_MANAGED`, `LABEL_POOL`, `LABEL_POOL_ID`, `LABEL_ROLE`, `LABEL_THREAD`; the annotations `ANNOTATION_CLAIMED_AT`, `ANNOTATION_CLEAN`, `ANNOTATION_IDLE_SINCE`, `ANNOTATION_SAVED_AT`, `ANNOTATION_SEED_HASH`, `ANNOTATION_STATE_BYTES`, `ANNOTATION_STATE_TURN`; the values `CLEAN_FALSE`, `CLEAN_TRUE`, `POOL_CLAIMED`, `POOL_WARM`, `ROLE_SANDBOX`, `MANAGED_TRUE`; the pool condition `CONDITION_WARM_PODS_FAILING` with the reasons `REASON_IMAGE_PULL_FAILING` and `REASON_START_CRASHING`. And the keys of the object store (`manifest_key`, `part_key`, `record_key`, `records_prefix`, `saves_prefix`, `tombstone_key`, `tombstones_prefix`).
- The formats of the manifest, the record and the tombstone (`Manifest`, `ManifestPart`, `PartReport`, `Record`, `RecordState`, `Tombstone`, `TOMBSTONE_REASON`, `Sha256Hex`), and the writer and the reader of a saved part (`PartEncoder`, `PartDecoder`, `TarCounter`).
- The archive of a seed set and the text of its hash (`seed_archive`, `seed_hash_text`, `seed_mode`, `check_seed_path`).
- The image errors (`ImageError`) as typed causes of a fault of the port, and the error type of the crate (`Error`), with the errors of its parts (`ExecError`, `FormatError`, `RecordError`, `SeedError`, `TarError`, `WebAccessMismatch`, `InvalidClientId`, `InvalidAttemptId`, `InvalidTimestamp`, `InvalidDigest`).
- The pure decisions of open, save and release (`check_web_access`, `judge_live_pod`, `live_expired`, `plan_start`, `recheck_after_restore`, `restore_failed`, `release_plan`, `cold_pod_manifest`, `cold_pod_marks`) and the patches of a claim, a save, a release and a seed (`warm_claim_patch`, `live_claim_patch`, `saved_patch`, `idle_patch`, `seed_hash_patch`), with the value types that they take and give: `LivePolicy`, `LiveVerdict`, `PodMarks`, `ColdPodMarks`, `StartPlan`, `StoreView`, `RestoreRecheck`, `ReleasePlan`.
- The object store boundary (`Store`, `PartUpload`, `PartStream`, `StoreFuture`, `PutOutcome`, `StoreError`) and its S3-compatible client (`S3Store`).
- The cluster boundary (`Cluster`, `ClusterFuture`, `ClusterError`, `PodView`, `ReplicaSetView`, `ConditionView`, `PodEvent`, `LabelSelector`, `ExecRequest`, `ExecIo`, `ExecOut`, `ExecStdin`).
- The context of the flows (`Env`), the clock (`Clock`, `SystemClock`), `Timestamp`, and the identifiers `ClientId`, `AttemptId` and `SaveKey`. `Env`, `Cluster`, `Store`, `PartUpload` and `Clock` are public so that the tests of the crate run the same flows on fakes; they are not an extension point.
- The exec layer of `Env` (`run`, `read`, `write`, `list`, `kill`), the bsdtar argument lists (`argv`), `parse_find_output`.
- The save flow, the restore flow, the seed write and the read of the store view of a key (`Env::save`, `restore`, `write_seed`, `load_manifest`, `read_store_view`, `SaveOutcome`, `RestoreVerdict`).
- The adapter `Sandbox`, built by `Sandbox::connect` (kube client, S3 client and the watch of the warm pods) or by `Sandbox::new` from an `Env`: the implementation of the sandbox port, with the open flow (instance first, mode check, live reuse by the time of the save, warm claim with the version check, the failing-pool check before the cold path, the cold pod from the pool template, the open timeout, restore and seed at the same time), release (idle-since at the release, a pod already gone is a success), `erase` of a thread, and the cleanup of a dropped `open`.
- `Sandbox::connect` and `S3Store::new` install the `ring` default crypto provider of rustls when the process has none. A provider that the caller set is kept.
- An `http` store endpoint is accepted; the S3 credentials then travel on that transport with no TLS.
- Live reuse of a kept pod needs the pod to be Ready. `kill` with a `ProcessId` that is not a positive decimal number is a port refusal. The `bsdtar` calls carry `--no-xattrs --no-acls --no-fflags`, so extended attributes, ACLs and file flags are not saved, restored or seeded.
- A `tracing` warning with the reason and the message (`ImageFailing`) or the wait (`ImageUnavailable`); the port error holds the typed cause only.
