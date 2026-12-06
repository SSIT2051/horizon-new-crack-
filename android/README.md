# Horizon Android

A native Android shell for Horizon, written in Kotlin with Jetpack Compose. It keeps the desktop launcher's glass look: `#0A0919` page, `#6B4BFF` accent, frosted plates, Geist text and Bricolage headings.

## What it is

This is the stripped-down phone build. It mirrors the desktop navigation and design:

- Home with edition chips, Play, version, mods/folder tiles, invite code
- Instances
- Mods with enable switches
- Servers with the real `/api/v1` control API: status, players, start/stop/restart, console
- Wardrobe and Shop previews
- Settings

It does **not** run the Java Minecraft client. Android cannot launch the Java game that `horizon-launcher` prepares. Game launch, mod installs and world management stay on the desktop app; the phone build is the companion/control surface.

## Build

Requirements: JDK 17, Android SDK 35, Gradle 8.11+.

```bash
cd android
gradle :app:assembleRelease
```

The release APK is `android/app/build/outputs/apk/release/app-release.apk`.

For a local release build, generate the throwaway signing key first:

```bash
keytool -genkeypair -v -keystore android/app/debug.keystore -alias androiddebugkey \
  -keyalg RSA -keysize 2048 -validity 10000 -storepass android -keypass android \
  -dname "CN=Android Debug,O=Android,C=US"
```

The `Horizon Android` GitHub Actions workflow does this automatically and uploads the release APK.

## Design source

Colours and radii come from `crates/horizon-theme/src/glass.rs`; fonts are the bundled Geist and Bricolage files from `crates/horizon-theme/fonts/`.
