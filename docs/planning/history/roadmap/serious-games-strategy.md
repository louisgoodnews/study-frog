# Serious Games Implementation Strategy & Phased Roadmap

Production-planning roadmap and architectural contract for StudyFrog (Requirement R2), translating the [Serious Games Literature Survey](../../../research/serious-games.md) into concrete engineering increments grounded in [ROADMAP](ROADMAP.md), [DESIGN_PRINCIPLES](../../../DESIGN_PRINCIPLES.md), [ui-calm](../../../specs/ui-calm.md), [ui-colour-and-type](../../../specs/ui-colour-and-type.md), [appearance](../../../specs/appearance.md), [learning-science](../../../research/learning-science.md), [familiarity-and-fsrs](../../../research/familiarity-and-fsrs.md), and [learn-mode-proposal](../../../research/learn-mode-proposal.md).

---

## 1. Scope & Executive Summary

### 1.1 Strategic Thesis
Empirical meta-analyses and game-based learning frameworks ([serious-games](../../../research/serious-games.md)) demonstrate that isolated point, badge, and leaderboard overlays skew toward extrinsic motivation and risk overjustification backfire (`SG-DEF-02`, `SG-RISK-01`), whereas **complete, intrinsically integrated serious games** excel at fostering intrinsic motivation (`SG-DEF-02`, `SG-MECH-01`) and deliver small-to-moderate cognitive and retention gains (`SG-EMP-02`–`SG-EMP-06`) **only when three structural conditions hold**:

1. **Intrinsic Mechanic Integration (`SG-MECH-01`):** Retrieval, discrimination, and conceptual explanation are the core game move—not quiz gates bolted onto unrelated entertainment ("chocolate-covered broccoli").
2. **SRS Alignment & Stealth Telemetry (`SG-MECH-02`, `SG-MECH-05`, `SG-RISK-03`):** Game loops prioritize due and low-familiarity items (`DueFirst` / `LeastFamiliar`) rather than incentivizing learners to farm already-mastered items for easy points.
3. **Learner Agency, Calm Presentation & Structured Debriefing (`SG-EMP-01`, `SG-FW-02`, `SG-FW-05`, `SG-MECH-03`, `SG-MECH-04`, `SG-RISK-02`):** Learners control scope, pacing, and remediation; active recall stays uncluttered under [ui-calm](../../../specs/ui-calm.md); and every round closes with a structured debrief turning tacit errors into explicit follow-up recall.

### 1.2 Strategic Position in StudyFrog
StudyFrog already possesses strong spaced-repetition foundations (`studyfrog-srs`), distraction-free rehearsal (`studyfrog-rehearsal`), analytics (`studyfrog-report`), rule-based milestones (`studyfrog-achieve`), and additive custom-mode storage (`V31` `learn_run` / `learn_step`). Rather than adding a parallel gamification engine or mutating core SQLite schemas prematurely, this strategy sequences serious-games work into **four gated phases**:

- **Phase 1 (M3 Increment 1 — Immediately Executable):** Upgrade Match Mode into a closed-loop serious game (`Play -> Stealth Confusion Capture -> Mastery-First Debrief -> 1-Click Targeted Drill`), enforcing `DueFirst` defaults and anti-farming nudges with zero SQLite migrations.
- **Phase 2 (`EPIC-080` & `EPIC-079`):** Separate scaffolded Initial Learning (`Encode`) from unassisted Active Recall via learner-controlled retrieval gates, and expand the SRS-coupled game repertoire (`Survival`, `Sequence`, `Quiz Grid`) with `Uid`-preserving telemetry.
- **Phase 3 (`EPIC-081` & `STORY-0255`):** Introduce a calm, non-punitive vector companion frog (`palette_of(ui)` skins, no missing-glyph emoji) and `reduced_motion`-safe post-run milestone reveals.
- **Phase 4 (`SG-RISK-04` Validation Gate):** Run controlled delayed-retention evaluations over `learn_run` / `learn_step` washout cohorts before permitting any serious-game mode to write directly to FSRS `mem_state` / `review`.

---

## 2. Baseline Inventory & Architectural Constraints

### 2.1 Verified Serious-Game-Adjacent Modules & Line-Count Ceilings
All modules below were verified against the workspace (`P6` hard ceiling: **250 LOC** per `.rs` file via `scripts/linecount.sh 250`).

