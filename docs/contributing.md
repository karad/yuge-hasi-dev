# Contributing

Use Rust 1.91.0 and run `sh scripts/build-devkit.sh` before opening a pull
request. Keep changes focused, include tests for behavior changes, and do not
add device credentials, SSH keys, IP addresses, or private build artifacts.

Issues and pull requests are welcome. Describe the tested macOS and SteamOS
environment without including identifying device details.

## Build from source

Run commands from the repository root. Use the Rust toolchain pinned in
`rust-toolchain.toml` (currently 1.91.0), including `rustfmt` and `clippy`.
Prefer rustup proxies so Homebrew-installed Rust does not bypass the pin:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
rustup toolchain install 1.91.0 --component rustfmt --component clippy
cargo build --locked --release -p yuge-hasi-devkit
```

The executable is `target/release/yuge-hasi`. Run it directly to try unreleased
features without replacing the Homebrew-installed executable:

```sh
target/release/yuge-hasi devkit --help
```

## Verify a change

The build script checks formatting, runs the Devkit tests and Clippy, and builds
the release executable:

```sh
sh scripts/build-devkit.sh
```

CI additionally runs tests and Clippy across the full workspace:

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

Real-device tests require an explicitly selected test device and a separate
verification run; a successful local test suite does not establish hardware
compatibility. Keep credentials and private builds out of test fixtures.

For machine-readable command output, see [CLI output](cli-output.md). Publication
and Homebrew updates are covered by the [release guide](releasing.md). See also
[the code of conduct](code_of_conduct.md) and [security reporting](security.md).
