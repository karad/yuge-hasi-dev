# Pairing and SSH keys

There are two separate key pairs. The Mac keeps private key A and sends only
public key A to the SteamOS device for client authentication. The device keeps
private host key B; the Mac checks and records public host key B to verify the
device it is connecting to. Neither private key is sent to the other side.

```mermaid
sequenceDiagram
    autonumber
    actor Developer
    participant Mac
    participant Device as SteamOS device
    Developer->>Device: Open Pair new host
    Mac->>Mac: Create or reuse client key pair A
    Mac->>Device: Send public key A (pair)
    Device-->>Developer: Show pairing request
    Developer->>Device: Verify requester and approve
    Note over Device: Keep private host key B on device
    Mac->>Device: Request public host key B
    Device-->>Mac: Return public host key B
    Developer->>Mac: Compare with fingerprint shown on device
    Mac->>Mac: Record public host key B
    Mac->>Device: Start SSH connection
    Device-->>Mac: Prove device identity with key B
    Mac-->>Device: Prove Mac identity with key A
    Note over Mac,Device: Neither private key is transmitted
```

The first `pair` request asks the device to register the Mac's public key but
does not verify SSH access. After approving it on the device, check its host-key
fingerprint locally before accepting the key on the Mac. On the tested Steam
Machine, the host public key appeared only after the initial pairing; the
precise time at which SteamOS generated it was not established.

The Mac's client key pair and trusted device host keys are shared by all game
projects in `~/.yuge-hasi/devkit-client-rust/`. Registered device names and
connection details are shared in `~/.yuge-hasi/devices.toml`. Each game's
`yuge-hasi-devkit.toml` contains only its own build and launch settings.

Return to the [installation walkthrough](../README.md#install-your-game).