| Crate | Verified File | Current LOC | Headroom to 250 | Key Verified Symbols & Current Role |
|---|---|---|---|---|
| `studyfrog-core` | `crates/studyfrog-core/src/run.rs` | `90` | `160` | `RunMode` (`Flip`, `Answer`, `Exam`), `RunState`, `Run`, `run_mode_name`, `run_mode_from_name` |
| `studyfrog-core` | `crates/studyfrog-core/src/plan.rs` | `172` | `78` | `ItemKind`, `Order` (`Due`, `Sequential`, `HardestFirst`, `EasiestFirst`, `StalestFirst`, `LowestRetrievability`, `LeastFamiliar`), `StateFilter`, `ItemFilter`, `ScheduleEffect`, `RunPlan` |
| `studyfrog-core` | `crates/studyfrog-core/src/event.rs` | `168` | `82` | `Difficulty`, `EventKind`, `RunEvent`, `LatencyKind`, `Latency` |
| `studyfrog-core` | `crates/studyfrog-core/src/achievement.rs` | `134` | `116` | `AchievementScope`, `Metric` (`RunsFinished`, `ItemsRated`, `EasyRatings`, `ItemsLearned`, `ItemsMastered`, `StreakDays`), `Rule`, `Stats`, `MASTERED_DAYS = 21.0` |
| `studyfrog-srs` | `crates/studyfrog-srs/src/fsrs.rs` | `48` | `202` | `initial_state`, `retrievability`, `next_state`, `interval_exact`, `interval_days` |
| `studyfrog-srs` | `crates/studyfrog-srs/src/familiarity.rs` | `77` | `173` | `FactorParams`, `factor_params_default`, `expected_familiarity`, `familiarity_factor`, `interval_days_with`, `before_deadline` |
| `studyfrog-srs` | `crates/studyfrog-srs/src/priority_slice.rs` | `101` | `149` | `PriorityWeights`, `default_priority_weights`, `calculate_effective_priority`, `rank_by_priority`, `slice_by_budget` |
| `studyfrog-rehearsal` | `crates/studyfrog-rehearsal/src/lib.rs` | `41` | `209` | Exports `match_mode`, `memory`, `step`, `session`, `learn_graph`, `learn_interp`, `case_study`, `formula_trace` |
| `studyfrog-rehearsal` | `crates/studyfrog-rehearsal/src/match_mode.rs` | `245` | **`5`** | `TileKind`, `TileStatus`, `MatchTile`, `MatchModeSession`, `MatchOutcome`, `match_session_new`, `update_match_timer`, `select_tile`, `compute_match_score`, `format_match_time` |
| `studyfrog-rehearsal` | `crates/studyfrog-rehearsal/src/memory.rs` | `166` | `84` | `MemorySession`, `MemoryOutcome`, `FlipError`, `new_memory_session`, `flip_tile`, `tick_memory_timer` |
| `studyfrog-rehearsal` | `crates/studyfrog-rehearsal/src/memory_deck.rs` | `79` | `171` | `TileRole`, `FlipState`, `MemoryTile`, `shuffle_seeded`, `build_tiles` |
| `studyfrog-rehearsal` | `crates/studyfrog-rehearsal/src/memory_summary.rs` | `130` | `120` | `MemoryTimer`, `DangerLevel`, `VictorySummary`, `hud_clock_ms`, `danger_level`, `victory_summary`, `defeat_message` |
| `studyfrog-rehearsal` | `crates/studyfrog-rehearsal/src/step.rs` | `244` | **`6`** | `step` (`Idle -> Running <-> Paused -> Finished | Aborted`) |
| `studyfrog-rehearsal` | `crates/studyfrog-rehearsal/src/session.rs` | `76` | `174` | `ItemPhase`, `Session`, `session_new`, `current_item` |
| `studyfrog-rehearsal` | `crates/studyfrog-rehearsal/src/learn_graph.rs` | `204` | `46` | `NodeKind` (`Start`, `Present`, `Recall`, `Rate`, `Schedule`, `Log`, `Branch`, `Stop`), `Node`, `Edge`, `LearnGraph`, `check` |
| `studyfrog-rehearsal` | `crates/studyfrog-rehearsal/src/learn_interp.rs` | `114` | `136` | `Visit`, `End` (`AtRate`, `Stopped`, `CapReached`, `Stuck`), `Walk`, `walk` |
| `studyfrog-rehearsal` | `crates/studyfrog-rehearsal/src/case_study.rs` | `95` | `155` | `CaseStudyItem`, `validate_case_study`, `choice_is_correct` |
| `studyfrog-rehearsal` | `crates/studyfrog-rehearsal/src/formula_trace.rs` | `176` | `74` | `StepOp`, `TraceStep`, `Mistake`, `Diagnosis`, `Verdict`, `se_trace`, `diagnose_se`, `verdict` |
| `studyfrog-report` | `crates/studyfrog-report/src/confusion.rs` | `178` | `72` | `PairInput`, `PairRules`, `ConfusionPair`, `token_set`, `tag_set`, `jaccard`, `co_lapses`, `confusion_pairs` |
| `studyfrog-report` | `crates/studyfrog-report/src/leech.rs` | `165` | `85` | `LeechInput`, `LeechRules`, `LeechReason`, `LeechItem`, `find_leeches` |
| `studyfrog-report` | `crates/studyfrog-report/src/calibration.rs` | `184` | `66` | `review_accuracy`, `calibration_report` (`CalibrationBias`, `CalibrationReport`) |
| `studyfrog-achieve` | `crates/studyfrog-achieve/src/defaults.rs` | `221` | `29` | `default_rules` (32 built-in tiers across Streak, Runs, Rated, Easy, Mastered, Stack scopes) |
| `studyfrog-achieve` | `crates/studyfrog-achieve/src/evaluate.rs` | `74` | `176` | `Unlock`, `Progress`, `reached`, `progress`, `new_unlocks` |
| `studyfrog-achieve` | `crates/studyfrog-achieve/src/stats.rs` | `89` | `161` | `Fact`, `Mastered`, `streak_days`, `compute_stats` |
| `studyfrog-store` | `crates/studyfrog-store/src/schema.rs` | `187` | `63` | `MIGRATIONS` up to `V35` (`"exam scheduler plans"`); `V1` `run` table |
| `studyfrog-store` | `crates/studyfrog-store/src/schema_exam.rs` | `40` | `210` | `V25` rebuilt `run` table (`mode IN ('flip', 'answer', 'exam')`) |
| `studyfrog-store` | `crates/studyfrog-store/src/schema_learn.rs` | `28` | `222` | `V31` additive `learn_run` and `learn_step` tables (`schedule_effect IN ('practice_only')`) |
| `studyfrog-store` | `crates/studyfrog-store/src/learn.rs` | — | — | `BUILTIN_RUNS` SQL exclusion filter (`uid NOT IN (SELECT run_uid FROM learn_run)`) |
| `studyfrog-service` | `crates/studyfrog-service/src/match_pairs.rs` | `244` | **`6`** | `MatchFilter` (`All`, `DueFirst`, `LeastFamiliar`), `MatchPairRequest`, `MatchPairPool`, `strip_markdown`, `load_match_pairs`, `sample_match_round` |
| `studyfrog-service` | `crates/studyfrog-service/src/drill.rs` | `51` | `199` | `start_drill(session, items: &[Uid], mode: RunMode, (now, day), ids)` (`requeue_again: true`, `PracticeOnly`) |
| `studyfrog-service` | `crates/studyfrog-service/src/achievements.rs` | `171` | `79` | `Entry`, `AchievementReport`, `check_achievements` |
| `studyfrog-service` | `crates/studyfrog-service/src/learn_run.rs` | `153` | `97` | `VISIT_CAP = 3`, `start`, `record_rating` |
| `studyfrog-ui` | `crates/studyfrog-ui/src/lib.rs` | `250` | **`0`** | Top-level module declarations; **zero lines headroom** under `P6` |
| `studyfrog-ui` | `crates/studyfrog-ui/src/match_ui.rs` | `246` | **`4`** | `MatchEffect`, `MatchUiState`, `MatchMsg`, `default_match_pairs`, `new_match_ui`, `request_load`, `handle_select_tile`, `handle_restart`, `update` |
| `studyfrog-ui` | `crates/studyfrog-ui/src/exec.rs` | `195` | `55` | `Effect::Match(e) => run_match(w, e, now_ns)` |
| `studyfrog-ui` | `crates/studyfrog-ui/src/reports.rs` | `70` | `180` | `drill(state, items: Vec<Uid>)` -> `Screen::Rehearse` + `LibraryEffect::Drill` |
| `studyfrog-ui` | `crates/studyfrog-ui/src/diary_prompt.rs` | `185` | `65` | `RunDiaryPrompt`, `prompt_new`, `update_rating/note/skip/submit/expand` |
| `studyfrog-ui` | `crates/studyfrog-ui/src/view/mod.rs` | `247` | **`3`** | View module declarations (`match_controls`, `match_grid`, `match_victory`) |
| `studyfrog-ui` | `crates/studyfrog-ui/src/view/match_victory.rs` | `88` | `162` | `draw(session, high_score, ui, out, p)` |
| `studyfrog-ui` | `crates/studyfrog-ui/src/view/match_controls.rs` | `226` | `24` | `draw_controls`, `draw_hud`, `draw_empty_state` |
| `studyfrog-ui` | `crates/studyfrog-ui/src/view/match_grid.rs` | `218` | `32` | `draw(state, ui, out)` calling `match_victory::draw` |
| `studyfrog-ui` | `crates/studyfrog-ui/src/view/summary.rs` | `209` | `41` | Post-run summary for `Flip`/`Answer`/`Exam` runs |
| `studyfrog-ui` | `crates/studyfrog-ui/src/view/navbar_logo.rs` | `79` | `171` | `frog(ui)` vector-drawn *Breviceps macrops* mascot |

### 2.2 Storage, Dependency & Quality Boundaries
1. **Dependency DAG (`scripts/check-deps.sh` & `P8`):**
   - `core` -> `""`
   - `srs` -> `core`
   - `rehearsal` -> `core srs`
   - `report` -> `core srs`
   - `achieve` -> `core`
   - `store` -> `core md config calendar board`
   - `service` -> `core md config calendar board store srs rehearsal slm achieve report ext agent pdf script log debug`
   - `ui` -> `core md config graph store srs rehearsal slm report achieve board calendar service ext agent pdf script log debug`
   - `app` -> `ui slm candle ext agent net`
   - Domain crates (`rehearsal`, `srs`, `report`, `achieve`) **never** depend on `ui` or `store`.
2. **Code-Style & Safety Invariants (`P1`–`P10`):**
   - `P1` (`scripts/check-impls.sh`): Zero inherent `impl` blocks workspace-wide; structs are plain data and behavior lives in pure free functions.
   - `P2` (`clippy.toml` disallowed methods): `std::env::set_var`, `std::process::exit`, and `std::thread::sleep` are forbidden; time (`Clock`/`UnixMs`), randomness (`seed`), and I/O are passed in explicitly.
   - `P4` (`clippy.toml`): Nesting depth `< 3`, `cognitive-complexity-threshold = 15`, `too-many-arguments-threshold = 6`.
   - `P6` (`scripts/linecount.sh 250`): Hard **250 LOC** limit per `.rs` file. Because `studyfrog-ui/src/lib.rs` (250), `view/mod.rs` (247), `match_ui.rs` (246), `match_mode.rs` (245), `match_pairs.rs` (244), and `step.rs` (244) sit at or near the ceiling, new features must split into sibling/directory modules rather than expanding tight files.
   - `P9`: `unsafe_code = "forbid"` workspace-wide.
3. **Calm-UI, Theme & Font Constraints ([ui-calm](../../../specs/ui-calm.md), [ui-colour-and-type](../../../specs/ui-colour-and-type.md), [appearance](../../../specs/appearance.md), [TESTING](../../../contributing/TESTING.md)):**
   - **Max 1 primary button:** Every screen/view renders at most one accent-filled `kit::primary_button`.
   - **Spacing & surfaces:** `20 px` side / `14 px` top margins, `4 / 8 / 16 / 24` rhythm, `kit::group` grouping, no card outlines (`high_contrast` excluded), one-sentence + one-action empty states.
   - **Theme & typography:** All colors resolve through `palette_of(ui)` (zero hardcoded RGB literals in new code, verified by `tests/no_hardcoded_colours.rs`); all text sizes resolve through `typo::Tier`.
   - **Zen & reduced motion:** `zen_in_runs` suppresses chrome during retrieval; `Appearance::reduced_motion` zeroes animations and requires static, `egui_kittest`-bounded reveals.
   - **Zero emoji:** Bundled `egui` fonts contain no emoji glyphs and `egui` panics on missing glyphs ([TESTING](../../../contributing/TESTING.md)); all icons and companion graphics must be drawn via vector shapes (`egui::Painter`).
