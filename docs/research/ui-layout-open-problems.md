# Open UI layout problems: causes and proposed fixes

Research for TASK-0324, TASK-0329, TASK-0330, TASK-0331, TASK-0332 and TASK-0333, and the visual checks left
open by TASK-0325, TASK-0326 and TASK-0328. No product code was changed. Every cause below was read from the
source; line numbers refer to the tree at 47c10d77. The egui behaviour used (scroll bar reservation, frame sizing)
was read from the vendored egui 0.37.0 source. Nothing was rendered: the visual checks are still for the owner.

## Causes that recur

1. **A centred column caps the width.** `kit::column(ui, max, …)` (`crates/studyfrog-ui/src/view/kit.rs:93`)
   centres a column at most `max` points wide. `kit::reading` (`kit.rs:109`) does the same at the reading measure.
   `READING_WIDTH` is 780 (`kit.rs:90`). Replacing the column with `kit_card::spanning_frame` removes the cap.
2. **A card without a width shrinks to its content.** `home_hero::card` (`crates/studyfrog-ui/src/view/home_hero.rs:23`)
   draws a frame and does not set a width, so a card sized by its content is narrower than its row. Callers that
   want full width call `ui.set_width(ui.available_width())` inside the card. Several callers do not.
3. **Scroll bars.** The app reserves 12 points for a floating scroll bar plus a 4 point outer margin
   (`crates/studyfrog-ui/src/theme_apply.rs:70-71`). egui's `ScrollArea` removes that band from the width of its
   content (`egui-0.37.0/src/containers/scroll_area.rs:836-841`). So the content never runs under the bar; a
   full-width panel simply ends at the edge of the reserved band.

## Constraints that shape the fixes

- **The reading measure is a written rule.** `docs/specs/ui-colour-and-type.md:88-94` says prose is never wider than
  the reading measure (70 average characters, `typo::measure`), and that help pages are a centred column of that
  width. Making prose full width (Help pages, the Prompts intro line, Settings and Achievements text) contradicts
  the spec. Panels and cards can expand under the spec; prose cannot. **This is a decision for the owner**, and
  under `docs/rules/` it must be recorded as a DEC before the spec changes. This research does not record one.
- **Line-count baseline.** `scripts/source/baseline.txt` lists `help.rs` (196), `home.rs` (202), `kit.rs` (175),
  `library_table.rs` (229) and `settings.rs` (233) as over the 150-line limit. Their counts may only shrink. Each fix
  below keeps those files at or under their baseline. `kit_card.rs` is 148 lines, so a new helper must not go
  there: it would reach the 150-line limit. The card helper below goes in `home_hero.rs` (131 lines).
- **Helpers reused.** `spanning_frame` (`kit_card.rs:121`) and `filling_frame` (`kit_card.rs:136`) are the width and
  height helpers. A new card helper, `card_spanning`, is proposed in `home_hero.rs`.

## Summary

| ID | Screen | Cause (one line) | Fix (one line) | Risk |
|----|--------|------------------|----------------|------|
| TASK-0324 | Items | `library_table.rs:140` puts the empty message in a top-left label | Centre it with `ui.centered_and_justified` inside the existing `allocate_ui` area | Low: one caller (`items.rs:90`) |
| TASK-0329 | Achievements | `achievements.rs:112` wraps the screen in a 780 pt `kit::column` | Replace with `spanning_frame` (`achievements.rs:111-123`) | Low: the cards already call `set_width` |
| TASK-0330 | Prompts | `prompts_screen.rs:16` wraps the list in an 860 pt `kit::column` | Replace with `spanning_frame` | Medium: prompt and intro prose go past the reading measure (spec decision) |
| TASK-0331 | Settings | `settings.rs:69` uses an 860 pt column, and `card_section` (`settings.rs:79-82`) cards do not set a width | Use `spanning_frame` for the body; add `home_hero::card_spanning` for `card_section` | Medium: all settings tabs change; prose wider than the measure |
| TASK-0332 | Help | `help.rs:59` centres the page in `kit::reading`; `help_tree.rs:33,36,45` cards shrink; no gutter from the scroll bar | Expand the tree cards with `card_spanning`; expand page panels; keep prose at the measure unless the owner decides otherwise; add a gutter | High: conflicts with the reading-measure spec |
| TASK-0333 | Home | `home.rs:176` draws the "first steps" card with a bare `Frame`, which sizes to its text | Wrap it in `spanning_frame` with the same frame | Low: one card |

