# DEC-0013: Speech clip provenance: restored FLEURS clips do not match the recorded hashes

- **Status:** accepted
- **Date:** 2026-12-02
- **Decided by:** coordinator, under the owner's 2026-12-01 instruction to decide from research
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** STORY-0262, STORY-0269, EPIC-083
- **ADR:** none

## Context

### What is known (with evidence)
- The speech comparison uses six FLEURS validation clips: German `de_de_1581`, `de_de_1586`, `de_de_1588` and English
  `en_us_1510`, `en_us_1548`, `en_us_1620`. Dataset: `google/fleurs`, Hub dataset revision
  `70bb2e84b976b7e960aa89f1c648e09c59f894dd` (CC-BY-4.0 as recorded in `docs/benchmarks/speech-spike-2026-11-30/results.md`).
  Sources recorded in the repo: `docs/benchmarks/speech-spike-2026-11-30/results.md` (section "Clips and references"),
  `docs/benchmarks/speech-spike-2026-11-30/clips-manifest.json`.
- The recorded per-file SHA-256 values are described in `results.md` as "WAV files as downloaded from the dataset's audio
  URLs". The repository records neither the audio URLs, nor the archive the WAVs came from, nor the extraction or conversion
  command. No script in `tools/speech-spike/` fetches or converts clips (checked: `bench.py`, `sherpa_bench.py`,
  `quiet_batch.py`, `wer.py`, `src/main.rs`, `src/decode.rs`, `src/mel.rs` only read clips from a directory).
- The durations in the manifest match the audio length reported by every timed run, for all six clips. Manifest: de_1586
  12.96 s, de_1588 11.34 s, de_1581 9.00 s, en_1548 6.54 s, en_1620 16.38 s, en_1510 7.92 s. Run output
  (`docs/benchmarks/speech-spike-2026-11-30/de-run1.txt`, `en-run1.txt`; `docs/benchmarks/speech-spike-2026-12-01-sherpa/quiet/`
  `sherpa-*-run*.txt`, `candle-*-run*.txt`): `audio_s` 12.96, 11.34, 9.00 (German) and 6.54, 16.38, 7.92 (English), identical in
  every run. So the originals had these lengths, and the restored clips are reported (by the owner, not checked here) to differ
  in bytes only.
- The restored clips are reported to mismatch the hashes for `de_de_1586`, `de_de_1588` and `en_us_1620` (owner report,
  2026-12-02). This session could not check that: `/home/louisgoodnews/.cache/studyfrog-speech-spike/clips/` is empty on this
  machine (listed 2026-12-02 08:4x), and no other copy of the restored WAVs is in the repository or in `~/.cache/`. The
  other three clips' restore status is not recorded. The hash comparison is therefore **unverified here**.
- The Parakeet spike's results file (`docs/benchmarks/parakeet-spike-2026-12-02/results.md`, on branch
  `research/story-0269-parakeet`, read with `git show`) says the clips "must be restored from the same official sources ...
  the six FLEURS clips, whose per-file hashes are in `docs/benchmarks/speech-spike-2026-11-30/results.md`". It names no
  source URL beyond the dataset's audio URLs, so the restore method is not reproducible from the repository.
- Where the clips are used: the Whisper small rows (candle and sherpa-onnx, fp32) in
  `docs/benchmarks/speech-spike-2026-12-01-sherpa/results.md`, the German and English WER in `docs/research/voice-local-models-report.md`
  (section 3.2), and DEC-0009. DEC-0009 and the sherpa WER (3 errors, 5.1%) rest on one clip: `de_de_1586`, where the sherpa
  output is "Diddnert Fingisch" for "did not finish".

### What the dataset source says (checked 2026-12-02, partly unverified)
- The Hub API page for the revision names sha `70bb2e84b976b7e960aa89f1c648e09c59f894dd` and `lastModified`
  2026-05-15T09:35:34Z. So the recorded revision existed before the spike (WebFetch of
  https://huggingface.co/api/datasets/google/fleurs/revision/70bb2e84b976b7e960aa89f1c648e09c59f894dd; summary, raw JSON not
  inspected, unverified in full).