4. **SQLite `V35` & `learn_run` Isolation ([learn-mode-proposal](../../../research/learn-mode-proposal.md)):**
   - `run.mode` in `schema_exam.rs` (`V25`) enforces `CHECK (mode IN ('flip', 'answer', 'exam'))`, and `run_mode_from_name` (`core/src/run.rs`) errors on any other string. Adding a new `run.mode` requires rebuilding the `run` table and breaks older builds.
   - Migration `V31` (`schema_learn.rs`) has **already shipped** the proposal's additive `learn_run` and `learn_step` side tables (`schedule_effect CHECK (schedule_effect IN ('practice_only'))`), paired with `BUILTIN_RUNS` filtering (`learn.rs`) and `VISIT_CAP = 3` (`learn_interp.rs`, `learn_run.rs`). New game or encoding experiments must use pure practice state machines, `start_drill`, or `learn_run` (`practice_only`) rather than altering `run.mode` or polluting FSRS `review` / `mem_state` tables.

---

## 3. Research-to-Codebase Traceability Matrix (`SG-*`)

Every finding ID from [serious-games](../../../research/serious-games.md) is mapped below, preserving its exact `[v]`/`[u]` verification status.

| Finding ID | Literature Finding & Verification | Mapped StudyFrog Crates & Symbols | Current Codebase Gap | Target Phase & Backlog |
|---|---|---|---|---|
| `SG-DEF-01` | Serious games have explicit educational purpose beyond amusement while staying engaging; mental contests for instruction. *Abt (1970) **[u]**; Zyda (2005) **[v]** (wording **[u]**); Michael & Chen (2005/2006) **[u]**.* | `rehearsal::{match_mode, memory, formula_trace, case_study}` | Game modes exist but lack explicit instructional debrief tying play back to learning goals | Phase 1 (`match_debrief`), Phase 2 (`EPIC-079`, `EPIC-080`) |
| `SG-DEF-02` | Serious games (complete systems) foster intrinsic motivation better than isolated extrinsic gamification overlays. *Sailer & Homner (2020) **[v]**; Ren et al. (2024) **[v]**; Dörner et al. (2016) meta **[v]** / content **[u]**.* | `rehearsal::{match_mode, memory}`, `achieve::{defaults, evaluate}`, `ui::view::match_victory` | Match victory card foregrounds raw `Score: X pts` / `High Score` like an extrinsic wrapper | Phase 1 (mastery-first debrief), Phase 2 (`EPIC-079`), Phase 3 (`EPIC-081`) |
| `SG-DEF-03` | 2D Taxonomy: Application Domains x Organizational Function (education/training). *Sawyer & Smith (2008) **[u]**.* | `core::plan::{ItemKind, RunPlan}`, `rehearsal::{case_study, formula_trace}` | Modes are undifferentiated by cognitive purpose (initial encoding vs. active recall vs. case analysis) | Phase 2 (`EPIC-080` + `EPIC-079`) |
| `SG-DEF-04` | Outcome taxonomy across knowledge, perceptual/cognitive, motor, behavioral, affective, and social outcomes; bespoke vs. COTS. *Connolly et al. (2012) meta **[v]** / counts **[u]**; Boyle et al. (2016) meta **[v]** / counts **[u]**.* | `report::{calibration, confusion, leech, retention_survival, latency}`, `achieve::stats` | `report` tracks rich outcomes for Flip/Answer/Exam, disconnected from Match/Memory mini-games | Phase 1 (`MatchDebrief`), Phase 4 (validation KPIs) |
| `SG-FW-01` | **MDA:** Mechanics -> Dynamics -> Aesthetics. *Hunicke et al. (2004) **[u]**.* | `rehearsal::{match_mode, memory_summary}`, `ui::view::{match_grid, match_victory}` | Penalty-timer + score formula drives speed-rushing dynamics instead of careful discrimination | Phase 1 (first-try accuracy & confusion-pair aesthetics) |
| `SG-FW-02` | **IPO Model:** Instructional content + game features -> Game Cycle (Judgments -> Behavior -> Feedback) -> **Debriefing** -> Learning Outcomes. *Garris et al. (2002) IPO & cycle **[v]** / 6 features **[u]**.* | `ui::view::{summary, run_diary_prompt, match_victory}`, `service::drill::start_drill` | Standard runs close with `summary.rs` + `diary_prompt.rs`; Match ends on a bare score card | **Phase 1** (`match_victory.rs` debrief + `DrillMissed`) |
| `SG-FW-03` | **4D Framework:** Context, Learner, Pedagogy, Representation. *de Freitas & Oliver (2006) meta **[v]** / 4 pillars **[u]**.* | `core::plan::{RunPlan, ItemFilter, StateFilter}`, `service::match_pairs::MatchFilter` | Setup filters scope and due state, but does not distinguish associative encoding vs. generative recall | Phase 2 (`EPIC-080` setup) |
| `SG-FW-04` | **Experiential Gaming Model:** Kolb cycle + Flow antecedents (clear goals, challenge-skill balance, feedback, control, playability). *Kiili (2005) meta **[v]** / model **[u]**.* | `srs::{familiarity, priority_slice}`, `rehearsal::{match_mode, memory_summary::DangerLevel}` | Adaptive difficulty and item sampling are not coupled to `familiarity` by default in Match (`All`) | **Phase 1** (`DueFirst` default), Phase 2 (`EPIC-079` `Survival`) |
| `SG-FW-05` | **SDT Need Satisfaction:** Competence (feedback/graphs), Relatedness (avatars/stories), **Autonomy** (surface elements failed to move autonomy). *Ryan et al. (2006) meta **[v]** / 4 studies **[u]**; Sailer et al. (2017) **[v]**.* | `core::plan::RunPlan`, `ui::view::match_controls`, `achieve::{defaults, evaluate}` | Game/encoding progressions risk fake choices or coercive locks if learner override is missing | Phase 1 (optional drill/filter), Phase 2 (no hard lockouts), Phase 3 (`EPIC-081`) |
| `SG-FW-06` | **LM-GM Model:** Maps Learning Mechanics onto Game Mechanics as verifiable Serious Game Mechanics (SGMs). *Arnab et al. (2015) **[v]**.* | `rehearsal::{learn_graph, learn_interp, match_debrief, formula_trace}` | No formal SGM contract links StudyFrog game modes to learning mechanics | **All Phases** (Section 5 SGM table) |
| `SG-FW-07` | **ATMSG:** Decomposes Gaming, Learning, and Instructional activity systems (`Actions -> Tools -> Goals`). *Carvalho et al. (2015) meta **[v]** / model **[u]**.* | `rehearsal::{learn_graph, match_debrief}`, `service::{drill, learn_run}` | Gaming tool (`match_mode`) is disconnected from instructional follow-up tool (`start_drill`) | **Phase 1** (`match_debrief` -> `start_drill`), Phase 2 (`learn_graph`) |
| `SG-FW-08` | **Six Facets Co-Design:** Objectives, Simulation, Interactions, Progression, Decorum, Conditions of Use. *Marne et al. (2012) meta **[v]** / 6 facets **[u]**.* | `docs/specs/*`, `ui::view::{kit, match_controls}`, `rehearsal::case_study` | New modes need explicit conditions-of-use and decorum constraints (`ui-calm.md`) | Phase 2 (`EPIC-079`, `EPIC-080`) |
| `SG-MECH-01` | **Intrinsic Integration:** Retrieval/domain judgment *is* the core game action; beats quiz wrappers (7x free-choice play). *Habgood & Ainsworth (2011) **[v]**.* | `rehearsal::{match_mode, memory, formula_trace}` | Match pairing is intrinsic recognition, but misses evaporate without diagnostic contrast or recall | **Phase 1** (`match_debrief` + `DrillMissed`), Phase 2 (`EPIC-080`) |
| `SG-MECH-02` | **Stealth & In-Process Assessment:** Continuous ECD-style telemetry without interrupting play. *Shute & Ventura (2013) **[v]**; Bellotti et al. (2013) **[v]**; Shute (2011) **[u]**.* | `rehearsal::{step, formula_trace}`, `report::{confusion, leech}` | `match_mode.rs` stores only scalar `mismatches: u32`, discarding which two pairs were confused | **Phase 1** (`MatchAttemptLog` + `step_with_log`) |
| `SG-MECH-03` | **Value-Added Cognitive Supports:** Modality, Personalization, Pretraining, Coaching, Self-Explanation. *Mayer (2019) **[v]**.* | `rehearsal::{formula_trace, case_study}`, `service::contrast`, `ui::view::contrast` | Unseen items enter timed/unscaffolded loops without Pretraining; Match omits corrective pair display | **Phase 1** (corrective pair debrief), Phase 2 (`EPIC-080` Encode) |
| `SG-MECH-04` | **Structured Debriefing:** Converts tacit gameplay actions into explicit schemas and transfer. *Crookall (2010) **[v]**; Garris et al. (2002) **[v]**.* | `ui::{diary_prompt, view::summary, view::match_victory}` | `match_victory.rs` shows score/streak/time with zero reflection on confused items | **Phase 1** (`match_victory.rs` confusion breakdown) |
| `SG-MECH-05` | **Spaced-Repetition Coupling:** Prevent easy-item replay via auxiliary SRS scheduling & explicit learning-gain tracking. *Schimanke et al. (2014, 2017) **[v]**; Westera (2019) **[v]**.* | `srs::{fsrs, familiarity, priority_slice}`, `service::{match_pairs, match_entries}` | `match_ui` defaults to `MatchFilter::All`, drops `Uid`s, and does not warn on mastered-only farming | **Phase 1** (`DueFirst` default, `match_entries`, `mastery_nudge`) |
| `SG-EMP-01` | Cognitive gain superiority holds under learner control; **computer-dictated sequences favored traditional teaching**. *Vogel et al. (2006) **[v]**.* | `core::plan::RunPlan`, `ui::match_ui`, `ui::setup` | Rigid progression gates (`EPIC-080` "boss lock") could break learner control if mandatory | Phase 1 (learner-initiated drill), Phase 2 (skip/override preserved) |
| `SG-EMP-02` | +20% self-efficacy, +11% declarative, +14% procedural, +9% retention; reverses vs. active controls; publication bias. *Sitzmann (2011) **[v]**.* | `service::drill`, `report::{retention_survival, backtest}` | Games treated as replacements for active recall underperform direct active-recall baseline | Phase 1 (`DrillMissed` supplementation), Phase 4 (active-control tests) |
| `SG-EMP-03` | Learning $d=0.29$, Retention $d=0.36$, **Motivation $d=0.26$ ($p>.05$, n.s.)**; stronger when supplemented & multi-session. *Wouters et al. (2013) **[v]**; Girard et al. (2013) **[v]**.* | `service::drill`, `srs::fsrs`, `ui::match_ui` | Multi-session SRS coupling + active-recall supplementation not yet wired into Match | **Phase 1** (`DueFirst` + `start_drill`), Phase 2–4 |
| `SG-EMP-04` | Media (`0.33`) matches value-added design (`0.34`). *Clark et al. (2016) **[v]** (CIs/mods); **[u]** ($g$ label).* | `rehearsal::match_debrief`, `ui::view::match_victory` | Scaffolding & corrective feedback matter as much as game wrappers | **Phase 1** (debrief scaffolding), Phase 2 (`EPIC-080`) |
| `SG-EMP-05` | Science/HE domain gains and cognitive vs. behavioral gap. *Riopel et al. (2019) **[v]** (`d` **[u]**); Lamb et al. (2018) meta **[v]** (vals **[u]**); Vlachopoulos & Makri (2017) **[v]**; Zhonggen (2019) **[v]**.* | `rehearsal::{case_study, formula_trace}`, `report::calibration` | Recognition speed in mini-games can mask weak free-recall transfer | Phase 1 (first-try vs. drill bridge), Phase 2 (`EPIC-080`) |
| `SG-EMP-06` | Cognitive $g=0.49$ stable under rigor; game fiction + coop/comp boost outcomes; SG > gamification on intrinsic motivation. *Sailer & Homner (2020) **[v]**; Bai et al. (2020) meta **[v]** (`g`/feedback **[u]**); Ren et al. (2024) **[v]**.* | `achieve`, `ui::view::navbar_logo`, `classroom` | Extrinsic badges risk anxiety/extrinsic tilt unless paired with intrinsic reflection | Phase 3 (`EPIC-081` non-punitive companion) |
| `SG-RISK-01` | Expected tangible rewards undermine intrinsic motivation ($d=-0.40$..$-0.28$); informational feedback enhances it ($d=0.33$); leaderboard/badge drop over 16 weeks. *Deci et al. (1999) **[v]**; Hanus & Fox (2015) meta **[v]** / 16-wk **[u]**.* | `achieve::{defaults, evaluate}`, `ui::view::match_victory`, `EPIC-081` | `match_victory` foregrounds points/high-score; `EPIC-081` ties cosmetic unlocks to `StreakDays` / `ItemsRated` | Guardrail **G1** (Phase 1 & Phase 3) |
| `SG-RISK-02` | High visual/virtual complexity raises cognitive load; unguided discovery hurts novices. *Schrader & Bastiaens (2012) meta **[v]** / mediation **[u]**; Mayer (2019) **[v]**.* | `docs/specs/ui-calm.md`, `ui::view::{kit, toast, navbar_logo}`, `STORY-0255` | `STORY-0255` mid-review sparkles interrupt Zen mode; `EPIC-081` mentions glyph-less emoji; `Blitz` threatens unseen items | Guardrail **G2** (All Phases) |
| `SG-RISK-03` | Motivation myth ($d=0.26$ n.s.) and mastered-item score farming. *Wouters et al. (2013) **[v]**; Schimanke et al. (2014, 2017) **[v]**.* | `service::{match_pairs, match_entries}`, `ui::match_ui`, `EPIC-079` | `match_ui` defaults to `All`; `EPIC-079` Quiz/Blitz point multipliers invite easy-card grinding | Guardrail **G3** (`DueFirst` default + `mastery_nudge`) |
| `SG-RISK-04` | Publication bias, active-control reversals, unisolated supplements, scarce delayed tests. *Sitzmann (2011) **[v]**; Girard et al. (2013) **[v]**; All et al. (2014 **[v]**, 2015/2016 meta **[v]** / content **[u]**).* | `store::{schema_exam, schema_learn, learn}`, `service::learn_run`, `report::backtest` | Writing game clicks or scaffolded steps into FSRS `review` / `mem_state` corrupts scheduling and studies | Guardrail **G4** (`PracticeOnly` + `V31` isolation + Phase 4) |
| `SG-RISK-05` | Behavioral transfer gap & score-gaming without debriefing or learning-gain tracking. *Lamb et al. (2018) **[u]**; Crookall (2010) **[v]**; Westera (2019) **[v]**.* | `rehearsal::match_debrief`, `ui::view::match_victory`, `EPIC-079` | Pure speed-points let players optimize guessing rather than conceptual mastery | Guardrail **G5** (debrief + learning-gain metrics) |

