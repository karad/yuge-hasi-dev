# Device settings

## Settings locations

New projects use `schema_version = 2`. Build and launch settings stay in each
project's `yuge-hasi-devkit.toml`. Device registrations are shared across projects
in `~/.yuge-hasi/devices.toml`; client credentials and trusted host keys are in
`~/.yuge-hasi/devkit-client-rust/`.

Keep the shared directory owner-only (`0700`) and its configuration files
owner-only (`0600`). A shared device change affects every project using that
registration. Schema v1 projects retain their project-local devices until migrated.

## Remember a device's SSH fingerprint (0.2.0)

This feature requires 0.2.0 or later. Check `yuge-hasi --version` before adding
a fingerprint to settings used by another installation.

After the first manual fingerprint check and successful SSH authentication,
`device add` saves the verified value with the device in
`~/.yuge-hasi/devices.toml`. You can also set it yourself using a full fingerprint
previously verified on the device or through another trusted channel:

```toml
[devices.deck]
host = "192.168.1.42"
login = "deck"
fingerprint = "SHA256:REPLACE_WITH_THE_FULL_DEVICE_VERIFIED_FINGERPRINT"
```

Replace the example fingerprint with the complete `SHA256:` value: 43 Base64
characters after the prefix, without padding or whitespace inside the quoted value.
Omit the field for the original manual verification flow; an empty string is
invalid. Keep the settings directory private (`0700`) and the file private
(`0600`).

When only the IP address changes, register the same name and login at the new
address:

```sh
yuge-hasi devkit device add deck --host <new-device-ip> --login deck
```

The scanned host key must match the saved fingerprint. A match skips fingerprint
entry and the device-side fingerprint lookup. SSH authentication still runs;
pairing approval is requested only if the device rejects the client's public
key. The saved address changes only after authentication succeeds. Alternatively,
edit `host` in `devices.toml` and run `device add` with that address to verify and
pin its key before deploying.

A mismatch stops registration, even if the address already has a trusted host
key. It never falls back to accepting a different fingerprint or replacing a
conflicting `known_hosts` entry. Verify an unexpected key change through a trusted
channel before changing trust settings. Existing registrations without a
fingerprint remain supported; an address change under the same name requires a
verified fingerprint. Changing the SSH login under an existing name remains a
conflict.

Fingerprint settings are checked by `device add`; deploy and other SSH operations
continue to require the pinned host key. Re-run `device add` after editing trust
settings. Registrations that already have a trusted address but no fingerprint
are not populated from a network scan automatically.

## Version compatibility

Version 0.2.0 reads existing settings without a fingerprint. Version 0.1.0 rejects
settings containing the new `fingerprint` field, so settings saved with a
fingerprint are not compatible with downgrading to 0.1.0. Keep the CLI versions
consistent when sharing or restoring configuration.

## List and remove devices

Run these commands from a configured game project, or pass
`--project /absolute/path/to/yuge-hasi-devkit.toml`:

```sh
yuge-hasi devkit device list
yuge-hasi devkit device remove deck
```

Both commands already exist in v0.1.0. The list returns `name`, `host`, and `login`;
it does not currently include the saved fingerprint. Removing a device only
clears local registration and does not revoke the Mac's authorization on SteamOS.
There is no generic `device update` command yet. After manually changing trust
settings, follow the fingerprint verification and `device add` steps above.

## Migrate an older project

If an existing project file uses `schema_version = 1`, migrate it before using
the shared settings:

```sh
yuge-hasi devkit --project /path/to/yuge-hasi-devkit.toml project migrate
```

Migration copies the existing client key pair and trusted host keys into the
shared directory, imports its device names, and updates the project file to
schema version 2. It leaves the old credentials in place as a backup. Run the
command for each old project file. A conflicting device name, host key, or
client identity stops migration without replacing the shared identity; resolve
the conflict explicitly before retrying. New projects use shared settings from
the start. `--config` remains an explicit override only for standalone
`init`, `pair`, `trust-host`, `status`, and `upload` commands.

Return to the [installation walkthrough](../README.md#install-your-game).