- The dataset card (https://huggingface.co/datasets/google/fleurs) was fetched but the page was truncated before the licence and
  audio-distribution sections. **Unverified here:** the CC-BY-4.0 licence, whether audio is shipped as per-language archives or
  per-file WAV, and the stored sampling rate (the repo says 16 kHz mono).
- The FLEURS paper and loader documentation were not read. **Unverified:** whether any re-encoding (resampling, header rewrite,
  or a different WAV writer) occurs between the archive and a per-file extraction.

### What is not known
1. Whether the restored clips came from revision `70bb2e84...` or another revision.
2. Whether the originals were extracted from the per-language archive or fetched per file, and with which tool.
3. Whether the restored clips differ in content (speech, length, channels, sample rate) or only in container bytes.
4. Whether the three unlisted clips (`de_de_1581`, `en_us_1548`, `en_us_1510`) match their recorded hashes.
5. Whether the per-clip references in the manifest match the dataset's transcripts for the revision (not checked).

### Why this matters
Every figure in the speech comparison assumes one fixed set of six clips. If the clips changed, the old and new figures cannot be
compared directly, and DEC-0009's German WER finding (one clip) depends on the exact bytes of `de_de_1586`.

## Options

### Option 1: Re-fetch the exact original revision and verify the hashes
- **What it does:** obtain the six clips from `google/fleurs` at revision `70bb2e84b976b7e960aa89f1c648e09c59f894dd` (the file
  layout of the Hub repo is unverified here), using the same extraction the original run used (not recorded; see Context), and compare against the recorded SHA-256 values. Record the
  download URLs and the extraction command in `docs/benchmarks/speech-spike-2026-11-30/` before the next batch.
- **Cost:** a download of the German and English validation split from the Hub (size not checked; the archive may be large, so
  only the two language configs should be fetched), plus about an hour of work. No change to the runtimes, the tool or the
  measurements.
- **Effect on comparability:** full. If the hashes match, all existing figures (candle and sherpa-onnx Whisper small, WER,
  peak RSS) stay valid, and the Parakeet batch can join them directly in one table, as STORY-0269 criterion 5 asks.
- **Risk:** the original extraction method is not recorded. If the recorded hashes were produced from per-file URLs that no
  longer serve the same bytes, no exact match is possible. In that case Option 1 reports a failure and the others apply.

### Option 2: Accept the restored clips and re-measure every runtime on them, labelled as a new baseline
- **What it does:** declare the restored clips the new clip set, update `clips-manifest.json` with their hashes, and re-run candle
  Whisper small, sherpa-onnx Whisper small (fp32) and Parakeet TDT v3 (int8, as STORY-0269 records) in one interleaved quiet batch:
  5 runs per language per runtime, under the 2.0 load gate. Label the table "baseline 2".
- **Cost:** the largest. Three runtimes times two languages times five runs, each run gated on a 1-minute load under 2.0. On this
  machine the load was 16 to 38 at the time of writing, and the 2026-12-01 batch waited up to 30 minutes per run. Plausibly a day
  or more of machine time, and it blocks other speech work.
- **Effect on comparability:** the old figures (RTF 1.97/2.02 candle, 0.97/0.96 sherpa; WER 1.7%/5.1% German, 13.0% English) are
  kept as an archived record and labelled "baseline 1 (original clips)". They are not mixed with baseline 2. The runtime ranking
  is re-checked, not assumed. Figures in DEC-0009 and the report must be cited against their baseline.
- **Risk:** the clips may still differ in content from the FLEURS reference, so WER against the recorded reference texts would need
  re-checking (the manifest references were taken from the original set).

### Option 3: Use only the clips whose hashes still match, and say the sample is smaller
- **What it does:** keep the clips whose SHA-256 matches (at least `de_de_1581`, `en_us_1548` and `en_us_1510`, if their status
  is confirmed) and drop the three mismatched ones. The German set falls to one clip (9.00 s, 15 words), which cannot support any
  German WER claim.
- **Cost:** low in time, but it discards the German evidence that DEC-0009 relies on, and it leaves the German WER finding with no
  basis.
- **Effect on comparability:** partial. The per-run sherpa output reports only a run total (`Elapsed seconds`, RTF over the run),
  not per-clip times (`docs/benchmarks/speech-spike-2026-12-01-sherpa/results.md`, "Timing"). So an RTF over a subset cannot be
  computed from the existing sherpa runs at all. Candle's per-clip lines do allow it, but a subset would not match the sherpa rows.
  Only the English subset would stay comparable, and only for candle.
- **Verdict:** not a standalone option. It is only useful as a fallback inside Option 1 or 2, and only if the German set is
  re-sourced.

### Option 4 (for the record, not recommended): Keep the restored clips and the old figures in one table
- Mixes two clip sets under one baseline label. Rejected: it breaks STORY-0269 criterion 5 and the comparison in DEC-0009.

## Decision

**Accepted 2026-12-02 as recommended: re-fetch the exact recorded FLEURS revision and verify the hashes first (option 1); if they still differ, keep the new clips as a second baseline and re-measure every runtime in one batch (option 2). The matching-subset option alone is rejected.

### Recommendation (for the owner to accept or reject)
1. **First, Option 1, time-boxed.** Re-fetch the six clips at the recorded revision, using the Hub's own per-language archive, and
   compare the hashes. Write the download URL, archive hash and extraction command into a new `clips-provenance.md` next to the
   results file before any measurement. If all six match, the existing figures stay the baseline and STORY-0269 runs in the
   single batch it specifies.
2. **If the hashes still mismatch, Option 2.** Accept the restored clips as the new set, label the old figures "baseline 1" and
   the new batch "baseline 2", and never mix them in a table. Re-measure the Whisper rows in the same batch as Parakeet.
3. **Do not use Option 3 as the decision.** Use it only to report what the subset shows, and not as the basis for the German
   figure.

Reasons:
- Option 1 is the only route that keeps every figure already cited (DEC-0009, STORY-0262, the report) comparable. Its cost is
  low, and its failure is informative.
- Option 2 is expensive on this machine (load 16 to 38 during this session), and it is the fallback, not the first choice.
- Option 3 would remove the German evidence on which DEC-0009's German WER condition rests, so it is the worst choice for the
  question the ADR needs answered.

## Consequences

- **STORY-0262** (in progress): its criteria are marked done, and its Open Questions cite the quiet-batch figures. Under Option 2,
  those figures are labelled baseline 1, and the story's status and the go or no-go in DEC-0009 need the owner's word. This
  proposal does not change the issue file.
- **STORY-0269** (backlog): criteria 2 to 6 (RTF, peak RSS, WER, the shared table, the go or no-go) all depend on the clip set.
  Under Option 1 the story runs as written. Under Option 2 its table must be a new baseline, and its criterion 5 ("the same table
  as the sherpa-onnx Whisper small and candle rows") can only be met in the new batch.
- **STORY-0271** (ADR, speech runtime): depends on STORY-0269. Any ADR figure must name its baseline.
- **EPIC-083:** follow-ups 2 (Parakeet) and 4 (ADR) wait on this decision. Follow-up 3 (Kokoro, STORY-0270) is not checked here:
  whether it uses the same clips is unverified.
- **DEC-0009** (accepted 2026-12-01): its German WER finding (sherpa 5.1% against candle 1.7%, one clip) and its "a larger German
  clip set" condition depend on the clips. If Option 2 applies, DEC-0009 needs a revision note; this proposal does not supersede it.
- **Figures affected:** candle RTF 1.97 (German), 2.02 (English); sherpa-onnx RTF 0.97, 0.96; peak RSS 1.91 GB and 1.75 to 1.86 GB;
  WER 1.7%, 5.1%, 13.0%; the Parakeet row (not measured); the report's section 3.2 and table at line 129 to 132.
- **Process gap to fix in any option:** the clip restore method is not in the repository. Record the URLs, archive hashes and the
  extraction command in `docs/benchmarks/speech-spike-2026-11-30/` so a future restore can be checked.
- **Licence:** the CC-BY-4.0 attribution for FLEURS is not yet checked for a shipped build (as DEC-0009 notes); this proposal does
  not change that.
- No audio or model file is added to git by this proposal.
