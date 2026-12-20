# Releasing

The workspace version (`[workspace.package] version`) is the application version. 0.1.0 is the first release.

1. **Gate.** `scripts/check.sh` passes on a clean checkout of `main`; `git status` is clean.
2. **Heavy tests.** With the language model installed, run the release-only tests that the gate skips:
   `cargo test --release -p studyfrog-candle -- --nocapture` (latency budget, calibration).
3. **Benchmarks.** `cargo bench --workspace` on an otherwise idle machine; compare with
   [BENCHMARKING](BENCHMARKING.md) and record any change in the baselines table.
4. **Changelog.** Rename `## [Unreleased]` in `CHANGELOG.md` to `## [x.y.z] - YYYY-MM-DD` and add a fresh empty
   `## [Unreleased]` above it. Update the release notes in `docs/RELEASE_NOTES_x.y.z.md`.
5. **Version.** For anything after 0.1.0 bump `[workspace.package] version`, run `cargo check` to refresh
   `Cargo.lock`, commit as `chore(release): x.y.z`.
6. **Package.** `scripts/package-appimage.sh` (downloads a pinned `appimagetool`); start the resulting
   `target/appimage/StudyFrog-x.y.z-x86_64.AppImage` on a desktop session and open a vault. Record its
   SHA-256 (`sha256sum`) next to the file. (0.1.0 was packed and started this way on 2026-10-30.)
6a. **Package Windows and macOS.** Build the release binary on each platform (`cargo build --release --locked -p studyfrog-app`),
   then run the packaging script with the version from the workspace package:
   - Windows (PowerShell, from the repository root): `scripts/package-windows.ps1 -Binary target\release\studyfrog.exe -Version x.y.z`
     writes `target/package/StudyFrog-x.y.z-windows-x86_64.zip` and a `.sha256`. The zip holds `studyfrog.exe`, `studyfrog.ico`
     and the licences, changelog and release notes. Unzip it and run `studyfrog.exe --print-paths` and `studyfrog.exe logs`.
   - macOS (from the repository root): `scripts/package-macos.sh --binary target/release/studyfrog --version x.y.z --arch arm64`
     writes `target/package/StudyFrog-x.y.z-macos-arm64.dmg` and a `.sha256`. The disk image holds `StudyFrog.app` and a link to
     `/Applications`. Mount it and run the binary inside the bundle with `--print-paths` and `logs`.
   - Icons: `scripts/package-icons.py` writes `studyfrog.ico` and `studyfrog.icns` from the PNGs in `packaging/` (16, 32, 48 and
     256 px); the scripts call it, so the icons need no separate step.
   - Both packages are unsigned. Release notes must say so, and tell macOS users to open the app from the Finder context menu
     (Open) the first time, and Windows users to choose "Run anyway" in SmartScreen. Signing waits for the owner's certificates.
   - The `release` workflow in `.github/workflows/release.yml` runs these steps on `windows-latest` and `macos-14` for each `v*` tag,
     smoke-tests the packaged artifact on its platform, and attaches both packages to the release beside the Linux files.
7. **Tag.** (The `release` workflow in `.github/workflows/release.yml` does the publishing below when a `v*` tag is pushed:
   it runs the gate, builds the AppImage and creates the GitHub release from `docs/RELEASE_NOTES_x.y.z.md`.) `git tag -a vx.y.z -m "StudyFrog x.y.z"`. Push the tag, and attach the AppImage and its checksum to
   the release, once a remote exists (CI in `.github/workflows/ci.yml` builds the same image on every push to
   `main` as an artifact).

Nothing in this list is automated beyond steps 1, 6 and 6a in CI. A release is only claimed after step 6 has been
done on a real desktop.
