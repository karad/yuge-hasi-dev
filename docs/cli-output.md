# CLI output for integrations

## Availability

`device list` exists in v0.1.0 and returns ordinary JSON by default. The explicit
`--output json` selector and the JSON Lines mode described below are new in
0.2.0. Run `yuge-hasi --version` to confirm that your installed CLI is 0.2.0 or
later. See [building from source](contributing.md#build-from-source) if you need
to test development-branch features.

```sh
yuge-hasi devkit device list
yuge-hasi devkit device list --output json
yuge-hasi devkit device list --output jsonl
```

All three forms require a configured project, or an explicit `--project` path.
The result contains a `devices` array with `name`, `host`, and `login`; an empty
registry returns an empty array. Fingerprints are not included in the list result.

## JSON Lines lifecycle

For GUI or AI clients, `yuge-hasi devkit device list --output jsonl` emits
LF-terminated JSON lifecycle records with `protocol_version: 1`. The records are
`started` (`operation: "device_list"`) followed by `finished`. Success carries
`status: "succeeded"` and `result: {"devices": [...]}` with exit 0; failure carries
`status: "failed"` and an `error` containing stable `code`, `stage` and readable
`message`, with exit 1. Diagnostics go to stderr. Consumers must check both the
terminal event and process exit. Default output and explicit `--output json`
retain the existing JSON response. JSONL currently supports only device list;
other commands are rejected before executing. Clap parsing errors and help remain
ordinary CLI output, and this read-only operation has no cancellation protocol.

JSON Lines is currently limited to this read-only list operation. Other operations
do not yet provide progress or cooperative cancellation through this interface.

For the end-user workflow, see the [installation walkthrough](../README.md#install-your-game).
