# Yuge Hasi Devkit

Install your own game from a Mac onto Steam Deck, Steam Frame, or Steam Machine,
and register it with Steam so you can launch it on the device. Yuge Hasi uses
SteamOS's SSH and Development Kit facilities; no extra receiver app is needed
on the device.

## What you need

| Target | Game build |
| --- | --- |
| Steam Deck or Steam Machine | An unpacked Linux x86_64 ELF64 build |
| Steam Frame | An Android ARM64 APK |

You need an Apple Silicon Mac running macOS 26 Tahoe or later, a private LAN
connection to the device, and Developer Mode with the Development Kit pairing
screen available. The Mac needs `ssh`, `ssh-keygen`, `rsync`, `curl`, `unzip`,
and a POSIX shell. You do not need Steam installed on the Mac.

Intel Macs, earlier macOS releases, Linux ARM64 games, and Windows/Proton builds
are outside the supported scope. See [compatibility and device verification](docs/compatibility.md)
for tested workflows and limitations.

## Install Yuge Hasi

```sh
brew install karad/yuge-hasi
```

Homebrew builds the CLI from source and installs Rust as a build dependency.
Run `yuge-hasi --version` to check your installed version. Fingerprint reuse and
JSON Lines output require **0.2.0 or later**; use `brew update` and
`brew upgrade karad/yuge-hasi` when the updated Formula is available.

## Install your game

The following walkthrough uses a Linux build for Steam Deck or Steam Machine.
For Steam Frame, complete steps 1–3 first, then use the [APK commands below](#steam-frame).
Run project commands from your game's project directory.

1. On the SteamOS device, enable Developer Mode and open **Settings → Developer
   → Development Kit → Pair new host**. Replace `<device-ip>` below with the
   device's LAN IP address.

2. On the Mac, send a pairing request, then verify and approve it on the device:

   ```sh
   yuge-hasi devkit pair --host <device-ip>
   ```

   `pairing_request_completed: true` means the request completed; it does not
   confirm SSH access.

3. In Desktop Mode on the device, find its SSH login and host-key fingerprint:

   ```sh
   whoami
   ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub -E sha256
   ```

   Keep the full `SHA256:` value for the next steps. Use the login returned by
   `whoami` as `<device-login>`. Verify the fingerprint on the device itself;
   do not trust a value supplied only by a network scan.

4. On the Mac, create the game configuration. Point `--source` at the complete
   build directory and set `--executable` to the executable's path within it:

   ```sh
   yuge-hasi devkit project init \
     --title MyGame \
     --source /path/to/build \
     --executable MyGame.x86_64
   ```

5. Register the paired device under a name you choose, such as `deck`. Compare
   the displayed fingerprint with the value from step 3 and enter that value.
   If SSH authentication is rejected, follow the prompts to pair again:

   ```sh
   yuge-hasi devkit device add deck --host <device-ip> --login <device-login>
   ```

6. Check the device and build without uploading or registering the game:

   ```sh
   yuge-hasi devkit status --host <device-ip> --login <device-login>
   yuge-hasi devkit deploy --device deck --check
   ```

7. Stop the game on the device, then transfer the build and register it with Steam:

   ```sh
   yuge-hasi devkit deploy --device deck --game-stopped
   ```

   Open Steam on the device and launch the registered game to verify it works.
   For later updates, rebuild your game, stop it on the device, and run the
   same `deploy` command again.

The tool does not detect whether the game is running: `--game-stopped` records
your confirmation. Deployments do not delete files omitted from later builds,
provide rollback, or coordinate simultaneous updates from multiple Macs.

### Steam Frame

After pairing and checking the device's fingerprint as described above, use a
separate project file for the APK. The executable filename is inferred from the
APK; Android launch arguments are not supported by this workflow.

```sh
yuge-hasi devkit --project /path/to/frame-project.toml project init \
  --title MyGame \
  --source /path/to/MyGame.apk \
  --runtime android
yuge-hasi devkit --project /path/to/frame-project.toml device add frame \
  --host <device-ip> --login <device-login>
yuge-hasi devkit --project /path/to/frame-project.toml deploy --device frame --check
```

After the check succeeds and you have stopped the game on the device:

```sh
yuge-hasi devkit --project /path/to/frame-project.toml deploy --device frame --game-stopped
```

Launch it from Steam on the device and verify the result. Steam Frame support
has been tested with PocketPop; other Android titles have not been validated.

## Manage registered devices

From a configured game project, list registered devices or remove a local
registration:

```sh
yuge-hasi devkit device list
yuge-hasi devkit device remove deck
```

Both commands already exist in **0.1.0**. The list contains device names, hosts,
and SSH logins; it does not currently display fingerprints. Removing a device
only clears its local registration and does not revoke the Mac's authorization
on the SteamOS device.

Devices are shared between new game projects in `~/.yuge-hasi/devices.toml`.
Keep `~/.yuge-hasi/` private because it also contains SSH credentials. See
[device settings](docs/device-settings.md) for storage locations and migrating
older project files. Use `yuge-hasi devkit --help` for the command reference.

## New in 0.2.0

- **Remember verified device fingerprints.** After manual verification and
  successful SSH authentication, `device add` saves the fingerprint in TOML.
  When a device's IP changes, registering the same name and login at its new
  address reuses that fingerprint. A matching key skips fingerprint re-entry;
  SSH authentication still runs, and the saved address changes only after it
  succeeds. A different key stops registration. Existing settings without a
  fingerprint remain supported. See [fingerprint settings](docs/device-settings.md#remember-a-devices-ssh-fingerprint-020).
- **JSON Lines output for the existing device list.** Integrations can request
  structured start, success, and error events with `device list --output jsonl`.
  Ordinary JSON output remains the default. See [CLI output](docs/cli-output.md)
  for the output contract and its current scope.

There is no generic `device update` command yet. Fingerprint settings are checked
by `device add`; after manually changing them, run `device add` again before
deploying. Other SSH operations still require the pinned host key.

## More documentation

- [All documentation](docs/README.md)
- [Pairing and SSH keys](docs/pairing.md)
- [Optional Codex Plugin](docs/codex-plugin.md)
- [Building from source and contributing](docs/contributing.md)
- [Release and Homebrew publication guide](docs/releasing.md)
- [Changelog](CHANGELOG.md)
- [Security reporting](docs/security.md)
- [License](LICENSE), [third-party notices](NOTICE), and [trademark notice](NOTICE)
