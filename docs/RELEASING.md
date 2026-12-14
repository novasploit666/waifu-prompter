# Release procedure

Normal pushes do not publish releases. Disable Render auto-deploy during development. Build AppImage, Build Windows and Build Android produce test artifacts only. Publish Release builds all platforms and verifies their checksums; leave publish unchecked for a rehearsal. The unified workflow requires persistent Android signing secrets even for rehearsal; standalone Android builds can use debug signing. See CROSS-PLATFORM.md for key setup. Keep the signing key backed up privately.

Before publication, complete QA.md on real platforms, including upgrading from v1.0.0 on Linux. Run Publish Release on main with publish checked only after QA. All required jobs must succeed. The workflow refuses to overwrite existing releases or conflicting tags. The final artifact contains AppImage, RPM, EXE, MSI, signed ARM64 APK and SHA256SUMS. Windows installers are not Authenticode signed. Render deployment is separate and manual after approval.
