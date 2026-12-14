# Platform compatibility

| Target | Runtime | Packages |
| --- | --- | --- |
| Linux x86_64 | WebKitGTK | AppImage, RPM |
| Windows x86_64 | WebView2 | NSIS EXE, MSI |
| Android ARM64 | Android WebView | APK |
| Web | Browser | Static site / PWA |

Linux has no KDE-specific dependency. X11 and Wayland behavior, native transparency and library availability vary by distribution and compositor. Windows uses native file dialogs and file locking. Android uses the Storage Access Framework and app-private storage. The application identifier and existing storage keys are preserved by design.

These are implementation targets, not a certification matrix. Record actual build and runtime results in [QA.md](QA.md). See [CROSS-PLATFORM.md](CROSS-PLATFORM.md) for setup.
