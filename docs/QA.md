# v1.1.0 release acceptance checklist

Record OS/version, device, commit, artifact SHA256, result and reproduction steps. All rows are pending real-platform verification; automated unit tests are not substitutes.

| Check | Linux | Windows | Android | Web |
|---|---|---|---|---|
| Launch/install | Pending | Pending | Pending | Pending |
| Generate/copy positive and negative prompts | Pending | Pending | Pending | Pending |
| Import, edit, save, export JSON and reimport | Pending | Pending | Pending | Pending |
| Restart and verify dataset, preset, history and theme | Pending | Pending | Pending | Pending |
| Restore backup; reject invalid JSON | Pending | Pending | Pending | Pending |
| Resize, light/dark, compact, dropdown search | Pending | Pending | Pending | Pending |
| Browse, preview, import bundled templates offline | Pending | Pending | Pending | Pending |
| Refresh GitHub catalog online; reject invalid response | Pending | Pending | Pending | Pending |
| Offline relaunch after first load | Pending | Pending | Pending | Pending |
| Upgrade from v1.0.0 without losing data | Pending | N/A | N/A | Pending |

Linux: test AppImage and RPM on Fedora, X11 and Wayland where available. Windows: test EXE and MSI separately on clean Windows 10/11, WebView2 installation and native file picker. Android: test ARM64 real device, signed APK, document provider, rotation, keyboard and back button. Web: test phone/tablet/desktop, HTTPS clipboard, IndexedDB and service-worker update. Back up existing data before upgrade tests. Do not publish until required checks pass.
