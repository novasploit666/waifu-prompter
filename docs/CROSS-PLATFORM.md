# Windows and Android development builds

These are development builds of the existing application. The shared frontend, schema, application identifier and Linux data paths are unchanged. Do not publish or deploy until integration testing is complete.

## Windows (x86_64)

Use Windows 10/11 with the Microsoft C++ build tools, Rust stable (at least 1.89), Node 22 and WebView2. Run `npm ci`, `npm test`, `npm run dev`, then `npm run build -- --bundles nsis,msi`. The platform configuration includes an offline WebView2 installer; the app itself does not require network access. The installers are not Authenticode-signed, so SmartScreen may warn. The Build Windows workflow creates both installers and checksums as an artifact only.

Native data remains under Tauri's app configuration directory (typically `%APPDATA%\com.waifuprompter.app`). Windows uses an exclusive OS file lock and rejects reserved device filenames. Native exports retain the existing filesystem checks. Verify installation, overwrite, rename, restore, clipboard, offline startup and two concurrent processes on a real Windows system.

## Android (ARM64, API 26+ target)

Install Node 22, Rust stable, JDK 17, Android SDK command-line tools, platform SDK and NDK 28.2.13676358. Set `ANDROID_HOME` and `NDK_HOME`, then `rustup target add aarch64-linux-android`. Run `npm ci` and `npm run android:prepare`. The generated Gradle project is intentionally ignored; the tracked Kotlin overlay and preparation script recreate it. Run `npm run android:dev` with a connected device or emulator, or `npm run android:build -- --target aarch64 --debug` for a development APK.

The Kotlin bridge uses Android's Storage Access Framework to open and create documents, reads bounded UTF-8 data and writes only to the user-selected URI. It does not require broad storage permission. Managed datasets and backups stay in app-private storage. Presets and history remain in the embedded WebView's IndexedDB. Exports through external document providers are not atomic; keep local managed copies. Back closes dialogs or backgrounds the activity. Verify keyboard dismissal, rotation, lifecycle recovery and back behavior on hardware. Uninstalling the app can delete local data; export important datasets first.

### GitHub Actions signing

Build Android defaults to a debug-signed ARM64 APK. It is for testing, not public distribution. For a stable release signature, generate and securely retain your own keystore (do not commit it):

```sh
keytool -genkeypair -v -keystore waifu-release.jks -alias waifu -keyalg RSA -keysize 2048 -validity 10000
base64 -w0 waifu-release.jks
```

Add the encoded keystore and credentials under repository Settings → Secrets and variables → Actions: `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`. Do not share these values. Enable `signed_release` when dispatching Build Android. The workflow aligns, signs and verifies the APK; it uploads an artifact but does not publish a release. Preserve the same key for future upgrades. Debug and release signatures differ; uninstalling a debug build before installing release can erase its data.

## Integration gates

- Linux AppImage/RPM: build and launch, verify old data remains intact.
- Windows: install both formats independently; test Windows 10 and 11, offline operation and data safety.
- Android: install APK on ARM64 hardware, import/export via Files, cancel picker, copy, rotate, use back and keyboard, restart offline.
- Web: regression test existing PWA and local storage.

No platform runtime or package build has been verified in the patch-generation environment. Use the unified release procedure in RELEASING.md after acceptance testing.