## TASK-0324

Items, the empty state fills the space and centres its text.

- **Screen and files.** Items view. `crates/studyfrog-ui/src/view/library_table.rs:134-142` (`draw`). The caller is
  `crates/studyfrog-ui/src/view/items.rs:36-93` (`list`): a `home_hero::card`, then an `allocate_ui` sized to the
  available width and to `(available_height - 16).max(260)`, then `library_table::draw`.
- **Cause.** `library_table.rs:140` is a bare `ui.label(text)`, placed at the top left of the allocated area. The
  area itself already has the full size, so only the label's placement is wrong.
- **Proposed fix.** Inside `draw`, replace the label with `ui.centered_and_justified(|ui| ui.label(text));`. The
  allocated area supplies the size; the layout centres the text on both axes. No new helper is needed. The line
  count stays the same (226 today, baseline 229). If another empty state later needs the same behaviour, the
  helper would go in a new file, `view/empty_state.rs`, not in `kit_card.rs`.
- **Risk.** Low. `draw` is called once. The table branch is unchanged. Keep `ui.centered_and_justified` out of the
  unbounded case: `draw` is never called in a scroll area, so the area always has a height.
- **Verify.** A headless test in the style of `tests/library_table.rs` (uses `common::views::harness` and
  `open_model`): with an empty library, query the label "No items here yet." and assert that its rect centre is
  within 2 px of the centre of the list card. Check the matching-search message the same way with a non-empty library
  and an empty filter. Visual check: the Items view with an empty vault, at 390 px and 1600 px wide: the text sits in
  the middle of the card, which fills the window's height.

## TASK-0329

Achievements, tab views expand in X.

- **Screen and files.** `crates/studyfrog-ui/src/view/achievements.rs:90-123` (`draw`); the filter pills are at
  `achievements.rs:22-51`. The filters are the "tabs": All, Global and one per stack (`achievements.rs` and
  `crates/studyfrog-ui/src/achievements.rs`, `visible`).
- **Cause.** `achievements.rs:112` wraps the scroll content in `kit::column(ui, kit::READING_WIDTH, …)`, a 780 pt
  column centred in the window (`kit.rs:90-105`). The group cards (`group_card`, `achievements.rs:70-87`) already call
  `set_width(available_width)`, so they fill the 780 pt column and no more. The filter pills use `horizontal_wrapped`
  over the full width and do not need a change.
- **Proposed fix.** At `achievements.rs:112`, replace `kit::column(ui, kit::READING_WIDTH, |ui| {…})` with
  `crate::view::kit_card::spanning_frame(ui, egui::Frame::new(), |ui| {…})`, the same pattern as
  `reports.rs:78`. The file stays at 124 lines. The unlock reveal and companion card (`games/companion.rs:32`) already
  set width and need no change.
- **Risk.** Low. Only this screen changes. Group cards become wider on wide windows. The open rows' text is short,
  so the reading measure is not at stake.
- **Verify.** A test in the style of `tests/achievements_ui.rs` (the `the_screen_groups_…` test shows the pattern):
  open `Screen::Achievements` at 1200 and 1600 px wide and assert that the width of a group card ("Runs (1 / 1
  unlocked)" caption's card) equals the headline width minus the 12-point bar reservation, within 1 px. It fails
  before the fix at 1600 px (the card is 780 pt). Visual check: each filter (All, Global, a stack) at 390 px and
  1600 px: the cards span the tab, with the same left and right gutter.

## TASK-0330

Prompts, the panels expand in X.

