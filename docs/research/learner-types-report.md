# Learner types and modality: evidence report for StudyFrog

Status: research draft, 2026-11-29. Tracks [EPIC-082](../planning/issues/epics/EPIC-082-research-learner-types-and-modality-support.md). It builds on [learning-science](learning-science.md) (retrieval practice, desirable difficulties) and [ui-ux-learning-evidence-report](ui-ux-learning-evidence-report.md) (multimedia design, coherence, signaling, split attention). Those points are not repeated here except where they bear on modality choice.

## 1. Provenance and confidence

- **Primary full texts were not read.** PubMed pages returned only a cookie notice, and no other full text was retrieved. Claims below come from search-result abstracts and secondary summaries unless marked otherwise.
- Tags used:
  - **[S]** secondary summary or abstract, as returned by search; not checked against the full paper.
  - **[U]** from prior knowledge, not re-checked in this session; treat as unverified.
  - **[X]** conflicting or unclear figures; do not quote a number.
- No effect size in this note should enter code, UI copy or docs without reading the original paper.

## 2. The claim: learner types and matched instruction

The "learning styles" claim has three parts: people have a preferred channel (visual, auditory, kinesthetic, and so on); they can be reliably classified; and instruction matched to their channel learns better than mismatched instruction. The third part is the **meshing hypothesis**, and it is the part that matters for a product.

**Assessment: the matched-style benefit is not supported.**

- **Pashler, McDaniel, Rohrer and Bjork (2008), "Learning Styles: Concepts and Evidence", *Psychological Science in the Public Interest* 9(3), 105-119, doi:10.1111/j.1539-6053.2009.01038.x [S].** The review found that people will state preferences when asked, but found almost no studies with the design needed to test the interaction (learner type x instruction method). Its conclusion was that there is no adequate evidence base for using learning-style assessments in general educational practice. The authors also noted that many style variants have never been tested, so the review does not show that every version was rejected.
- **Rogowsky, Calhoun and Tallal (2015), "Matching Learning Style to Instructional Method: Effects on Comprehension", *Journal of Educational Psychology* 107(1), 64-78, doi:10.1037/a0037478 [S].** Adults classified as auditory or visual learners were randomly given an audiobook or an e-text of the same nonfiction. Comprehension was tested immediately and after two weeks. There was no significant match effect at either time point.
- **Rogowsky et al. (2020), "Providing Instruction Based on Students' Learning Style Preferences Does Not Improve Learning", *Frontiers in Psychology*, doi:10.3389/fpsyg.2020.00164, PMID 32116958 [S].** The title reports the same null result in school-aged children. Authors were not confirmed in this session.
- **Krätzig and Arbuthnott (2006), "Perceptual Learning Style and Learning Proficiency: A Test of the Hypothesis", *Journal of Educational Psychology* 98(1), 238-246, doi:10.1037/0022-0663.98.1.238 [S].** Self-assessed style did not correlate with performance on the matching memory test for pictorial, auditory or tactile material. Some results ran against the hypothesis. The authors suggest self-assessment may reflect something other than actual learning experience. This is an intermediate-strength finding, based on a summary.
- **Massa and Mayer (2006), "Testing the ATI hypothesis" [S, citation partly unverified].** The verbalizer-visualizer hypothesis got some support for a choice of help screens in an electronics course. Later reviewers describe overall support for the verbal/visual attribute-treatment interaction as weak.
- **Newton (2015), *Frontiers in Psychology*, doi:10.3389/fpsyg.2015.01908 [S].** This is a perspective piece, not a meta-analysis. It reports that 89% of recent higher-education papers it reviewed endorse learning styles. It shows the belief is widespread in the literature. It does not show the matched benefit.

**Reading.** The matched-style studies that tested the interaction directly (the design that would show a benefit) are few, and the ones that exist do not find it. Null results from small samples are weak evidence on their own, but the pattern is consistent across ages, media and outcome measures, and the review that aggregated the field found no adequate support. The claim should be treated as **not supported** in the product, not as "unproven".

Not verified here: Kratzig and Arbuthnott's exact Study 2 design, and Willingham, Hughes and Dobolyi (2015) and Tardif et al. (2015). Secondary sources cite the first two as evidence against the meshing hypothesis [S], but I could not read them.

