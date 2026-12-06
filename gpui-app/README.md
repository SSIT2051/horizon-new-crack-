# Horizon GPUI Android

Native Android shell for Horizon, written in Rust and rendered with Zed's GPUI.

Upstream GPUI is desktop-only. This crate uses the community
[`gpui-mobile`](https://github.com/itsbalamurali/gpui-mobile) platform backend,
which implements GPUI's `Platform` trait for Android with wgpu over
Vulkan/OpenGL ES.

## What is here

- `src/lib.rs` — the app, entry point and GPUI views
- `android/` — the NativeActivity host and Gradle packaging
- `Cargo.toml` — GPUI, gpui-mobile and Android dependencies

The UI keeps Horizon's `#0A0919` page, `#6B4BFF` accent, frosted plates and
rounded cards. It is the touch shell: the desktop launcher still owns Java game
launch, worlds and mod installation.

## Build

```bash
rustup target add aarch64-linux-android
cargo install cargo-ndk
cargo ndk -t arm64-v8a -P 26 \
  -o gpui-app/android/app/src/main/jniLibs \
  build --manifest-path gpui-app/Cargo.toml --release
cd gpui-app/android
gradle assembleDebug
```

The debug APK lands in
`gpui-app/android/app/build/outputs/apk/debug/app-debug.apk`.

The GitHub workflow `Horizon GPUI Android` runs the same steps and uploads the
APK as `horizon-gpui-apk`.