---

## 4. Backlog Reconciliation & Risk Guardrails (`SG-RISK-01`..`05`)

### 4.1 Reconciliation Across Existing Specs & Uncommitted Backlog Drafts
Uncommitted draft issues (`EPIC-079`, `EPIC-080`, `EPIC-081`, `STORY-0255`, plus non-interfering `EPIC-078`, `STORY-0253`, `STORY-0254`) exist in `docs/issues/` as `status: backlog` inputs and are not yet scheduled in [ROADMAP](ROADMAP.md) or [BOARD](../../BOARD.md). The table below reconciles them with shipped codebase reality and [serious-games](../../../research/serious-games.md):

| Source Document | Current Status | Findings / Invariants Engaged | Required Reconciliation Decision |
|---|---|---|---|
| [ROADMAP](ROADMAP.md) & [v1.0.0-roadmap](../../../v1.0.0-roadmap.md) | Active plan of record (`M0`–`M14`; `EPIC-063` done) | `P1`–`P10`, local-first sovereignty | Serious-games phases extend `M14`+ rehearsal/insight capabilities without altering shipped `M0`–`M14` exit criteria or `run.mode` schema |
| [learn-mode-proposal](../../../research/learn-mode-proposal.md) | Header says `proposal`, **V31 already shipped** (`schema_learn.rs`, `learn.rs`, `learn_run.rs`) | `SG-RISK-04`, `SG-FW-06` (`learn_graph`), `run.mode` CHECK | Reuse shipped `V31` (`learn_run` / `learn_step` with `practice_only` and `BUILTIN_RUNS` filtering) for Phase 2/4 experiments; do not duplicate or alter `V25` `run.mode` |
| [ui-calm](../../../specs/ui-calm.md), [ui-colour-and-type](../../../specs/ui-colour-and-type.md), [appearance](../../../specs/appearance.md) | Partially built (`0.3.1` + `EPIC-036`) | `SG-RISK-02`, `P6`, `P7` | Max 1 `kit::primary_button` per view, `palette_of(ui)` tokens only, `typo::Tier` only, `zen_in_runs` untouched, `reduced_motion` respected, zero emoji |
| [EPIC-079](../../issues/epics/EPIC-079-game-modes-for-learning-gamified-rehearsal.md) | Uncommitted draft (`backlog`) | `SG-MECH-01/02/04/05`, `SG-RISK-01/02/03/05` | **Phase 1** upgrades Match first; **Phase 2** adds `Survival`, `Sequence`, `Quiz Grid` (`Blitz` gated off `New` items). Open Question on SQLite high-score persistence is constrained by **G1/G3/G5** (store mastery/due-coverage alongside scores, never reward easy-item farming) |
| [EPIC-080](../../issues/epics/EPIC-080-rehearsal-modes-new-learning-vs-active-recall-serious-games.md) | Uncommitted draft (`backlog`) | `SG-MECH-01/03`, `SG-EMP-01`, `SG-RISK-02/04` | **Phase 2**: Separate `Encode` (`New`/low-familiarity with Pretraining/Self-Explanation) from `Active Recall`, keeping `Encode` steps `PracticeOnly` (**G4**) and preserving learner skip/override agency (**G5** / `SG-EMP-01`) |
| [EPIC-081](../../issues/epics/EPIC-081-studyfrog-tamagotchi-companion-skins-and-gamification.md) | Uncommitted draft (`backlog`) | `SG-DEF-02`, `SG-FW-05`, `SG-RISK-01/02/03` | **Phase 3**: Replace the draft's Unicode frog glyph (`U+1F438`, `EPIC-081:48`) with vector `navbar_logo::frog` refactored onto `palette_of(ui)`; decouple mood from punishing streak loss (**G1**); shift unlocks from raw `ItemsRated` grinding to mastery/coverage rules (**G3**) |
| [STORY-0255](../../issues/stories/STORY-0255-achievement-unlocked-animation.md) | Uncommitted draft (`backlog`, child of `EPIC-081`) | `SG-RISK-02`, `ui-calm.md`, `appearance.md` | **Phase 3**: Override the draft's *"after a review"* mid-run trigger (`STORY-0255:11`)—defer celebratory reveals strictly to post-run summary/debrief or non-run screens, avoid `toast.rs` overlap, and honor `reduced_motion` (**G2**) |
| [EPIC-078](../../issues/epics/EPIC-078-bio-recording-eat-drink-sleep-and-reporting.md), [STORY-0253](../../issues/stories/STORY-0253-mid-or-post-run-bio-check-in-prompts.md), [STORY-0254](../../issues/stories/STORY-0254-layman-interpretable-analysis-report-on-assistant-prompt.md) | Uncommitted drafts (`backlog`, orthogonal) | Non-interference boundary | Bio tracking (`EPIC-078`, `STORY-0253`) and Assistant report translation (`STORY-0254` under `EPIC-030`) remain decoupled; `EPIC-081` must carry zero hard dependency on `EPIC-078` |