## 3. What the evidence does support

These findings are about presentation, and they apply to all learners. They do not depend on learner type.

**Retrieval practice (strong).**
- Adesope, Trevisan and Sundararajan (2017), "Rethinking the Use of Tests: A Meta-Analysis of Practice Testing", *Review of Educational Research* 87(3), 659-701, doi:10.3102/0034654316689306 [S]. Practice tests beat restudy and other comparison conditions. A secondary summary reports 118 articles and 272 effects; this figure was not checked against the paper.
- Dunlosky et al. (2013), *Psychological Science in the Public Interest* 14(1), 4-58, doi:10.1177/1529100612453266 [S]. Rated practice testing and distributed practice as high utility, and rereading, highlighting and summarization as low utility. The monograph was not checked for any mention of learning styles, and this note does not rely on one.
- Roediger and Karpicke (2006), *Psychological Science* 17(3), 249-255 [U]; already cited in [learning-science](learning-science.md).

**Modality effect (moderate to strong, with a condition).**
- Ginns (2005), "Meta-analysis of the modality effect", *Learning and Instruction* 15(4), 313-331 [S]. Based on 43 independent effects. Narration with diagrams beat on-screen text with diagrams for learning, under the stated conditions. The d = 0.72 value that circulates in secondary sources could not be confirmed; do not quote it.
- Wang, Xie and Li (2016), a later meta-analysis of 91 studies [S]. The modality effect appeared mainly under system-paced presentation (reported d of about 0.43 for retention and 0.44 for transfer). It found no reverse effect.
- This is a presentation finding: pacing and what is shown alongside narration matter. It does not say that some people should hear and others should read.

**Multimedia principles (moderate).** Mayer's principles (coherence, signaling, segmenting, and others) have the strongest support for reducing extraneous load. Redundancy and seductive details are the least certain. The full treatment is in [ui-ux-learning-evidence-report](ui-ux-learning-evidence-report.md), section 2. A 2021 meta-analysis of Mayer's corpus reports a small overall effect of about g = 0.37 [S, from an NSF repository record; authorship not confirmed]. Use that figure only after checking the paper.

**Dual coding (moderate, contested in its strength) [U].** Paivio's dual-coding theory predicts that words and matching images, both encoded, can help recall. Multimedia results broadly fit this, but critics argue the effect comes from the content and design rather than from two separate channels. Treat it as a reason to pair text with a diagram where the diagram adds content, not as a guarantee.

**Summary table**

| Claim | Status | Basis |
|---|---|---|
| Matching instruction to a claimed learner type improves learning | **Not supported** | Pashler et al. 2008; Rogowsky et al. 2015 and 2020; Krätzig and Arbuthnott 2006 [S] |
| Learners can be reliably classified by modality preference | **Not supported** (preferences are real; they do not predict benefit) | Pashler et al. 2008 [S]; Krätzig and Arbuthnott 2006 [S] |
| Practice testing beats restudy | **Supported, strong** | Adesope et al. 2017; Dunlosky et al. 2013 [S] |
| Narration with diagrams beats on-screen text with diagrams (system-paced) | **Supported, moderate** | Ginns 2005; Wang et al. 2016 [S] |
| Multimedia principles reduce extraneous load | **Supported, moderate** | Mayer's corpus [S] |
| Dual coding explains multimedia gains | **Contested** | [U] |
| Verbal versus visual attribute-treatment interaction | **Weak; mixed** | Massa and Mayer 2006, and later reviews [S] |

## 4. Modality in StudyFrog today

Features that already use more than one modality, from the existing code and docs:

- **Rehearsal runs** present a prompt and ask for recall before showing the answer (retrieval, the strongest supported principle). Markdown text, cards, image occlusion and the cloze format are alternative presentations of the same item.
- **Match mode** is a spatial/pairing format; it is a retrieval game, not a different channel.
- **PDF viewer** (EPIC-084) and **voice** (EPIC-083, planned) would add audio and page-based presentation.
- **Reports** present numbers in charts and text.

Nothing in the app currently lets a user choose a presentation for an item, and nothing measures which choice helps them.

## 5. Strategy: user-chosen modality without matched-style claims

**Principle.** The app offers choices; it never assigns a learner type, never labels a user, and never claims that a chosen modality helps them. Any benefit is tested on the user's own results and shown with uncertainty.

