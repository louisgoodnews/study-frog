# Handwriting model between Convert presses: STORY-0267

- **Item:** STORY-0267 (convert handwriting to a reviewed note), Step 2 as built by AGT-239 (commit 46480603 on main).
- **Agent:** AGT-243, research only. Nothing was built, compiled or tested (DEC-0087). No cargo, no gate, no model download.
- **Question:** how the approved TrOCR model (DEC-0094, about 2.2 GB) is held between Convert presses: (a) no cache,
  (b) kept for the app session, released on a timer or on memory pressure, (c) kept only while a review is open,
  (d) hash verified once per app start, weights reloaded each time. Whether the hash may be skipped after the first
  verification, and what happens when the file changes on disk.
- **Decision (for the coordinator to record as a DEC):** option **(d)**, with the skip rule and the file-change rule in
  section 5. Option (a) with the single-read fix in section 6 is the fallback if the owner's measurement shows the hash
  is cheap.
- **Estimates:** every figure below marked *estimate* is arithmetic on stated assumptions or a typical hardware range.
  None is measured. The reference machine is the owner's local machine (DEC-0096), and its RAM and CPU are not recorded
  in the repository, so the memory figures are increments, not shares of total RAM.

## 1. Facts from the code (main, 2026-12-20)

- `crates/studyfrog-candle/src/trocr.rs`: `trocr_open` calls `check_model` (hashes the weights file, 64 KiB blocks, in
  `trocr/gate.rs`) and then `load::load`, which reads the weights a second time with `std::fs::read` into a `Vec<u8>` and
  builds the model with `VarBuilder::from_buffered_safetensors(bytes, DType::F32, &Device::Cpu)` (`trocr/load.rs`).
  The file is read twice per Convert. The hash and the load are not one read, so the bytes that are hashed are not
  guaranteed to be the bytes that are loaded (a file replaced between the two reads is loaded unverified).
- `crates/studyfrog-ui/src/exec_pdf/recognise.rs`: each Convert calls the opener (`open_approved`) and drops the returned
  `Box<dyn Recogniser>` when `convert_page` returns. So today nothing is resident between presses (status quo, option a).
- Convert is the review opening. `crates/studyfrog-ui/src/pdf_ui/review.rs` (`open`) is the only place that emits
  `PdfEffect::Recognise`. One Convert therefore starts one review, and a review is one Convert in the current UI.
- The worker is one thread with one `Worker` for the whole app session (`crates/studyfrog-ui/src/runtime.rs`,
  `spawn`). Any field on `Worker` lives until the app quits.
- Precedent: `crates/studyfrog-ui/src/exec_run/answers.rs` opens the semantic runtime once with
  `w.slm.get_or_insert_with(...)` and keeps it on the `Worker` for the session. No timer and no release exist for it.
- There is no memory-pressure signal in the repository: no `sysinfo`, no PSI or low-memory code in `crates/`, `docs/rules/`,
  `docs/specs/` or `docs/architecture/` (grep). `Cargo.lock` has no `sysinfo` entry.
- `crates/studyfrog-ui/Cargo.toml` depends on `studyfrog-slm` and not on `studyfrog-candle`. The opener is a plain
  function pointer, `RecogniserOpener = fn(&Path) -> Result<Box<dyn Recogniser>, RecogniseError>`
  (`crates/studyfrog-ui/src/host.rs`). Any state the UI passes to the opener must be a type that `studyfrog-slm` owns
  (DEC-0095, ADR 0021).
- File size: `model.safetensors` is 2,232,985,336 bytes (2.23 GB, 2.08 GiB; DEC-0094). If it is F32, that is about
  558 million parameters (2,232,985,336 / 4), which matches the 0.56 B estimate in `docs/research/handwriting-options.md`.
  The dtype is not read from the header in the repository (`docs/research/handwriting-model-pin.md` says so). Figures
  below assume F32; section 7 lists the check.
- Candle detail: `candle-nn` 0.11 holds the buffer inside `BufferedSafetensors` (it owns the `Vec<u8>` and the header)
  and the model's tensors are built from it, so during construction both the buffer and the built tensors are in memory.
  I read the constructor and did not read the copy path line by line, so the peak below is an estimate.
- The per-page budget (30 s for 20 lines, `docs/research/handwriting-measurement-plan.md`, a proposal) and the
  per-line encoder cost of 2 to 7 s (the same note, an estimate for fp32 on CPU) set the scale of the decode time. Decode
  is the same in every option and is outside this decision.