### 4.2 Mandatory Risk Guardrails (`G1`–`G5`)

- **Guardrail G1 — Anti-Overjustification (`SG-RISK-01`):**
  *Evidence:* Deci et al. (1999 **[v]**) showed expected tangible rewards reduce free-choice intrinsic motivation ($d = -0.40$ to $-0.28$), whereas positive informational feedback enhances it ($d = 0.33$); Hanus & Fox (2015 meta **[v]** / 16-wk **[u]**) documented intrinsic motivation and exam declines under badge/leaderboard pressure.
  *Rule:* Foreground informational mastery metrics (first-try accuracy, due/weak coverage, conceptual confusions) ahead of points or streaks. `EPIC-081` companion moods must remain calm/resting on idle days (zero guilt or streak-loss penalties), allow opt-out in settings, and tie cosmetics to milestone reflection rather than per-card bribes.

- **Guardrail G2 — Anti-Cognitive-Overload & Calm-UI Fidelity (`SG-RISK-02`):**
  *Evidence:* Schrader & Bastiaens (2012 meta **[v]** / mediation **[u]**) linked high visual complexity to elevated cognitive load; Mayer (2019 **[v]**) requires pretraining, modality balance, and coaching.
  *Rule:* Preserve `zen_in_runs` and zero-layout-shift guarantees during retrieval. Defer `STORY-0255` celebrations strictly to post-run debrief or non-run screens with `reduced_motion` static fallback. Gate timed `Blitz` modes (`EPIC-079`) to consolidating/familiar items (`StateFilter::Learned` / `NotNew`), never unseen `New` items. Use `palette_of(ui)` (`tests/no_hardcoded_colours.rs`) and vector `egui::Painter` shapes (`navbar_logo.rs`, `icons.rs`)—never emoji characters (which panic bundled `egui` fonts per [TESTING](../../../contributing/TESTING.md)).

- **Guardrail G3 — Anti-Mastery-Grinding (`SG-RISK-03`):**
  *Evidence:* Wouters et al. (2013 **[v]**) found default motivation non-significant ($d = 0.26, p > .05$); Schimanke et al. (2014, 2017 **[v]**) proved learners farm easy, mastered items inside game loops unless coupled to SRS queues.
  *Rule:* Default all game modes (`Match`, `EPIC-079` modes) to `DueFirst` / `LeastFamiliar` prioritization; track `due_or_weak_count` per round; surface an explicit informational nudge when playing mastered-only rounds while due/weak cards exist; and prohibit farming `ItemsRated` achievements on un-due mastered subsets.

- **Guardrail G4 — Anti-Confound & FSRS Integrity (`SG-RISK-04`):**
  *Evidence:* Sitzmann (2011 **[v]**) and All et al. (2014 **[v]**) warn against study confounds and unvalidated instructional swaps; [learn-mode-proposal](../../../research/learn-mode-proposal.md) prohibits contaminating `review`, `mem_state`, `sm2_state`, and `fsrs_optimize.rs`.
  *Rule:* Keep `run.mode` CHECK `('flip', 'answer', 'exam')` intact (`schema_exam.rs`). Keep recognition mini-games (`Match`, `Memory`) and scaffolded `Encode` steps (`EPIC-080`) `PracticeOnly` (isolated via `learn_run` / `BUILTIN_RUNS` or standalone session state). Any future `update_schedule` opt-in requires a passed Phase 4 delayed-retention check.

- **Guardrail G5 — Anti-Score-Gaming, Mandatory Debrief & Learner Agency (`SG-RISK-05`, `SG-EMP-01`):**
  *Evidence:* Crookall (2010 **[v]**) and Westera (2019 **[v]**) require structured debriefing and explicit learning-gain tracking; Vogel et al. (2006 **[v]**) proved computer-dictated sequences underperform traditional teaching.
  *Rule:* Every serious-game round must terminate in a structured debrief naming confused/missed concepts and offering a 1-click active-recall drill. Progression gates (`EPIC-080`) must always preserve learner agency (mode switch, skip/override, scope selection, early exit).

---

## 5. LM-GM Serious Game Mechanics (SGM) Contract & Phased Roadmap

### 5.1 LM-GM / ATMSG SGM Contract (`SG-FW-06`, `SG-FW-07`)
Before any serious-game feature ships, its Serious Game Mechanic (SGM) must trace `Learning Mechanic -> Game Mechanic -> ATMSG Activity/Tool -> StudyFrog Module -> Verification`:

| Phase | Mode / Feature | Learning Mechanic (`LM-GM`) | Game Mechanic (`LM-GM`) | ATMSG Tools & Actions | StudyFrog Modules | Verification Criterion |
|---|---|---|---|---|---|---|
| **1** | Match Debrief & Drill Bridge | Discrimination, error diagnosis, formative reflection, spaced remediation | Tile-pair matching + stealth confusion log + post-round mastery debrief | `MatchModeSession` + `MatchAttemptLog` -> `MatchDebrief` -> `start_drill` | `rehearsal::match_debrief`, `service::match_entries`, `ui::match_ui`, `ui::view::match_victory` | `proptest` confusion normalization + `egui_kittest` debrief & `DrillMissed` launch |
| **2** | `EPIC-080` Encode-to-Recall Bridge | Pretraining, worked cue, self-explanation (`SG-MECH-03`), active retrieval | Two-stage "Learn then Prove" check with learner override | `learn_graph` (`Present` -> `Recall` -> `Branch`) + `learn_run` (`practice_only`) | `rehearsal::{encode_gate, learn_graph}`, `service::learn_run`, `ui::setup` | `Encode` never mutates `mem_state`; skip/override leaves learner in control (`SG-EMP-01`) |
| **2** | `EPIC-079` `Survival`, `Sequence`, `Quiz Grid` | Escalating difficulty (`Flow`), causal/step ordering, spaced recall | 3-heart streak run, ordered chain cards, tiered category grid (`DueFirst` default) | `Uid`-preserving pool -> pure session FSM -> debrief + optional drill | `rehearsal::{survival, sequence, quiz_grid}`, `service::match_entries` (generalized), `ui` | `due_or_weak` priority enforced; `Uid` tracked end-to-end; zero mastered-item farming |
| **3** | `EPIC-081` & `STORY-0255` Calm Companion | Affective relatedness (`SDT`), informational milestone reflection | Vector frog mood state + theme-token skins + post-run static/bounded reveal | `achieve::evaluate` -> `companion` state -> post-run `summary` / `match_victory` | `achieve::{evaluate, companion}`, `store`, `ui::view::navbar_logo` | `tests/no_hardcoded_colours.rs`, zero emoji, `reduced_motion` instant reveal, zero mid-run popups |
| **4** | Empirical Delayed-Retention Gate | Scientific retention validation (`Cepeda`, `Roediger & Karpicke`, `All et al.`) | Counterbalanced washout evaluation (`learn_run` vs. built-in active recall) | `learn_step` + `report::{retention_survival, calibration}` | `report`, `service::learn_run` | Delayed held-out recall parity/gain established before any `update_schedule` opt-in |

