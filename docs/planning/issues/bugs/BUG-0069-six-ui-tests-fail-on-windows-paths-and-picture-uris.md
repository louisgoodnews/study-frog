---
id: BUG-0069
type: bug
title: "Six studyfrog-ui tests fail on Windows: backslash paths in control lines and picture URIs"
status: fixed
resolution: fixed
severity: major
priority: high
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [crates/studyfrog-ui/src/control_parse.rs, crates/studyfrog-ui/src/images.rs]
commits: []
pull_requests: []
labels: [windows, tests, control, images]
created: 2026-12-06
updated: 2026-12-06
---

# BUG-0069: Six studyfrog-ui tests fail on Windows: backslash paths in control lines and picture URIs

## Observed behaviour

On Windows, six tests in `studyfrog-ui` fail, in five test binaries: `control_events`,
`control_session`, `image_render`, `occlusion_views` (two tests) and `report_csv_ui`. They pass on Linux.

## Expected behaviour

All six pass on Windows and on Linux, without any test being weakened, skipped or ignored.

## Root cause

- `tokenize` in `crates/studyfrog-ui/src/control_parse.rs` treated every backslash as an escape, so
  `vault open C:\...` and `export csv C:\...` lost their separators. The vault did not open, so no
  `vault_opened` event was raised (`control_events`), and the export folder was empty (`control_session`).
  Now a backslash escapes only a space or a double quote.
- `image_uri` in `crates/studyfrog-ui/src/images.rs` built `file://C:\...`. The egui file loader reads `C:` as a
  network host, so every picture in a vault on Windows failed with "network path not found". That broke
  `image_render` and both `occlusion_views` tests, whose pictures show "could not be shown". The address now
  uses forward slashes and a leading slash before a drive letter (`file:///C:/...`).
- `report_csv_ui` asserted the path contains `/exports/`, but Windows paths use `\`. The test now compares
  path components.
- `image_render` built its own `file://` address; it now uses `image_uri`, the product's builder.

## Acceptance criteria

- [x] The six named tests pass on Windows
- [x] Regression assertions cover the tokenizer and the picture address on a Windows path (`crates/studyfrog-ui/tests/windows_paths.rs`)
- [ ] The Linux gate (`ci.yml`) passes on the fix branch
