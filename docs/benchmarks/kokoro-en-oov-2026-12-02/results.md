# Kokoro English lexicon: out-of-vocabulary share of card-like text (STORY-0272, DEC-0016)

Date: 2026-12-02. Decision: DEC-0016 step 1 (measure before choosing). This record measures; it does not choose an option.

**Limit, stated first:** the text measured is a **proxy corpus**, not the owner's real cards. It is the StudyFrog
repository's own developer documentation and example files. It is technical English (issues, ADRs, specs, status notes),
not study-card prose. The shares below describe that proxy and must not be read as the share for real cards.

## 1. Lexicon and archive (verified)

- Archive: `kokoro-multi-lang-v1_0.tar.bz2` (sherpa-onnx TTS release `tts-models`), cached at
  `~/.cache/studyfrog-speech-spike/kokoro-en/kokoro-multi-lang-v1_0.tar.bz2`.
  SHA-256 `60703707bc05ccd48d60e1eb723f38b07d6e474795a0b6a588d7220400e0f7a4`. **Matches** the value recorded in
  `docs/benchmarks/kokoro-en-spike-2026-12-02/results.md`.
- Lexicon: `lexicon-us-en.txt` from that archive (the file the English examples pass). SHA-256
  `7daaab53a181be9885b853a8582bf1838186317e5dadacbcef9c426d6fa0da14`. **Matches** the recorded value. 178,401 lines,
  one entry per line: word, then phonemes. Words with apostrophes are present (for example `don't`, `can't`).
- The lexicon for British English (`lexicon-gb-en.txt`) was not measured.
- This measures **lexicon membership only**. It does not reproduce the runtime's `OOV word skipped` log; the runtime
  behaviour (which lexicon the app loads, and whether a miss is skipped or falls back) is still open per DEC-0016 step 2.

## 2. Method

1. Corpus: all `docs/**/*.md` (925 files), all `examples/**/*.md` (1 file), and `examples/scripts/glossary.txt`.
   Removed before tokenising: YAML front matter; fenced code blocks (``` and ~~~); inline code spans; URLs; HTML tags;
   link targets (`](...)`, the link text is kept). Curly apostrophes were mapped to `'`.
2. Tokens: lowercased runs of letters, with an internal apostrophe allowed (`owner's`). Digits and other punctuation
   split tokens. Tokens with non-ASCII letters (124 tokens, mostly German in the German spike notes) were **excluded**
   from all counts.
3. Membership: a token is OOV when its lowercase form is not the first field of any line in `lexicon-us-en.txt`.
   No stemming, no suffix rules, no added words.
4. Counts: distinct = distinct ASCII word forms; token = every occurrence.

## 3. Counts

| Measure | Value |
|---|---|
| ASCII word tokens | 313,803 |
| Distinct ASCII word forms | 9,384 |
| Distinct forms out of vocabulary | 2,388 (**25.45 %**) |
| Word tokens out of vocabulary | 25,696 (**8.19 %**) |
| Non-ASCII tokens excluded | 124 |
| OOV forms with an apostrophe | 254 |

Probe words from the DEC-0016 brief, with their occurrence in the proxy corpus:

| Word | In lexicon | Occurrences |
|---|---|---|
| opens | no | 180 |
| weekends | no | 3 |
| visitors | no | 3 |
| minutes | no | 91 |
| degrees | no | 1 |
| results | no | 89 |
| open | yes | 1,309 |

Note on coverage: the lexicon is not base-forms-only. About 29,176 entries end in `s`, so some plurals are present
(for example `abamps`). Coverage is partial: `dependency` is present, `dependencies` is not; `report` is present,
`reports` is not; `question` is present, `questions` is not. Inflection gaps are therefore word-specific, not systematic.

## 4. Top 30 OOV word forms by token frequency (proxy corpus)

| # | Word | Tokens |
|---|---|---|
| 1 | questions | 1,030 |
| 2 | dependencies | 773 |
| 3 | studyfrog | 662 |
| 4 | pdf | 660 |
| 5 | ms | 412 |
| 6 | ui | 382 |
| 7 | reports | 340 |
| 8 | adr | 299 |
| 9 | fsrs | 266 |
| 10 | md | 223 |
| 11 | reviews | 223 |
| 12 | onnx | 183 |
| 13 | opens | 180 |
| 14 | csv | 161 |
| 15 | json | 161 |
| 16 | owner's | 159 |
| 17 | verified | 158 |
| 18 | stack's | 149 |
| 19 | pt | 147 |
| 20 | events | 142 |
| 21 | mcp | 139 |
| 22 | achievements | 134 |
| 23 | api | 133 |
| 24 | et | 133 |
| 25 | statuses | 132 |
| 26 | selected | 129 |
| 27 | item's | 126 |
| 28 | pdfs | 118 |
| 29 | entries | 117 |
| 30 | png | 116 |

Of the top 30, 15 are acronyms, file types or project names (studyfrog, pdf, ms, ui, adr, fsrs, md, onnx, csv,
json, pt, mcp, api, et, png). These are not English prose and would be read or spelled differently by any voice. The
inflected English forms in the list (questions, dependencies, reports, reviews, opens, verified, events, achievements,
statuses, selected, entries) are the case that matters for read-aloud.

## 5. Reading for DEC-0016

- On this proxy, roughly one word token in twelve is OOV, and about one distinct word in four. Most of the OOV tokens
  are plurals, third-person verbs and past tenses, plus acronyms.
- The reported inflection problem is real in this lexicon: `opens`, `minutes`, `results`, `weekends`, `visitors` and
  `degrees` are all absent.
- Whether a card is read with gaps depends on the card text, which was not measured. A per-card OOV share on the owner's
  vault would decide between Option D and Option A. That sample is the next step, and it needs the owner's cards or a
  fixture of card text.

## 6. Limits

- Proxy corpus: developer documentation, not study cards. Share of technical terms and acronyms is high; card text
  may differ in both directions.
- Lexicon membership only. Not a runtime run; the runtime's skip log was not reproduced.
- `lexicon-us-en.txt` only; the GB lexicon was not counted.
- Tokenisation is simple (ASCII letters and internal apostrophes). Hyphenated words split into parts. Numbers, symbols
  and non-ASCII words are not counted.
- No listening check. This record says nothing about audible quality.
- The owner's real cards were not sampled. The sample size for card text is therefore zero here.