- **Screen and files.** `crates/studyfrog-ui/src/view/prompts_screen.rs:13-17` (the scroll area and the column);
  `crates/studyfrog-ui/src/view/agent_prompts.rs:62-95` (`prompts_tab`: the intro line, the search card, the list);
  `crates/studyfrog-ui/src/view/agent_prompts/entry.rs:34-37` (one card per prompt, with `set_width`).
- **Cause.** `prompts_screen.rs:16` uses `kit::column(ui, 860.0, …)`. The search card (`agent_prompts.rs:65-84`) and
  the prompt cards (`entry.rs:36-37`) take their width from that 860 pt column.
- **Proposed fix.** Replace the column at `prompts_screen.rs:16` with `spanning_frame(ui, egui::Frame::new(), …)`.
  The headline (`prompts_header.rs`) is already full width.
- **Risk.** Medium. The prompt texts and the intro sentence (`agent_prompts.rs:64`) are prose. At full width they go
  past the reading measure, which the spec forbids. Options for the owner: (a) expand the cards and keep the intro
  and the prompt text inside `kit::reading`; (b) expand everything and amend the spec with a DEC. The proposal is (a).
- **Verify.** Test in the style of `tests/rehearse_setup_spanning.rs`: open `Screen::Prompts` at 1200 and 1600 px and
  assert that the search card's width equals the headline's width minus 12 points. Visual check: the card rows at
  390 px and 1600 px; at 1600 px the prompt cards span the window and their text stays readable.

## TASK-0331

Settings, the panels in each tab expand in X.

- **Screen and files.** `crates/studyfrog-ui/src/view/settings.rs:58-82` (`draw` and `card_section`); the tab
  sections are `settings.rs:16-45`, and the sections in other files (`settings_appearance.rs`, `settings_reading.rs`,
  `settings_rehearsal_fsrs.rs`, `settings_files.rs`, `backup.rs`, `subjects.rs`, `diary/settings.rs`).
- **Cause, two parts.**
  1. `settings.rs:69` wraps every tab in `kit::column(ui, 860.0, …)`, so no tab is wider than 860 pt.
  2. `card_section` (`settings.rs:79-82`) calls `home_hero::card(ui, add)` without a width. Its four callers
     (`settings.rs:99`, `113`, `140`, `207`) and the Import and export card shrink to their content. The
     `settings_appearance.rs:24-25` group and the diary and backup cards already call `set_width`; they are fine.
- **Proposed fix.**
  - At `settings.rs:69`, replace the column with `spanning_frame(ui, egui::Frame::new(), …)`. Line count unchanged.
  - Add `home_hero::card_spanning(ui, add)` in `home_hero.rs`, as `spanning_frame(ui, card_frame(ui), add)`. It is
    the card look at full row width. Change `card_section` (`settings.rs:81`) to call it. Each new use is one line,
    so `settings.rs` stays at 233 lines or fewer, and the helper is in `home_hero.rs` (131 lines).
- **Risk.** Medium. Every Settings tab changes. Plain `ui.weak` text in tabs such as Data and Study runs to the full
  width, past the reading measure. The same decision as TASK-0330 applies.
- **Verify.** Test in the style of `tests/settings_tabs.rs`: for each tab (Study, Data, Appearance), at 1200 and 1600
  px, assert that the card width equals the headline width minus 12 points, within 1 px. Visual check: the Study tab
  (Scheduling card) and the Data tab (Import and export card) at 390 px and 1600 px.

## TASK-0332

Help, panels and content expand in X, with more padding from the scroll bar.

- **Screen and files.** `crates/studyfrog-ui/src/view/help.rs:46-61` (`draw`: the tree side panel and the page
  panel); `help.rs:178-196` (`page`); `crates/studyfrog-ui/src/view/help_tree.rs:30-46` (`tree`: the cards).
