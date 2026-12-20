# DEC-0018 open values: per-page budget and sample set (decision by analysis)

Date: 2026-12-20. Status: research, recommends decisions for the coordinator to record. Item: STORY-0263.
Agent: AGT-227. Nothing was built, compiled, tested or measured (DEC-0087). No model was downloaded.

Reads: `docs/agents/CONTRACT.md` sections 9 and 10; `docs/rules/agents.md`; `docs/rules/documentation.md` (Decisions);
`CLAUDE.md`; DEC-0018, DEC-0090, DEC-0096; DEC-0006 and DEC-0087 (for the budget rule); `docs/research/handwriting-options.md`
section 6; STORY-0263 and STORY-0267.

Input gap: `docs/research/handwriting-measurement-plan.md` (AGT-219) is **not on main or in this worktree**. It exists only as
commit `b629e3ef` on branch `research/dec-0018-measurement` (`git show b629e3ef:docs/research/handwriting-measurement-plan.md`).
It was read from there. Its sources (arXiv 2109.10282 Table 4, the two `preprocessor_config.json` files, the German model card)
were not re-opened here; the figures are taken from its section 10 as stated.

## 1. Two corrections that change the inputs

1. **The budget is a reference-machine figure, not a development-machine figure.** DEC-0096 makes the owner's local machine the
   reference machine. ADR 0014 names it `homebox-ref` (Intel Core i5-10210U, 8 logical CPUs,
   `docs/benchmarks/reference-1.0.0/machine.txt`). The plan's "development machine" label was written before DEC-0096 and is
   superseded. No number in this note has been measured on that machine.
2. **DEC-0018 has no per-page number.** AGT-209's "3 s per page, a placeholder from DEC-0018" has no source (the plan's section 1
   says the same). The budget therefore has to be decided now, by a stated rule.

## 2. Decision 1: the per-page recognition budget

**Decision: 60 s wall clock per 20-line page on the reference machine (homebox-ref, `DEC-0096`), for a 20-line page conversion
run in the background with a percent-done indicator and a cancel control. Measured as the median of three runs with
`docs/guides/BENCHMARKING.md`, for the whole page (segmentation, rendering and recognition), with thread count, CPU model and
rustc version recorded. Labelled "reference machine, unmeasured" until the first run exists.**

Rule used (stated, not sourced to a figure):

- DEC-0006 says a budget is a UX threshold, set by reasoning, and is not raised to fit a measured number. So the number comes from
  the user's wait, not from what the machine does.
