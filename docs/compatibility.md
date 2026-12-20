# Compatibility and verification

- Host: macOS 26 Tahoe or later on Apple Silicon.
- Device: a SteamOS device with Developer Mode and the Development Kit pairing
  flow available.
- Game build: an unpacked Linux x86_64 ELF64 build for Steam Deck or Steam
  Machine, or an Android ARM64 APK for Steam Frame (validated with PocketPop).

Steam Deck is validated with a Linux x86_64 PocketPop build, including transfer,
Steam registration, game display, input, exit, and launch after a Deck reboot.
Steam Frame pairing and status are validated; PocketPop APK transfer, Steam
registration, and game display were confirmed on device, including a Mac-side
capture. Input, exit, and launch after a headset reboot were also confirmed.
On Steam Machine, pairing, SSH authentication, Linux x86_64 build transfer,
Steam registration, and launch of PocketPop were confirmed, as were input,
exit, and launch after a Machine reboot.

Intel Macs and macOS releases earlier than 26 are outside the supported scope.
The CLI does not require the Steam client to be installed on the Mac.

## Version 0.2.0 verification scope

Fingerprint persistence and address-change reuse are covered by automated tests.
The new 0.2.0 registration behavior has not yet completed real-device acceptance
testing. The device checks above describe the previously verified deployment
workflows; they do not establish hardware acceptance for the new behavior.

## Deployment limitations

- Linux x86_64 and Android ARM64 APK workflows are implemented. Steam Frame
  support for the initial release is limited to Android ARM64 APKs. Linux ARM64
  and Windows/Proton builds are outside the initial scope and are not supported.
- Steam Frame APK transfer, Steam registration, and game display have been
  validated with PocketPop, along with input, exit, and launch after a headset
  reboot. Other Android titles have not been validated.
- The tool does not detect whether a game is running; `--game-stopped` records
  your confirmation.
- It does not remove files omitted from a later build, provide rollback, or
  coordinate concurrent updates from multiple Macs.

Return to the [installation walkthrough](../README.md#install-your-game).