- **Cause, three parts.**
  1. The tree cards (`help_tree.rs:33`, `36`, `45`) use `home_hero::card` without a width, so each card shrinks to
     its entries. They are inside a 230 pt side panel (`help.rs:14`, `48`). They need `card_spanning`.
  2. The page (`help.rs:59`) is `kit::reading(ui, …)`: a centred column at the reading measure (70 characters,
     `typo::MEASURE_CHARS`, `typo.rs:40`). The spec says help pages are that column
     (`docs/specs/ui-colour-and-type.md:91-92`). This is the conflict: the page's prose cannot expand under the spec.
  3. Padding. The page's scroll area reserves 12 points for its floating bar (`theme_apply.rs:70`). Content runs
     right up to that reserved band, with no inset on either side. `kit::reading` gives a 0 side margin when the
     window is narrower than the measure (`kit.rs:95`), so the text can also touch the edge against the tree panel.
     The task does not say which edge it means; the proposal covers both.
- **Proposed fix.**
  - Tree cards: `home_hero::card_spanning` at `help_tree.rs:33`, `36` and `45`. Line count unchanged.
  - Page: keep prose in `kit::reading` (spec). Expand the panels and blocks that are not prose (code and table
    blocks, the "Copy to my pages" and edit panels) with `spanning_frame`. Add an inset with
    `Frame::new().inner_margin(Margin { left, right, … })` at `help.rs:59`, equal to `rhythm_of(ui).card`, so
    content keeps a gap from both the tree and the bar. `help.rs` is 196 lines and its baseline is 196: any new
    line in `help.rs` must be paid for by a removed one.
  - If the owner wants all page prose at full width, that is a DEC and a spec change; the code change is then
    `spanning_frame` in place of `kit::reading` at `help.rs:59`.
- **Risk.** High. The prose decision is the owner's. `kit::reading` is used in eleven places, so it must not change;
  only `help.rs:59` changes.
- **Verify.** Test in the style of `tests/help_ui.rs`: open `Screen::Help` at 1200 and 1600 px, assert the tree
  cards' width equals the side panel width minus its margins, within 1 px, and that the page's panel inset is
  `rhythm_of(ui).card` on each side. Visual check: the Help screen at 390 px and 1600 px, with the scroll bar shown
  (hover the page to show the floating bar) and with a long page; the gap from the bar and from the tree is visible.

## TASK-0333

Home, the "first steps" panel expands in X.

- **Screen and files.** `crates/studyfrog-ui/src/view/home.rs:174-200` (`tour_card`), called from `home.rs:61-63`
  inside the Home scroll area (`home.rs:51-53`).
- **Cause.** `tour_card` draws its frame with a bare `egui::Frame::new()…show(ui, …)` (`home.rs:176-181`). Without
  a minimum width the frame is only as wide as its text, which is why the panel is narrow.
- **Proposed fix.** Replace `egui::Frame::new().fill(…).stroke(…).corner_radius(10).inner_margin(14).show(ui, |ui| …)`
  with `crate::view::kit_card::spanning_frame(ui, <the same frame>, |ui| …)`. Keep the frame's values, so the look
  does not change. The line count stays at 202 (the baseline). A later tidy-up (use the card look from
  `home_hero.rs`, with its radius and padding tokens) is a separate change: the hard-coded `10` and `14` are a
  known deviation from the design tokens.
- **Risk.** Low. One card. The tour's buttons are in `ui.horizontal` and are unaffected.
- **Verify.** Test in the style of `tests/home.rs` (uses `common::views::harness`): open Home with the tutorial offered
  (`crate::tutorial::offered`), at 1200 and 1600 px, assert that the card's width equals the scroll content width
  (headline width minus 12 points), within 1 px. Visual check: at 390 px and 1600 px, the card spans the row, with
  the buttons under the text.

## Verify only: TASK-0325, TASK-0326, TASK-0328

These three items are in progress. Their code is committed; only the screenshot check is open. The source checks
below were done by reading the code at 47c10d77.

### TASK-0325 (Rehearse setup, 49e6764b)