### 5.2 Phased Production Roadmap (Phases 1–4)

#### Phase 1: Match Mode Serious-Game Loop Upgrade (M3 — Increment 1)
- **Objective:** Transform Match Mode from a raw-score tile timer into StudyFrog's first closed-loop serious game embodying intrinsic retrieval (`SG-MECH-01`), stealth confusion logging (`SG-MECH-02`), structured debriefing (`SG-MECH-04`), and SRS due-item coupling (`SG-MECH-05`).
- **Scope & Crate Boundaries:** Pure debrief types/functions in `studyfrog-rehearsal::match_debrief`; `Uid`/due/familiarity pool loading in `studyfrog-service::match_entries` (splitting text helpers into `match_text` to keep `match_pairs.rs <= 250` LOC); Elm state/effect/debrief wiring in `studyfrog-ui::match_ui/{mod,debrief}.rs` + `exec.rs` + `view/match_victory.rs` -> existing `reports::drill` / `service::drill::start_drill`.
- **Dependencies & Migration Notes:** Zero dependencies on uncommitted epics; zero SQLite migrations (`V35` untouched); `MatchModeSession` stays `PracticeOnly`.
- **Exit Criteria:**
  - [ ] Every Match mismatch records normalized `(pair_a, pair_b)` confusion pairs in `rehearsal::match_debrief` without breaking `match_mode.rs` tests.
  - [ ] Vault Match sessions default to `MatchFilter::DueFirst`, preserve `Uid` + due/familiarity metadata, and show an anti-farming nudge when playing mastered-only rounds while due/weak items exist.
  - [ ] `view/match_victory.rs` renders a calm (`ui-calm.md`) mastery-first debrief and 1-click `"Drill missed items (N)"` launching `start_drill(..., RunMode::Flip, ...)` on `Screen::Rehearse`.
  - [ ] Workspace gates (`fmt`, `clippy -D warnings`, `cargo test --workspace`, `linecount.sh 250`, `check-deps.sh`, `check-impls.sh`) pass.
- **KPIs:** First-try accuracy (%), due/weak share of round items (%), confusion-pair count, remediation drill launch rate, zero mastered-only un-nudged farming.

#### Phase 2: Initial Learning (`EPIC-080`) & Due-Prioritized Game Repertoire (`EPIC-079`)
- **Objective:** Separate Initial Learning (`Encode`) from Active Recall (`EPIC-080`) and add high-transfer game mechanics (`Survival / Boss Run`, `Sequence / Ordering`, `Category Quiz Grid`) (`EPIC-079`) with strict `Uid` tracking and `SG-EMP-01` learner agency.
- **Scope & Crate Boundaries:**
  - `EPIC-080`: Pure `encode_gate` FSM + `learn_graph` templates in `studyfrog-rehearsal` driving Pretraining / worked-cue / self-explanation scaffolds for `StateFilter::New` items, followed by an unassisted retrieval gate (`PracticeOnly` for scaffolded steps via `V31` `learn_run`, learner skip/override always enabled).
  - `EPIC-079`: New pure FSM modules (`<= 250` LOC each) in `studyfrog-rehearsal` (`survival.rs`, `sequence.rs`, `quiz_grid.rs`), generalizing `match_entries` into a `Uid`-carrying vault item loader in `studyfrog-service`, and gating timed `Blitz` exclusively to `StateFilter::Learned` / non-`New` items (**G2**).
- **Dependencies & Migration Notes:** Depends on Phase 1 debrief and `Uid`-entry pattern; uses `V31` `learn_run` / `learn_step` (`practice_only`) and existing `RunPlan`. Any optional high-score or personal-best persistence deferred until mastery-weighted metrics (`SG-RISK-05`) are co-stored via additive migration (`V36+`, no `run.mode` CHECK change).
- **Exit Criteria:**
  - [x] `Encode` scaffolds support `Card`, `Question`, and `Note` items without extra authoring burden and never write scaffolded cues into FSRS `review` / `mem_state`.
  - [x] Learner can skip, exit, or switch between `Encode`, `Active Recall`, and game modes freely (`SG-EMP-01`).
  - [x] `Survival`, `Sequence`, and `Quiz Grid` default to `DueFirst`/`LeastFamiliar`, emit structured `Debrief` screens, and wire `"Drill missed items"` to `start_drill`.
  - [x] `Blitz` refuses or warns on `New` unseen items unless pretrained (**G2**).
- **KPIs:** Post-encoding unassisted recall accuracy, % of game items drawn from due/weak buckets (target `>= 70%` when pool allows), calibration bias (`report::calibration`), `PracticeOnly` vs. FSRS isolation test (`BUILTIN_RUNS`).

#### Phase 3: Calm Vector Companion & Informational Milestones (`EPIC-081` & `STORY-0255`)
- **Objective:** Deliver non-punitive affective relatedness (`SG-FW-05`) and post-run celebratory clarity (`STORY-0255`) without overjustification (`SG-RISK-01`), cognitive overload (`SG-RISK-02`), or `egui` glyph panics.
- **Scope & Crate Boundaries:**
  - `studyfrog-achieve`: Add pure companion mood evaluator (`Thriving`, `Happy`, `Focused`, `Resting`, `Milestone`) derived from recent study care and mastery/coverage milestones—**never** punitive death or guilt on missed days—and cosmetic unlock catalog decoupled from `EPIC-078`.
  - `studyfrog-store`: Additive migration (`V36+`) or TOML settings (`AppSettings` per `ADR 0007`) for equipped cosmetic IDs.
  - `studyfrog-ui`: Refactor `view/navbar_logo.rs` hardcoded `Color32::from_rgb` onto `palette_of(ui)` (`tests/no_hardcoded_colours.rs`), draw vector companion skins via `egui::Painter` (zero emoji), and render `STORY-0255` unlock reveals strictly on post-run summary (`summary.rs`, `match_victory.rs`) or Home/Achievements with `reduced_motion` support and bounded `egui_kittest` animation loops.
- **Dependencies & Migration Notes:** Depends on Phase 1–2 mastery milestones; zero dependency on `EPIC-078` bio-logging.
- **Exit Criteria:**
  - [x] `navbar_logo.rs` and all companion skins pass `tests/no_hardcoded_colours.rs` and `tests/appearance_apca.rs` with zero emoji glyphs.
  - [x] Companion enters calm `Resting` state on idle days with zero score/health loss; settings toggle can hide companion surfaces.
  - [x] `STORY-0255` never fires during active retrieval (`zen_in_runs`), queues multiple unlocks cleanly, and renders statically when `reduced_motion = true`.
- **KPIs:** Zero mid-run Zen interruptions, 100% APCA/no-hardcoded-colour pass rate, voluntary non-streak return rate without easy-item grinding spikes.

#### Phase 4: Controlled Empirical Delayed-Retention Validation (`SG-RISK-04`)
- **Objective:** Satisfy [learn-mode-proposal](../../../research/learn-mode-proposal.md) and `SG-RISK-04` methodological rigor (`Sitzmann 2011`, `All et al. 2014`) before enabling any `ScheduleEffect::UpdateSchedule` bridge from new serious-game modes.
- **Scope & Crate Boundaries:** Opt-in counterbalanced cohort/washout analysis using `V31` `learn_run` / `learn_step` telemetry + `studyfrog-report::{retention_survival, calibration, backtest}` comparing held-out delayed recall (`>= 7` days) against standard active recall (`RunMode::Flip` / `Answer`).
- **Exit Criteria:**
  - [x] Held-out delayed-retention comparison shows non-inferior or positive retention (`d >= 0`) without inflating FSRS stability or calibration bias.
  - [x] Explicit opt-in ADR/spec records which game modes qualify for `update_schedule` (`All et al. 2016` reporting checklist).
- **KPIs:** Held-out delayed recall accuracy at 7d/21d, FSRS `calibration_bias`, time-on-due-cards ratio, zero leakage across `BUILTIN_RUNS`.