- Nielsen's response-time limits (1 s, 10 s, 0.1 s; [nngroup response times](https://www.nngroup.com/alertbox/response-times.html),
  [three limits video](https://www.nngroup.com/videos/3-response-time-limits-interaction-design/)) give 10 s as the limit for keeping
  attention on a task. Beyond that, guidance says a percent-done indicator and an interrupt are needed
  ([summary of progress-indicator guidance](https://www.nngroup.com/topic/response-time/)). The page conversion is a deliberate
  action the user starts and watches, so it sits in the progress-indicator band, not the foreground band.
- The 60 s ceiling is a convention I chose: six times the 10 s attention limit, i.e. one minute, which is about the point at which a
  person stops watching a progress bar and switches task. **No source gives 60 s.** Secondary sources are not agreed on the upper
  limit; one author argues it is nearer 5 s ([same summary](https://www.nngroup.com/topic/response-time/)). That is a reason to keep
  the budget a single, visible number that the owner can change by decision.

Why not 30 s (the AGT-219 proposal): it rests on "about 1.5 s per line", which is also unsourced. Neither 30 s nor 60 s is
grounded in a measurement; the choice between them is a convention. 60 s is chosen because it is the value the rule above gives,
and the plan's 30 s does not follow from that rule.

**Expected outcome (arithmetic, not measured):** the German large model's encoder alone is about 346 GFLOP per line (ViT-large,
about 0.3 B parameters in the encoder, 577 tokens at 16 px patches on 384 x 384, using 2 x params x tokens). At an assumed
50 to 150 GFLOP/s for fp32 on the i5-10210U, that is 46 to 138 s per 20-line page for the encoder, before decoding. **The 60 s
budget is therefore likely to be missed.** That is the expected result, not a reason to move the number. The consequence is set
by DEC-0090: a model that misses the budget on the reference machine falls back to manual entry (DEC-0049 option 7). The owner
should expect the first run to decide that fallback.

What would change it:
- A measured per-page time on homebox-ref, repeated three times with the benchmark rules. If it is under 60 s, the budget is met
  and the rule stands. If it is over, the outcome is the DEC-0090 fallback, and the owner chooses whether to change the budget by a
  new decision (not by moving the number silently).
- A smaller German model. The German fine-tune is the only German option (DEC-0090). A smaller or quantised variant would need its
  own accuracy measurement.
- Changing the UX rule (the owner's view on whether a background page job is acceptable at all).

## 3. Decision 2: the sample set

**Decision: 6 writers per language (the owner plus 5 others), one page per writer per language, about 10 lines each, each writer
copying the same owner-written reference text for that language. Primary input is pen strokes recorded through the sidecar
format on a pen-capable device. Paper scans are a secondary cross-check with no gate. Mouse strokes do not count toward the gate.
Writers mix print and cursive, and the manifest records each writer's style and hand.**

This replaces DEC-0018's 4 writers x 1 page (S4) and the plan's 4 writers x 2 pages (section 7, option C). Reasons:

- **Writers, not pages, set the precision.** The uncertainty of the pooled CER is mostly between-writer. With an assumed
  between-writer SD of 3 points and a within-writer SD of 1.5 points per page (both assumptions, illustrative, not sourced), the
  pooled 95 % interval for the CER is:

  | Writers | Pages per writer | Total pages | Half-width (95 %) |
  |---|---|---|---|
  | 4 | 1 | 4 | +/- 3.3 points |
  | 4 | 2 | 8 | +/- 3.1 points |
  | 6 | 1 | 6 | +/- 2.7 points |
  | 8 | 1 | 8 | +/- 2.3 points |

  Two pages per writer barely narrows the interval (3.3 to 3.1), because the extra page only removes within-writer noise. Each
  extra writer narrows it more. So 6 x 1 is better than 4 x 2 on precision and needs fewer pages (6 against 8). That makes the
  plan's option C the weaker choice, not the stronger one.
- **Effort.** 6 x 1 costs 6 pages per language (12 in total). It needs two more people than DEC-0018 and fewer pages than
  4 x 2.
- **Fallback.** If only four writers can be found, use 4 x 2 and state that the interval is about +/- 3 points. The owner then
  knows a result within about 3 points of the 8 % bar is not decisive.
- **Input path.** STORY-0267 converts strokes, so only stroke input tests the product path. Paper scans show whether the model reads
  handwriting at all, but they do not test the sidecar input or the rasterisation of section 3 of the plan. Mouse strokes are
  excluded from the gate because pointer input differs from pen input in ways the recogniser sees. If no pen device is available,
  the gate waits. It is not replaced by a weaker input.
- **Personal data.** Raw handwriting, consent notes and the pseudonym key stay out of git. The repository gets only the manifest
  (pseudonym, style, pointer type, date, character count, SHA-256 of each raw file) and the owner-written reference texts. This matches
  DEC-0018 and the plan's section 7e. Where a writer's consent is needed, the manifest records only "consent on file, date", not the
  note itself.

**Storage layout (decided):**

- In git: `docs/benchmarks/handwriting-spike-<date>/manifest.toml` (or `.md`), and `reference/de.txt`, `reference/en.txt`
  (owner-written, neutral, no names or places). Pseudonyms W1 to W6 per language.
- Outside git: `~/.cache/studyfrog-handwriting-samples/` (owner-only permissions), holding the stroke files, paper scans and consent
  notes. The owner keeps the pseudonym-to-person key there and nowhere else. The owner checks the manifest hashes before each run.
- Not used as the gate: the CVL German and English texts (CC BY-NC 3.0, DEC-0018 S2). They may be run once on the owner's machine
  as an external cross-check and reported, but their files are not committed.

## 4. The error bar: kept at 8 % CER

**Decision: keep DEC-0018's bar, CER at most 8 % (pooled per language, case and punctuation kept), and WER at most 20 %.**

Reason for keeping it: the analysis gives no reason to change it. The only sourced recogniser figure is the IAM CER of 3.42 % for the
base model and 2.89 % for the large model (TrOCR paper, Table 4, per the plan). The German model card reports CER 4.1 % and WER 17.5 %
on a test split that is not named (the plan's section 10). Both are below 8 %, and a handwritten own-hand sample is expected to be
harder, which is the reason DEC-0018 used a factor of two to two and a half. The interval in section 3 (about +/- 2.7 to 3.3 points)
is wide, which is a reason to read borderline results carefully, not a reason to move the bar.

Two things the owner should know, not change here: the WER bar of 20 % rests on a ratio (WER about 2 to 3 times CER) that the plan
says is unsourced; and the optional per-writer 12 % ceiling (plan section 6, option B) is not adopted here.

## 5. What this decision does not settle

- Pen versus touch hardware (DEC-0007, open). The gate needs a pen-capable device. If none exists, STORY-0263 criterion 2 stays
  open.
- Whether a page-long background job is acceptable at all (plan section 5, owner decides).
- Licence, pinned revision and SHA-256 of the German model (DEC-0090; `handwriting-options.md` section 6, questions 1 to 3).
- Line spacing and pen radius (plan sections 2 and 3). These are proposals and are not decided here.

## 6. Recording

- The coordinator should record decision 1 (budget, with the DEC-0006 rule), decision 2 (sample set, superseding DEC-0018's S4 in
  this one respect), and the statement that the 8 % bar is kept. A DEC record is the coordinator's job; this agent does not write one.
- If the owner accepts the 60 s budget, DEC-0090's placeholder reference is replaced, and STORY-0267 criterion 7 can be checked against
  it once a measurement exists.

## 7. Sources

- DEC-0018, DEC-0090, DEC-0096 (this repository, `docs/decisions/`).
- DEC-0006 (`docs/decisions/DEC-0006-benchmark-budgets-and-regression-floors.md`): budget = UX threshold, not raised to fit a number.
- DEC-0087 (`docs/decisions/DEC-0087-deploy-agents-implement-first-build-once-at-the-end.md`): no build by this agent.
- ADR 0014 and `docs/benchmarks/reference-1.0.0/machine.txt`: `homebox-ref` as the reference machine.
- `docs/guides/BENCHMARKING.md`: measurement protocol and existing UX budgets.
- `docs/research/handwriting-options.md` section 6 (owner questions 1 to 9).
- `docs/research/handwriting-measurement-plan.md` at commit `b629e3ef` (branch `research/dec-0018-measurement`), sections 1 to 10.
- STORY-0263 and STORY-0267 (`docs/planning/issues/stories/`).
- Nielsen Norman Group, response time limits: https://www.nngroup.com/alertbox/response-times.html and
  https://www.nngroup.com/topic/response-time/ (summary of progress-indicator guidance and the upper-limit caveat).
- TrOCR paper, Table 4 (IAM CER), and `fhswf/TrOCR_german_handwritten` model card: as cited in the plan, section 10. Not re-opened here.
- Arithmetic in sections 2 and 3 is this agent's, with its assumptions stated in the text. It is not a measurement.