- **Source.** The setup steps use `spanning_frame`: the step bar and navigation at `crates/studyfrog-ui/src/view/setup.rs:60`,
  the header and steps at `setup.rs:65`. The remaining `kit::column` calls are the memory board (`setup.rs:44`, a
  board, not the setup) and the `scrolled` helper (`setup.rs:114-118`), used only by the mock exam, math and case
  study branches (`setup.rs:31`, `35`, `39`). Those were kept on purpose (commit message). No leftover centred
  column is on the setup path.
- **Visual check.** The Rehearse setup, step "What", at 1600 by 900: the header, the step bar, the form and the Back
  and Next row all span the content area, with the same left and right gutter. The same at 390 by 844: nothing
  horizontally scrolls. The mock exam, math and case study still show the 780 pt column. That is expected.

### TASK-0326 (Homework panels, 810cfeea)

- **Source.** The timetable card and the empty-list card use `card_filling` (`crates/studyfrog-ui/src/view/homework.rs:202`
  and `217`; `home_hero.rs:28-30`), which uses `filling_frame`. The side-by-side layout starts at 640 px
  (`homework.rs:22`, `184`); the stacked layout (`homework.rs:189-195`) keeps the 200 pt timetable scroll area and
  the list as before.
- **Visual check.** At 1600 by 900 with a non-empty list: the timetable card's bottom edge lines up with the list's
  bottom edge, and both reach the bottom of the window. At 1600 by 900 with no homework: the empty-list card fills
  its column to the bottom. At 390 by 844 (stacked): nothing changed from before.

### TASK-0328 (Reports tabs, 47c10d77)

- **Source.** Nine files use `spanning_frame` with `egui::Frame::new()`: `view/reports.rs:78` (Memory),
  `reports_fam.rs:73` (Familiarity), `reports_calibration.rs:29`, `reports_cognitive.rs:31`, `reports_runs.rs:80`,
  `reports_habits.rs:83`, `reports_leeches.rs:156`, `reports_workload.rs:150` and `games/bio.rs:123` (Bio). None of
  the reports tab files still has a `kit::column` or `READING_WIDTH` call (grep). Performance is unchanged, as the
  commit says.
- **Visual check.** Each of the nine tabs at 1600 by 900: the tab's content spans the tab, with no empty border on
  either side. The Performance tab is the reference for the look. At 390 by 844: nothing scrolls sideways. The
  prose in each tab now runs wider than the reading measure: the same spec question as TASK-0330 and TASK-0331
  applies, and the owner should see it on the screenshots.

## Test plan (for the implementation tasks)

- Each fix gets one headless test in `crates/studyfrog-ui/tests/`, named for the item, in the style of
  `kit_card_spanning.rs` and `rehearse_setup_spanning.rs`: render the screen at 1200 and 1600 px, find a panel
  with `query_by_label`, and compare its width (or centre) with the headline width minus the 12-point bar
  reservation. Each test fails before its fix at 1600 px.
- Test files named: `items_empty_state.rs` (TASK-0324), `achievements_spanning.rs` (TASK-0329),
  `prompts_spanning.rs` (TASK-0330), `settings_spanning.rs` (TASK-0331), `help_spanning.rs` (TASK-0332),
  `home_first_steps_spanning.rs` (TASK-0333).
- Gate: `scripts/check.sh` (clippy, the 150-line check and the baseline check). Visual checks are on the owner's
  screen, as the tasks say. A CLI or agent check cannot see layout.

## Not determined from source

- **Which edge TASK-0332 means by "padding from the scroll bar's left edge".** The bar is on the right of the page.
  The source shows content reaching the reserved 12-point band, and a 0 side margin on narrow windows. Confirm on a
  screenshot before the change.
- **Whether the owner accepts prose wider than the reading measure** on Prompts, Settings, Achievements and the Help
  page. The source cannot decide this; the spec says no. Record the decision as a DEC before the code changes.
- **The rendered sizes.** The widths above are from the layout code and the egui source. They were not rendered.
  The test plan above is how to confirm them.