---

## 6. Phase 1 / Increment 1 Specification (Actionable M3 Contract)

This specification defines **Candidate (A) — Match Mode Serious-Game Loop Upgrade** as the exact, self-contained M3 implementation blueprint.

### 6.1 File & Module Plan (Strict `P6 <= 250` LOC Compliance)
Because `studyfrog-ui/src/lib.rs` is at **250 LOC**, `view/mod.rs` at **247 LOC**, `match_ui.rs` at **246 LOC**, `match_mode.rs` at **245 LOC**, and `match_pairs.rs` at **244 LOC**, Increment 1 **must** use sibling modules and a directory-module split rather than adding lines to capped files:

| Action | Exact Path | Target LOC | Responsibility |
|---|---|---|---|
| **Edit** | `crates/studyfrog-rehearsal/src/lib.rs` | `~42` | Add `pub mod match_debrief;` |
| **Create** | `crates/studyfrog-rehearsal/src/match_debrief.rs` | `~165` | `DebriefPairInfo`, `MatchAttemptLog`, `ConfusionSummary`, `MatchDebrief`, `new_attempt_log`, `step_with_log`, `is_due_or_weak`, `build_debrief`, `mastery_nudge` |
| **Create** | `crates/studyfrog-service/src/match_text.rs` | `~85` | Extracted `strip_markdown`, `replace_wikilinks`, `replace_md_links` from `match_pairs.rs` |
| **Edit** | `crates/studyfrog-service/src/match_pairs.rs` | `~170` | Re-export `pub use crate::match_text::strip_markdown;`; make `in_scope`, `cmp_items`, `doc_pair`, `next_xorshift64` `pub(crate)` |
| **Create** | `crates/studyfrog-service/src/match_entries.rs` | `~105` | `MatchPairEntry`, `MatchEntryPool`, `load_match_entries`, `sample_match_entry_round` |
| **Edit** | `crates/studyfrog-service/src/lib.rs` | `~168` | Add `pub mod match_entries; mod match_text;` |
| **Move + Split** | `crates/studyfrog-ui/src/match_ui.rs` -> `match_ui/mod.rs` + `match_ui/debrief.rs` | `~195` + `~115` | Keep `crate::match_ui::*` path intact (`ui/src/lib.rs` stays **250 LOC**); add `EntriesLoaded`, `DrillMissed`, `DueFirst` default, `attempt_log`, `debrief` |
| **Edit** | `crates/studyfrog-ui/src/exec.rs` | `~210` | Handle `MatchEffect::LoadEntries` alongside `MatchEffect::LoadPairs` inside `run_match` |
| **Edit** | `crates/studyfrog-ui/src/view/match_victory.rs` | `~185` | Calm mastery-first debrief card, due/weak focus, anti-farming nudge, confusion breakdown, 1-click `"Drill missed items (N)"` (`view/mod.rs` stays **247 LOC**) |
| **Edit** | `crates/studyfrog-ui/src/view/match_grid.rs` | `~218` | Pass debrief/pool/filter context to `match_victory::draw` |

### 6.2 Pure Domain & Service Contracts (`P1`, `P2`, `P8`)

#### A. `crates/studyfrog-rehearsal/src/match_debrief.rs`
```rust
use crate::match_mode::{MatchModeSession, MatchOutcome, select_tile};

#[derive(Debug, Clone, PartialEq)]
pub struct DebriefPairInfo {
    pub pair_id: usize,
    pub prompt: String,
    pub answer: String,
    pub is_due: bool,
    pub familiarity: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MatchAttemptLog {
    pub attempts: u32,
    pub clean_pairs: Vec<usize>,
    pub pair_mismatches: Vec<(usize, usize)>,
    pub touched_wrong: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfusionSummary {
    pub pair_a: usize,
    pub pair_b: usize,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchDebrief {
    pub total_pairs: usize,
    pub clean_count: usize,
    pub missed_pair_ids: Vec<usize>,
    pub first_try_accuracy_pct: f32,
    pub attempt_accuracy_pct: f32,
    pub due_or_weak_count: usize,
    pub mastered_only_round: bool,
    pub confusions: Vec<ConfusionSummary>,
}

pub fn new_attempt_log() -> MatchAttemptLog;
pub fn step_with_log(
    session: &mut MatchModeSession,
    log: &mut MatchAttemptLog,
    tile_idx: usize,
    current_t_ms: u32,
) -> MatchOutcome;
pub fn is_due_or_weak(is_due: bool, familiarity: Option<f32>) -> bool;
pub fn build_debrief(
    session: &MatchModeSession,
    log: &MatchAttemptLog,
    round_meta: &[DebriefPairInfo],
) -> MatchDebrief;
pub fn mastery_nudge(
    debrief: &MatchDebrief,
    has_due_or_weak_in_pool: bool,
) -> Option<&'static str>;
```

- **State & Aggregation Invariants:**
  - `is_due_or_weak(is_due, familiarity)` returns `is_due || familiarity.is_none_or(|f| f < 0.5)`.
  - `step_with_log` reads `first_pair` (from `session.selected_first`) and `second_pair` (from `session.tiles.get(tile_idx)`) *before* delegating to `select_tile(session, tile_idx, current_t_ms)`, leaving `match_mode.rs` untouched.
  - On `MatchOutcome::Matched { pair_id, .. }` or `MatchOutcome::Completed { .. }` (resolving `pair_id` from `second_pair`): increment `log.attempts`, and push `pair_id` to `log.clean_pairs` only if `!log.touched_wrong.contains(&pair_id)`.
  - On `MatchOutcome::Mismatch { .. }`: increment `log.attempts`, record normalized `(a.min(b), a.max(b))` into `log.pair_mismatches`, and insert both `a` and `b` into `log.touched_wrong` (deduplicated).
  - `build_debrief`: `missed_pair_ids` contains every `pair_id` in `log.touched_wrong` within `0..total_pairs`, sorted by mismatch frequency descending then `pair_id` ascending; `confusions` aggregates `log.pair_mismatches` sorted by `count` descending then `(pair_a, pair_b)` ascending; `first_try_accuracy_pct` and `attempt_accuracy_pct` are clamped to `0.0..=100.0`.

#### B. `crates/studyfrog-service/src/match_entries.rs`
```rust
use studyfrog_core::uid::Uid;
use crate::match_pairs::{MatchFilter, MatchPairRequest};
use crate::session::{ServiceError, VaultSession};

#[derive(Debug, Clone, PartialEq)]
pub struct MatchPairEntry {
    pub uid: Uid,
    pub prompt: String,
    pub answer: String,
    pub is_due: bool,
    pub familiarity: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MatchEntryPool {
    pub entries: Vec<MatchPairEntry>,
    pub total_candidates: usize,
    pub due_or_weak_count: usize,
}

pub fn load_match_entries(
    session: &VaultSession,
    req: &MatchPairRequest,
) -> Result<MatchEntryPool, ServiceError>;

pub fn sample_match_entry_round(
    pool: &[MatchPairEntry],
    count: usize,
    seed: u64,
    filter: MatchFilter,
) -> Vec<MatchPairEntry>;
```

- `load_match_entries` computes `today = req.now.0.div_euclid(DAY_MS)`, sets `is_due = item.row.due_day.is_some_and(|d| d <= today)` and `familiarity = item.row.familiarity`, deduplicates `(prompt.to_lowercase(), answer.to_lowercase())` identically to `load_match_pairs`, and tracks `due_or_weak_count` using `is_due_or_weak`.

### 6.3 Elm UI Wiring & Backwards Compatibility (`match_ui`, `exec`, `reports::drill`)
- **Effects & Messages:**
  - `MatchEffect` adds `LoadEntries { stack_folder: Option<String>, filter: MatchFilter }` while preserving `LoadPairs`.
  - `MatchMsg` adds `EntriesLoaded(Result<Vec<MatchPairEntry>, String>)` and `DrillMissed` while preserving `Start(Vec<(String, String)>)` and `PairsLoaded(Result<Vec<(String, String)>, String>)` so `crates/studyfrog-ui/tests/match_grid_ui.rs` and `match_vault_ui.rs` remain green without breaking edits.
  - `MatchUiState` adds `entry_pool: Vec<MatchPairEntry>`, `round_entries: Vec<MatchPairEntry>`, `attempt_log: MatchAttemptLog`, and `debrief: Option<MatchDebrief>`. `new_match_ui` initializes `entry_pool`/`round_entries` empty, `attempt_log = new_attempt_log()`, and `debrief = None`.
  - `request_load(state)` defaults new vault sessions (`state.match_state.is_none()`) to `MatchFilter::DueFirst` and emits `MatchEffect::LoadEntries`. `exec::run_match` dispatches `LoadEntries` to `load_match_entries` and returns `MatchMsg::EntriesLoaded`.