## 2. Costs of one Convert, by option

Reload overhead is what the options change. Decode time is the same in all options.

Hash (H), read (R), build (B). Central values used: H = 2.2 s (about 1 GB/s SHA-256, typical for software or partial
SHA-NI on a desktop CPU), R = 0.5 s (2.23 GB from the page cache at about 4 to 5 GB/s), B = 1.0 s (copy and first-touch
page faults for 2.23 GB). All are *estimates*.

| Option | Resident between presses | Peak during a Convert | Reload overhead per Convert, warm cache (estimate) | Cold cache, slow disk (estimate) |
|---|---|---|---|---|
| (a) no cache (status quo) | 0 | about 4.5 GB, released on return | H + R + R + B = 2.2 + 0.5 + 0.5 + 1.0, about **4.2 s** | up to about 15 s |
| (b) kept for the session, timer or pressure | 2.2 GB from the first Convert until the release | about 4.5 GB on the first load only | about **0 s** after the first Convert, then the first-Convert cost (4.2 s) | the same once |
| (c) kept while the review is open | 2.2 GB for as long as the review is open (minutes) | about 4.5 GB on the load | about **4.2 s** per review, because one Convert opens one review; no second Convert exists in the UI | as (a) |
| (d) verify once, reload weights each time | about 0 (a path, a 64-character hash and a fingerprint) | about 4.5 GB, released on return | R + B = 0.5 + 1.0, about **1.5 s**; first Convert of the session 4.2 s | up to about 6 s (one read, a slow disk) |

Peak arithmetic: buffer 2.23 GB plus built F32 tensors 2.23 GB = 4.47 GB (estimate, F32 file, copy path assumed).
If the file were BF16 or F16, the built tensors would be twice the file size in F32, so the peak would be about
2.23 + 4.47 = 6.7 GB. Section 7 asks for the dtype.

Context for the time figures: the decode of a 20-line page is estimated at 40 to 140 s (2 to 7 s per line,
`handwriting-measurement-plan.md`, estimate). Against that, the reload overhead of 4.2 s is about 3 to 10 % of a Convert.

## 3. Options in detail

### (a) No cache (status quo)

- **Memory:** zero between presses; about 4.5 GB during a Convert (estimate, section 2).
- **Time:** about 4.2 s warm, up to about 15 s cold, on every Convert (estimate).
- **Risk:** the hash runs on every press, and the file is read twice, so the check and the load can disagree (section 1).
  That is a correctness risk, not only a speed one.
- **Confirm on the owner's machine:** time H, R and B on the owner's machine (section 7, step 2). If H is under about
  0.5 s, the skip in (d) is worth little and (a) with the single read is enough.

### (b) Keep the opened model for the app session, released on a timer or on memory pressure

- **Memory:** 2.23 GB resident from the first Convert until the release. A timer (for example five minutes after the last
  Convert) keeps it resident through an ordinary study session, because the review is not used every five minutes.
  Release on memory pressure needs a platform signal the repository does not have (no crate, no PSI or
  `NSApplication` hook). That is a new dependency or platform code, and so an ADR.
- **Time:** about 0 s reload after the first Convert (saves about 4.2 s per Convert; estimate).
- **Risk:** the largest resident footprint in the app, held by a model that most sessions never use. The app's own
  picture budget (DEC-0102) is 160 MiB. On a machine with little free RAM (unknown for the reference machine) the resident
  weights can push the system into swap while the user is studying. The precedent of the semantic runtime
  (`exec_run/answers.rs`) is a smaller model held for the session, not 2.2 GB.
- **Confirm:** VmRSS of the app ten minutes after one Convert, with `free -h` recorded.

### (c) Keep the model only while a review is open

- **Memory:** 2.23 GB resident for the length of the review, which is the time the person spends reading and typing
  (minutes; estimate).
- **Time:** no saving in the current UI. One Convert opens one review, so the model is loaded once per review either way.
  Only a second Convert inside the same review would benefit, and the UI has no such path. This option is (a) with a longer
  residency.
- **Risk:** residency during typing, and a second release point (review close, save, cancel, and the dialog closed by
  the window manager) that must all be wired. Little gain for that risk.
- **Confirm:** not needed; the flow has no second Convert. If a second Convert is added later, measure then.

### (d) Verify the hash once per app start, reload the weights on each Convert

