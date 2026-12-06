//! Fetches one speech offer into its folder under the models folder, after the user's confirmation (STORY-0321,
//! STORY-0325). An archive offer is unpacked into the same folder once its file has passed the digest check (DEC-0041).

use std::path::Path;

use crate::model_fetch::fetch_confirmed;
use crate::runtime_unpack::unpack_archive;
use crate::speech_plan::SpeechPlan;

/// Fetches `offer` into `models_dir/<its folder>` when `confirmed` is true. Nothing is contacted when it is false.
/// For an archive offer the archive is unpacked there after its digest is checked.
pub fn fetch_speech_offer(
    offer: &SpeechPlan,
    models_dir: &Path,
    confirmed: bool,
) -> Result<(), String> {
    let dir = models_dir.join(offer.folder);
    fetch_confirmed(&offer.plan, &dir, |_| confirmed, |_, _| {})?;
    if !offer.archive {
        return Ok(());
    }
    for file in &offer.plan.files {
        unpack_archive(&dir.join(&file.name), &dir)?;
    }
    Ok(())
}
