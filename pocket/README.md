# Horizon Pocket

A small native Android control panel for a running Horizon server, written in Rust with `eframe`/`egui`.

It is **not** the desktop launcher: Android cannot run the Java game that `horizon-launcher` prepares. Horizon Pocket uses the server's control API (`/api/v1`, see `docs/api/server-reference.md`) to show status and players, start/stop/restart, and send console commands from a phone.

## Build

Requirements: Android SDK 35, NDK 27, Rust, and [`cargo-apk`](https://crates.io/crates/cargo-apk).

```bash
rustup target add aarch64-linux-android
cargo install cargo-apk --locked
ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.0.12077973" cargo apk build --manifest-path pocket/Cargo.toml --release
```

The APK is under `target/release/apk/`. The release profile is size-optimized (`opt-level = "z"`, LTO, strip), and only `arm64-v8a` is built by default. Add `x86_64-linux-android` to `build_targets` for an emulator.

The `Pocket APK` GitHub Actions workflow builds the APK on demand and on changes under `pocket/`; download it from the run's artifacts.

## Connect

1. On the server, set `[api]` to listen on a LAN address (it defaults to `127.0.0.1`) and keep the token secret.
2. Copy the address and token from `.horizon/api.json`.
3. In the app, enter `http://<server-lan-ip>:<port>` and the token.

The token is a bearer credential. Do not expose the control API to the public internet without TLS and a firewall; the app is a LAN companion, not a hardened remote-admin tool.

## Scope

- Touch-sized buttons and scrolling layout.
- Status, sample, players, and console commands.
- No Java game download or launch, no account sign-in, no telemetry.