- **Debrief & Remediation Drill (`match_ui/debrief.rs`):**
  - `SelectTile(idx)` calls `step_with_log(&mut ms.session, &mut ms.attempt_log, idx, now_ms)`; on `MatchOutcome::Completed { .. }`, computes `ms.debrief = Some(build_round_debrief(ms))` and updates `ms.high_score`.
  - `NewRound`, `Restart`, `SetPairCount`, `PairsLoaded`, and `EntriesLoaded` reset `attempt_log = new_attempt_log()` and `debrief = None`.
  - `DrillMissed` collects deduplicated `Uid`s for `debrief.missed_pair_ids` from `ms.round_entries` and calls `crate::reports::drill(state, uids)` -> `Screen::Rehearse` + `LibraryEffect::Drill(items)` -> `studyfrog_service::drill::start_drill(..., RunMode::Flip, ...)` (`ScheduleEffect::PracticeOnly`, `requeue_again: true`).

### 6.4 Calm-UI Debrief Layout (`view/match_victory.rs`)
- **Header & Mastery Card:**
  - Heading `"Match Complete"` (`typo::Tier::Heading`, no emoji).
  - Informational mastery metrics first (`SG-RISK-01`, `SG-RISK-05`):
    - `"First-try accuracy: {pct:.0}% ({clean}/{total} clean)"`
    - `"Time: {time}   |   Mismatches: {mismatches}   |   Best Streak: {best_streak}x"`
    - When `round_entries` is non-empty: `"Due or low-familiarity pairs: {due_or_weak}/{total}"`
    - Secondary muted line: `"Points: {score} (session best: {high_score})"`
  - Anti-farming nudge (`SG-RISK-03`): if `mastery_nudge(&debrief, has_due_or_weak_in_pool)` is `Some(msg)`, show muted guidance and—when `ms.filter == MatchFilter::All && has_due_or_weak_in_pool`—a plain/quiet `"Switch to Due first"` action (`MatchMsg::SetFilter(MatchFilter::DueFirst)`).
- **Debrief Breakdown (`SG-MECH-04`):**
  - If `missed_pair_ids.is_empty()`: `"All pairs matched on the first try."`
  - Else: list each missed pair (`Prompt -> Answer`) with muted confusion detail (`"Confused with: {other_prompt} ({count}x)"`) when present in `debrief.confusions`.
- **Actions Row (Strictly 1 `kit::primary_button` per [ui-calm](../../../specs/ui-calm.md)):**
  - If `!missed_uids.is_empty()`: `kit::primary_button(ui, format!("Drill missed items ({})", missed_uids.len()))` (`MatchMsg::DrillMissed`), plus plain buttons `"New round"`, `"Play Again"`, `"Done"`.
  - Else: `kit::primary_button(ui, "New round")` (`MatchMsg::NewRound`), plus plain buttons `"Play Again"`, `"Done"`.

### 6.5 Explicit Non-Goals for Increment 1
- No SQLite migration (no `V36`, no `run.mode` CHECK change).
- No synthetic FSRS (`mem_state` / `review`) writes from Match tile clicks.
- No changes to `crates/studyfrog-rehearsal/src/step.rs` (`EPIC-080`, Phase 2).
- No Tamagotchi companion skins or unlock animations (`EPIC-081` / `STORY-0255`, Phase 3).

### 6.6 Required Test Plan & Acceptance Criteria
1. **Unit + Property Tests (`crates/studyfrog-rehearsal/tests/match_debrief.rs`):**
   - Unit tests for clean rounds (`100%` first-try, 0 confusions), repeated pair confusions, `is_due_or_weak`, and `mastery_nudge` combinations.
   - `proptest!` over arbitrary tile sequences (`2..=8` pairs): assert `clean_count <= total_pairs`, `clean_count + missed_pair_ids.len() <= total_pairs` (equal to `total_pairs` on `session.completed`), `first_try_accuracy_pct` in `0.0..=100.0`, and `confusions` strictly normalized (`pair_a < pair_b`) and sorted by `count` descending.
2. **Service Integration Tests (`crates/studyfrog-service/tests/match_pairs.rs` or `match_entries.rs`):**
   - Temp vault with due, future, and `New` items verifying `Uid`, `is_due`, `familiarity`, `due_or_weak_count`, and `DueFirst` prioritization.
3. **Headless `update` + `egui_kittest` Tests (`crates/studyfrog-ui/tests/match_debrief_ui.rs`):**
   - Full `Worker` + `Model` vault flow: enter Match -> assert default `MatchFilter::DueFirst` -> finish round with mismatches -> verify debrief text and `"Drill missed items (N)"` via `egui_kittest::Harness` + `assert_all_named` -> click drill -> verify transition to `Screen::Rehearse` with the exact missed `Uid`s.
   - Mastered-only round under `MatchFilter::All` with due items in `entry_pool` -> verify anti-farming nudge and `"Switch to Due first"` action.
4. **Workspace Gates:**
   - `cargo fmt --all --check`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo test --workspace`
   - `scripts/linecount.sh 250`
   - `scripts/check-deps.sh`
   - `scripts/check-impls.sh`

- **Increment 1 Acceptance Criteria:**
  - [ ] Mismatches record `(pair_a, pair_b)` confusion identity in `studyfrog-rehearsal::match_debrief` without altering `match_mode.rs` behavior.
  - [ ] Vault Match defaults to `MatchFilter::DueFirst`, loads `Uid` + due/familiarity via `load_match_entries`, and nudges against mastered-only farming.
  - [ ] Completed Match rounds render a calm (`ui-calm.md`), mastery-first debrief in `view/match_victory.rs`.
  - [ ] `"Drill missed items (N)"` launches a `PracticeOnly` active-recall drill (`start_drill`, `RunMode::Flip`) over the missed `Uid`s.
  - [ ] All workspace build, lint, test, LOC, dependency, and no-impl gates pass cleanly.

---

## 7. Open Questions & Governance

| ID | Source | Question | Recommended Decision / Owner | Decision Gate |
|---|---|---|---|---|
| **OQ-1** | [learn-mode-proposal](../../../research/learn-mode-proposal.md) | Keep custom/experimental modes `practice_only` in v1 (`V31` shipped) and opt-in custom reports? | Keep `practice_only` (`BUILTIN_RUNS` isolated) until Phase 4 delayed-recall validation passes; keep custom reports opt-in. **Owner:** Maintainer / Architecture | Gate before Phase 4 |
| **OQ-2** | [EPIC-079](../../issues/epics/EPIC-079-game-modes-for-learning-gamified-rehearsal.md) | Which 2–3 `EPIC-079` modes ship after Match (`Survival`, `Quiz Grid`, `Sequence`, `Blitz`)? | Prioritize **Survival** (due/leech escalation) and **Sequence / Ordering** (low cognitive load) ahead of timed **Blitz** (gated off `New` items by **G2**). **Owner:** Product / Maintainer | Gate at Phase 2 planning |
| **OQ-3** | [EPIC-079](../../issues/epics/EPIC-079-game-modes-for-learning-gamified-rehearsal.md) | Persist per-stack high scores and surface them in `studyfrog-achieve`? | Only if co-stored with first-try accuracy and due/weak coverage (**G1/G3/G5**); never award badges for repeating mastered-only rounds. **Owner:** Product / Maintainer | Gate at Phase 2 |
| **OQ-4** | [EPIC-080](../../issues/epics/EPIC-080-rehearsal-modes-new-learning-vs-active-recall-serious-games.md) | Should passing an `Encode` micro-retrieval gate graduate `New` -> `Learning` in FSRS, and how to scaffold `Note` items? | Keep `Encode` scaffolds `PracticeOnly` (**G4**); only unassisted post-gate retrieval updates FSRS if explicitly opted in; derive `Note` cues from existing headings/links/cloze without new authoring burden. **Owner:** Learning-Science / Maintainer | Gate at Phase 2 |
| **OQ-5** | [EPIC-081](../../issues/epics/EPIC-081-studyfrog-tamagotchi-companion-skins-and-gamification.md) & [STORY-0255](../../issues/stories/STORY-0255-achievement-unlocked-animation.md) | Should companion skins live in `AppSettings` vs. vault SQLite, appear in the top bar, and how should unlock reveals render? | Prefer `AppSettings` (`ADR 0007`) for portable cosmetics, keep active-run top bar calm (`zen_in_runs`), render post-run/Home reveals only (`reduced_motion` static fallback), and never use emoji (`navbar_logo::frog` + `palette_of(ui)`). **Owner:** UI / Maintainer | Gate at Phase 3 |
