# Changelog

All notable changes to this project are documented in this file.

This project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-20

### Added

- Optional verified SSH fingerprints in device TOML settings. Initial manual
  verification is saved after successful authentication; a matching fingerprint
  can be reused when registering the same device name and login at a new IP.
  Mismatched fingerprints stop registration, and existing settings without a
  fingerprint remain compatible.
- `devkit device list --output jsonl` for structured lifecycle and terminal
  events. The existing list command and its default JSON response remain
  compatible; the list still returns name, host, and login without fingerprints.

### Changed

- Focus the README on installing games from macOS onto Steam Deck, Steam Frame,
  and Steam Machine. Move build, contribution, release, integration, and detailed
  usage documentation under `docs/`.

### Compatibility

- Settings without a fingerprint remain supported by 0.2.0. Once a fingerprint
  has been saved, v0.1.0 rejects that new field; settings written by 0.2.0 are
  not downgrade-compatible with v0.1.0.

## [0.1.0] - 2026-09-25

### Added

- `yuge-hasi devkit`, a macOS command-line workflow for pairing with a SteamOS
  developer device, validating a Linux x86_64 game build, transferring it, and
  registering it with Steam.
- Project configuration, named device profiles, host-key verification, and
  pre-deployment checks.
- Codex Skill and Plugin guidance for safe local CLI use.

### Security

- SSH host keys require on-device fingerprint verification.
- Deployment requires an explicit confirmation that the target game is stopped.
- The CLI keeps its authentication material separate from the user's SSH
  configuration.

[Unreleased]: https://github.com/karad/yuge-hasi-dev/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/karad/yuge-hasi-dev/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/karad/yuge-hasi-dev/releases/tag/v0.1.0
