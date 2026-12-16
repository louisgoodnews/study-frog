//! Generating an exam: asking the model per chunk, judging its questions, and filling the gaps from templates.

use studyfrog_agent::exam_gen::{chunk_system_for_formats, chunk_user, parse_questions};
use studyfrog_rehearsal::curriculum::Chunk;
use studyfrog_rehearsal::curriculum_build::{
    FormatPlan, GeneratedQuestion, accept, assemble, shortfalls, templates,
};
use studyfrog_rehearsal::exam_format::{
    ExamFormatMix, legacy_plan, plan_total, resolve_format_plan,
};

use crate::exam_gen_judge::judge;

use super::plan::{balance, counts_of, missing_plan, per_chunk, to_agent_counts};
use super::types::{Ask, Generated};

/// Make an exam using the legacy 40/30/30 plan across OpenQuestion, CaseScenario, and Calculation.
pub fn generate(
    chunks: &[Chunk],
    total: usize,
    title: &str,
    ask: Option<&mut Ask<'_>>,
) -> Generated {
    generate_with_plan(chunks, legacy_plan(total), title, ask)
}

/// Validate `mix`, resolve exact per-format counts, and generate an exam from `chunks`.
pub fn generate_with_mix(
    chunks: &[Chunk],
    mix: &ExamFormatMix,
    title: &str,
    ask: Option<&mut Ask<'_>>,
) -> Result<Generated, String> {
    let want = resolve_format_plan(mix)?;
    Ok(generate_with_plan(chunks, want, title, ask))
}

/// Generate an exam matching `want` per-format counts from `chunks`.
pub fn generate_with_plan(
    chunks: &[Chunk],
    want: FormatPlan,
    title: &str,
    mut ask: Option<&mut Ask<'_>>,
) -> Generated {
    let _ = accept; // re-checked inside exam_gen_judge::judge
    let mut accepted: Vec<GeneratedQuestion> = Vec::new();
    let mut rejected = Vec::new();
    if let Some(ask) = ask.as_mut() {
        for (chunk, quota) in chunks.iter().zip(per_chunk(want, chunks.len())) {
            if plan_total(&quota) == 0 {
                continue;
            }
            let system = chunk_system_for_formats(to_agent_counts(quota));
            let user = chunk_user(&chunk.topic, &chunk.text);
            match ask(&system, &user).and_then(|reply| parse_questions(&reply)) {
                Ok(raws) => {
                    for raw in raws {
                        judge(raw, chunk, chunks, &mut accepted, &mut rejected);
                    }
                }
                Err(e) => rejected.push(format!("{}: {e}", chunk.topic)),
            }
        }
    }
    let mut chosen = balance(accepted, want);
    let from_model = chosen.len();
    let missing = missing_plan(want, &chosen);
    let fills = templates(chunks, missing);
    let from_templates = fills.len();
    chosen.extend(fills);
    let made = counts_of(&chosen);
    let short = shortfalls(want, made);
    let (exam, keys) = assemble(title, &chosen);
    Generated {
        exam,
        keys,
        from_model,
        from_templates,
        rejected,
        short,
    }
}
