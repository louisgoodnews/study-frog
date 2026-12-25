# Hardware Profile: Windows Reference Machine (`LODEGO_PROPT-IT`)

Date recorded: 2026-12-24
Role: Windows reference machine for StudyFrog measurements and benchmarks (alongside the Linux reference machine `homebox-ref` in [ADR 0014](adr/0014-reference-benchmark-machine.md)).

## System identity

| Field | Value |
|---|---|
| Hostname | `LODEGO_PROPT-IT` |
| Manufacturer | LENOVO |
| Model | `21SACTO1WW` |
| Operating system | Microsoft Windows 11 Pro `10.0.26300` (Build `26300`) |
| Architecture | 64-bit (`x86_64-pc-windows-msvc`) |
| Power scheme | `381b4222-f694-41f0-9685-ff5bb260df2e` (Balanced / *Ausbalanciert*) |

## Compute & memory

| Field | Value |
|---|---|
| CPU | Intel(R) Core(TM) Ultra 7 255U |
| Physical cores / logical processors | 12 cores / 14 logical processors |
| Max clock speed (reported) | 2000 MHz |
| L2 cache | 10,240 KB (10 MB) |
| L3 cache | 12,288 KB (12 MB) |
| Total physical memory | `16,657,473,536` bytes (15.51 GiB) |
| GPU | Intel(R) Graphics (Driver `32.0.101.8991`) |

## Toolchain

| Field | Value |
|---|---|
| `rustc` | `rustc 1.99.1 (58cf8f9c3 2026-10-13)` |
| `cargo` | `cargo 1.99.1 (5f94df478 2026-08-27)` |

## Notes

- Measurements taken on this machine should be recorded with hostname `LODEGO_PROPT-IT` and power scheme *Balanced* so they are never conflated with Linux `homebox-ref` (Intel Core i5-10210U, Linux 7.3.5) baseline numbers in [BENCHMARKING.md](guides/BENCHMARKING.md).
- Default main-thread stack reserve on Windows debug builds (no `.cargo/config.toml`) is `1,048,576` bytes (1 MB).
- See [TASK-0343](planning/issues/tasks/TASK-0343-peak-main-thread-stack-on-the-windows-1-mb-run.md) for the 1 MB debug main-thread stack measurement recorded on this machine.
- See [TASK-0370](planning/issues/tasks/TASK-0370-add-studyfrog-i18n-crate-with-fluent-catalogue.md) for the `studyfrog-i18n` criterion lookup benchmark recorded on this machine.
- See [TASK-0386](planning/issues/tasks/TASK-0386-measure-script-font-binary-size-and-start-up-memory-on-the-reference-machine.md) for the release binary size and start-up memory measurements (with and without Noto script fonts) recorded on this machine.
- See [STORY-0326](planning/issues/stories/STORY-0326-hint-field-on-cards-and-questions.md) for the `studyfrog-report` criterion benchmark suite recorded on this machine.

## Measured Benchmarks (`LODEGO_PROPT-IT`, M1–M4)

Recorded in `--release` on `LODEGO_PROPT-IT` (Windows 11 Pro `10.0.26300`, Balanced power scheme):

### `image_edit_bench` (`EPIC-094`)

| Fixture | Rotate | Crop | Resize | Annotate |
|---|---:|---:|---:|---:|
| `1600x1200` PNG | `97.8 ms` | `68.0 ms` | `175.8 ms` | `107.6 ms` |
| `1600x1200` JPG | `187.1 ms` | `80.6 ms` | `216.5 ms` | `192.9 ms` |
| `4898x4898` 24 Mpx PNG | `2086.6 ms` | `865.0 ms` | `3103.8 ms` | `1306.6 ms` |
| `4898x4898` 24 Mpx JPG | `4833.9 ms` | `1820.0 ms` | `7959.8 ms` | `4360.1 ms` |
| `6000x4000` 24 Mpx PNG | `2843.9 ms` | `1571.0 ms` | `5929.1 ms` | `2122.1 ms` |
| `6000x4000` 24 Mpx JPG | `6423.9 ms` | `1384.0 ms` | `3083.1 ms` | `2179.4 ms` |

### `pdf_recognise_bench` (`EPIC-084`)

- 200-stroke 20-line page: `collect=272.7 us`, `convert=159.6 us`, `chars=159` (vs 60 s `DEC-0099` budget).

### `stt_bench` (`EPIC-083`)

- `10s_resample_wav_roundtrip=41.911 ms`, `discard_0.1s=0.083 ms`, `ptt_fake_dispatch=1.527 ms` (`skipped real runtime: weights not installed`).

### `picture_budget_bench` (`EPIC-093`)

- `1600x1200`: `decode=32.74 ms`, `upload+frame=6.88 ms`.
- `6000x4000`: `decode=730.05 ms`, `upload+frame=5.80 ms` (scaled to `1600x1066`).
- `24Mpx+`: `decode=0.55 ms`, `tex=None`.
- Memory delta: `delta_heap=13.83 MiB`, `delta_working_set=14.27 MiB` (vs 160 MiB `DEC-0102` cap).