**Features**
1. **Presentation choice per deck or item type.** The user picks text-first, text with a diagram, or audio (when EPIC-083 lands). The choice is a setting, not a label. Default is the current behaviour.
2. **Rehearsal format choice.** Flip (recall), typed answer, cloze or match. All are retrieval practice, so the choice does not trade away the strongest supported effect.
3. **Pacing control** for any narrated or audio presentation, since the modality effect depends on system pacing.

**What the user chooses:** presentation per deck or type, rehearsal format per session, and whether to take part in the comparison below. Preference is recorded separately from outcome: a user may like a format that does not help them.

**What is measured (opt-in only):**
- Randomised format assignment across items of the same deck (counterbalanced, seeded and logged), so that format is not confounded with content difficulty.
- First-try accuracy per format (already captured by the match debrief).
- Delayed recall at the scheduled review (the FSRS data already exists).
- Time per item and self-reported preference, kept as separate series.

**What is reported:** a per-user comparison only when there are enough items per arm; show the difference with its interval and say "for your items, so far". Never show "your learning style is X". Below the sample threshold, show nothing about benefit.

**Limits to state in the UI and docs**
- Results describe one user's items and can be confounded by item difficulty even with randomisation.
- Preference is not evidence of benefit.
- The matched-style claim is not supported by the literature.

## 6. Open questions

- Which modalities are in scope for v1.0.0, and which wait? Voice (EPIC-083) and PDF (EPIC-084) timing decide this. The owner should decide; this note does not.
- What minimum sample per arm should the comparison require? Needs a power check on typical review volumes.
- Should the comparison run by default or be opt-in? This note proposes opt-in.

## 7. Sources

Primary or standards: none read in full this session.

Secondary (search-result abstracts and summaries, not checked against originals):
- Pashler, H., McDaniel, M., Rohrer, D., & Bjork, R. (2008). Learning styles: Concepts and evidence. *Psychological Science in the Public Interest*, 9(3), 105-119. doi:10.1111/j.1539-6053.2009.01038.x
- Rogowsky, B. A., Calhoun, B. M., & Tallal, P. (2015). Matching learning style to instructional method: Effects on comprehension. *Journal of Educational Psychology*, 107(1), 64-78. doi:10.1037/a0037478
- Rogowsky et al. (2020). Providing instruction based on students' learning style preferences does not improve learning. *Frontiers in Psychology*. doi:10.3389/fpsyg.2020.00164 (authors not confirmed)
- Krätzig, G. P., & Arbuthnott, K. D. (2006). Perceptual learning style and learning proficiency: A test of the hypothesis. *Journal of Educational Psychology*, 98(1), 238-246. doi:10.1037/0022-0663.98.1.238
- Massa, L. J., & Mayer, R. E. (2006). Testing the ATI hypothesis (as cited in later reviews; full citation not confirmed).
- Newton, P. M. (2015). The learning styles myth is thriving in higher education. *Frontiers in Psychology*. doi:10.3389/fpsyg.2015.01908
- Adesope, O. O., Trevisan, D. A., & Sundararajan, N. (2017). Rethinking the use of tests: A meta-analysis of practice testing. *Review of Educational Research*, 87(3), 659-701. doi:10.3102/0034654316689306
- Dunlosky, J., Rawson, K. A., Marsh, E. J., Nathan, M. J., & Willingham, D. T. (2013). Improving students' learning with effective learning techniques. *Psychological Science in the Public Interest*, 14(1), 4-58. doi:10.1177/1529100612453266
- Ginns, P. (2005). Meta-analysis of the modality effect. *Learning and Instruction*, 15(4), 313-331.
- Wang, Xie and Li (2016), meta-analysis of the modality effect, 91 studies (full citation not confirmed).
- Mayer, R. E. (2021) multimedia meta-analysis, via an NSF repository record and secondary tables (authorship not confirmed).
- Roediger, H. L., & Karpicke, J. D. (2006). *Psychological Science*, 17(3), 249-255 [U].
- Paivio, A. (1971/1986), dual coding theory [U].

Not verified in this session: Willingham, Hughes and Dobolyi (2015); Tardif et al. (2015), *Neuron*; Kratzig and Arbuthnott's Study 2 design.
