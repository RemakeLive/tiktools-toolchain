# TikTools Toolchain

Standalone plugin devkit, Vue SFC and widget compilers, a CSS generator powered by [WindRust](https://github.com/RemakeLive/windrust), and the small transport contract. Extracted from RemakeLive/TikTools-app at 18b7bb41a. The application imports only the contract. Tool binaries use the same pinned package and registry implementation as the plugin runtime.

Use Rust 1.100.1 and run `cargo test --workspace --locked`. Run `cargo build --release --locked --workspace --bins` to build the five host executables. The devkit supports `tiktools-plugin new`, `validate`, `build`, `pack`, `sign` and `verify`. Run `tiktools-plugin --help` for details.

After CI passes, a reviewed tools-vX.Y.Z tag publishes Linux x64 and Windows x64 binaries and SHA256SUMS. Consumers pin hashes before execution. The app's scripts/standalone-tools.md documents the integration. For a breaking compiler protocol change update the contract, artifact protocol, host integration and pinned tools together.

Both Vue compilers use the same commit of [upstream Vize](https://github.com/ubugeeei-prod/vize). Keep the pins together. For a temporary local experiment, use Cargo source overrides outside the tracked manifests. The application consumes the published binaries.

See [Locked Cargo source downloads](docs/source-fetch.md) for the upstream fetch baseline and cache verification.