- **Memory:** about 0 resident. The verified record holds the path, the approved hash string (64 bytes) and a fingerprint
  (section 5), a few hundred bytes. The peak during a Convert is as in (a).
- **Time:** saves the hash on every Convert after the first, about 2.2 s warm (estimate). The reload is about 1.5 s warm.
- **Risk:** the skip is only sound if the file is unchanged, which the fingerprint rule in section 5 checks. Without ctime
  (Windows, and some other platforms) the rule falls back to hashing on every Convert, which is (a).
- **Confirm:** H, R and B on the owner's machine, and that a file replaced on disk is re-hashed (section 7, step 3).

## 4. Decision

**Option (d).**

Reasons:

1. **Memory.** The residency that makes (b) and (c) attractive costs 2.23 GB for time the person does not spend
   converting. (d) keeps the steady state at about zero and has the same peak as (a). Nothing new is needed on the
   memory side, so there is no pressure signal to add and no new dependency.
2. **Time.** The part that can be removed safely is the hash (about 2.2 s warm, the largest single fixed reload cost).
   Caching the weights (b, c) would remove about 4 s per Convert, which is 3 to 10 % of an estimated page. The per-page
   cost is in decode, and no option here changes it.
3. **Correctness.** The current code hashes and then loads the file in two reads. (d) reads the file once, hashes the
   bytes that are loaded, and skips the hash only when the file's fingerprint says the bytes are unchanged. This closes
   the gap in section 1 in every option that keeps the single read.
4. **Simplicity.** (d) is about 150 lines across the files in section 8. (b) needs a pressure signal or a timer, a
   residency rule and an ADR.

Why not (a) alone: the single read fixes the correctness gap, but (a) still pays the hash on every press. Option (a) with
the single read is the fallback in section 7 if the measurement shows the hash is under about 0.5 s on the owner's machine.

## 5. The hash-skip rule and the file-change rule

**Verified record.** After the first successful verification in the app session, the worker keeps a record: the vault-
independent `path` of the weights file, the approved `sha256`, and a `fingerprint` of the file taken before the read.
The fingerprint is `len`, `dev`, `ino`, `mtime` and `ctime` (nanoseconds) from `std::os::unix::fs::MetadataExt`. On
platforms without `ctime` the fingerprint is `None`, and no skip is allowed there.

**Skip rule.** A Convert may skip the hash only when all of these hold:

1. The record's `path` equals the path being opened.
2. A `stat` before the read equals the record's fingerprint.
3. The record's verification time is more than 2 s after the file's `ctime` (the racy-timestamp rule that git's index
   uses: a change inside the timestamp's granularity may not show, so such a record is not trusted and the file is
   hashed).
4. A `stat` after the read equals the `stat` before the read. This shows that no write (which changes `ctime`) happened
   during the read, so the bytes read are the verified bytes.

If any condition fails, the bytes that were read are hashed. The hash is always of the bytes that the model is built
from, never of a different read.

**Why the skip is sound.** A write to the file changes `ctime` to the current time, and a userspace process cannot set
`ctime`. So equal `ctime` values before and after the read mean no write happened since verification. The residual risk
is a clock set backwards followed by a rewrite with the same `ctime`, and a filesystem with coarse timestamps; rule 3
covers the second, and the first is accepted and noted for the owner.

**File changes between presses.**

| What happened | What the next Convert does |
|---|---|
| Nothing changed | Skips the hash (rules 1 to 4), reads and builds |
| The file was replaced or edited (new `ctime`, maybe new `ino`) | Hashes the bytes read; equal to the approved hash: continue and update the record. Different: refuse with `ModelNotApproved` and clear the record |
| The file was replaced by a model download (the wizard, `ModelHost`) | As above: a new `ctime` and `ino` force the hash |
| The file is missing | `ModelMissing` as today; the record is cleared |
| The path in the configuration changed | Rule 1 fails: hash the new file |
| The file changed during the read | Rule 4 fails: the bytes read are hashed, so a mismatch is refused |
| Any refusal or error | The record is cleared, so the next Convert hashes again |
| The app restarts | The worker starts with no record: the first Convert hashes (once per app start) |

## 6. Defect found in the current code (fix in every option)

