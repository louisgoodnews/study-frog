# StudyFrog 1.6.0

Cross-platform local CI, full 45-language catalogue parity, Prompt Builder Delete/Export, and startup/layout fixes.

## Added

- **Cross-platform local Python CI runner (`EPIC-089`, `EPIC-090`, `EPIC-092`):** `scripts/ci/local_ci.py` (with pure-Python `policies.py`, `checks.py`, and `control_parity.py`) runs the gate on Windows, Linux, and macOS without hosted CI, dispatches Linux from Windows via WSL, and verifies `--control-stdio` JSON Lines parity across Windows and Linux binaries.
- **Prompt Builder toolbar management (`EPIC-095`):** Delete (two-click confirm) and Export `.md` buttons with `prompt-file-delete*` and `prompt-file-export*` keys across all 45 locales.
- **45-language catalogue parity (`EPIC-087`, `STORY-0301`–`STORY-0304`):** full coverage across all 33 `.ftl` modules per locale (1,485 files total), `STRICT_MISSING = True`, literal baseline lowered to `0`, and runtime OS CJK system font loading (`fonts_cjk.rs`).
- **Windows and Linux reference measurements (`STORY-0203`, `EPIC-067`):** full Windows 11 (`LODEGO_PROPT-IT`) baseline suite (`srs`, `rehearsal`, `graph`, `i18n`, `report`, `store`, `pdf`, `slm`) in `docs/guides/BENCHMARKING.md` and `docs/hardware-profile-windows-ref.md`.

## Changed

- **Multi-platform install docs (`EPIC-092`):** `README.md` documents Linux (`AppImage` / `tar.gz`), Windows (`zip` + SHA-256), and macOS (`dmg` + SHA-256) install steps and unsigned first-release notices.
- **Wide-screen prose measure (`TASK-0331`):** wrapped remaining Settings prose sentences to the reading measure.

## Fixed

- **Startup welcome toast localisation (`BUG-0077`):** synced `ui_language::sync` in `vault_ui::started` before building the Welcome toast and settings error notice so they render in the OS/configured locale.
- **Status bar overlap (`BUG-0078`):** lifted the floating menu button above the bottom status bar (`STATUS_BAR_CLEARANCE = 24.0`).
- **Windows zip root path (`EPIC-092`):** fixed `README.md` and `.github/workflows/release.yml` to match `scripts/package-windows.ps1`, which places `studyfrog.exe` at the zip root.

## Install

Download the package for your platform and verify its `.sha256` file before running.

### Windows (`x86_64`)
- `StudyFrog-1.6.0-windows-x86_64.zip` (and `.sha256`) — unzip and run `studyfrog.exe` directly (contains `studyfrog.exe`, `studyfrog.ico`, `README.md`, `LICENSE`, `CHANGELOG.md`, and `RELEASE_NOTES.md`).
- **Unsigned release:** this Windows build is **not code-signed**. Windows SmartScreen may warn about an unknown publisher; verify the SHA-256 checksum first, then click **More info → Run anyway**.

### Linux (`x86_64`)
Requires OpenGL and X11 or Wayland (file dialogs need an XDG desktop portal).
- `StudyFrog-1.6.0-x86_64.AppImage` (and `.sha256`):
  ```sh
  sha256sum -c StudyFrog-1.6.0-x86_64.AppImage.sha256
  chmod +x StudyFrog-1.6.0-x86_64.AppImage && ./StudyFrog-1.6.0-x86_64.AppImage
  ```
- `StudyFrog-1.6.0-x86_64.tar.gz` (and `.sha256`):
  ```sh
  sha256sum -c StudyFrog-1.6.0-x86_64.tar.gz.sha256
  tar -xzf StudyFrog-1.6.0-x86_64.tar.gz && ./StudyFrog-1.6.0/bin/studyfrog
  ```

### Known Platform Limits
- Windows and macOS releases are **unsigned** (no code-signing or notarisation certificate yet).
- macOS `.dmg` artifacts are not built on this Windows/Linux release host (`scripts/package-macos.sh` requires macOS).
- Speech-to-text, read-aloud, and handwriting recognition require external model downloads; no models are bundled inside the packages.

## Upgrading from 1.5.0

Drop-in upgrade: existing vaults, settings, and SQLite databases open without manual migration.
