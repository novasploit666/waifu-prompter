# Release procedure

1. Finish ROADMAP.md release blockers and manual DEBUGGING.md checks on Fedora KDE Wayland, clean Linux and mobile browsers. Back up test datasets.
2. Run CI and confirm Pages deployment. Verify all version declarations and lockfiles agree with the intended tag.
3. From Actions, run **Build AppImage** on the intended main commit. Download the artifact and verify SHA256SUMS; test that exact binary on clean Linux.
4. After approval, create and push an annotated `v1.0.0` tag at the tested commit. Run **Prepare draft release** from Actions with that tag and the successful build run ID. The workflow checks the run's commit and downloads its artifact rather than rebuilding.
5. Inspect the draft assets, checksums and notes; publish manually only after approval. Replace README's download destination with the actual asset URL after publication.

No tag or public release is created by normal pushes. The draft workflow requires repository write access. Never overwrite a published release. The build uses Ubuntu 22.04 as a Linux compatibility baseline; it does not certify Fedora or other distributions.