`check_model` hashes `model.safetensors` with one read, and `load::load` reads it again. A replacement between the two
reads is loaded without being hashed. The fix is one read: `load` takes the bytes, the hash is computed over those bytes,
and the model is built from the same `Vec<u8>`. Peak memory does not change, because the buffer is already held during
the build. This change belongs to the implementation of (d), and it is needed even if (a) is chosen.

## 7. Measurement on the owner's machine (before the decision is final)

Reference machine: the owner's local machine (DEC-0096). Run on a quiet machine (load below the gate in
`docs/guides/BENCHMARKING.md`). Record `free -h`, `lscpu` (look for `sha_ni`) and the GPU is not used.

1. **Dtype.** Read the header of `model.safetensors` with `python3 -I`: the first 8 bytes are a little-endian `u64`
   header length N, then N bytes of JSON; collect the `dtype` values. This settles the F32 assumption behind 4.5 GB.
2. **Components.** With temporary timing (not committed), time on the same file, five runs each, median:
   H (`sha256_file`), R (`std::fs::read`, warm and after `sync; echo 3 > /proc/sys/vm/drop_caches` for cold), B (the
   `VarBuilder` and `TrOCRModel::new` step). Decision rule: if median H is under 0.5 s, the owner may keep (a) with the
   single read (section 6) and drop the record; otherwise implement (d).
3. **Skip and file change.** Convert twice (the second must skip the hash); then `touch` the file and convert again (it
   must hash); then copy a different file of the same size over it and convert (it must refuse). Log the rule that fired.
4. **Memory.** Read `VmHWM` and `VmRSS` from `/proc/self/status` before the load, after the load, after the return, and
   ten minutes later. Pass: `VmHWM` during a Convert at or under about 2 times the weights size (about 4.5 GB, estimate);
   `VmRSS` ten minutes later at or under the baseline plus 200 MiB. If the peak is above that, the follow-up is to read
   the tensors one at a time from the file (the header gives the offsets), which keeps the peak near one copy.
5. **Time.** The 20-line page as in the measurement plan: median of three Convert times, reload overhead reported
   separately from decode. The 30 s budget is still the owner's decision.

## 8. Change list (for the implementation story, not made here)

- `crates/studyfrog-slm/src/recogniser.rs` (or a new module beside it if the file would pass 150 lines): plain data
  for the verified record and its fingerprint. No tensor or file code here (DEC-0095).
- `crates/studyfrog-candle/src/trocr/gate.rs`: the file-level check (layout), the fingerprint read (unix only), the skip
  rule and the racy-window rule, and the hash of the bytes read.
- `crates/studyfrog-candle/src/trocr/load.rs`: `load` takes the bytes (`Vec<u8>`) instead of reading the weights itself.
- `crates/studyfrog-candle/src/trocr/approved.rs`: `open_approved` takes the verified record as `&mut` state and returns
  it updated.
- `crates/studyfrog-candle/src/trocr.rs`: `trocr_open` passes the bytes and the record through; `pub use` for the new item.
- `crates/studyfrog-candle/tests/trocr_gate.rs`: tests for the skip, the re-hash on a changed `ctime`, the racy window, the
  mismatch and its clearing of the record, a missing file, and the platform without `ctime` (always hashes). Written, not
  run (DEC-0087).
- `crates/studyfrog-ui/src/host.rs`: `RecogniserOpener` takes `&mut` the record: `fn(&Path, &mut VerifiedModel) -> ...`.
- `crates/studyfrog-ui/src/exec/mod.rs`: new `Worker` field for the record.
- `crates/studyfrog-ui/src/exec_worker.rs`: the field in `worker_new`.
- `crates/studyfrog-ui/src/exec_pdf/recognise.rs`: `opened_model` takes `&mut Worker` and passes the record.
- `crates/studyfrog-app/src/lib.rs`: the wiring line is unchanged in name; its function type changes with the opener.
- `docs/src/` pages for every new top-level item, and the `//!` and `///` comments (documentation rules).

No change is needed in `scripts/check-deps.sh`, `crates/studyfrog-config`, or the planning files. The CHANGELOG line
belongs to the implementation story.

## 9. What this research did not do

- It did not measure H, R, B, the dtype, the peak or the RAM of the owner's machine. Every figure above is an estimate
  until section 7 is run.
- It did not read the candle copy path line by line (section 1).
- It did not decide the reference machine's per-page budget, which is the owner's decision (`handwriting-measurement-plan.md`).
- The DEC record for this decision is for the coordinator to write (DEC-NNNN, naming this note). This agent did not create
  a decision file.
