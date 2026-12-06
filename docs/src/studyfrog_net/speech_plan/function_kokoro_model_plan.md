# `kokoro_model_plan`

- **Kind:** function
- **Crate:** `studyfrog_net`
- **Source:** `src/speech_plan.rs:37`
- **Visibility:** `pub`

## Purpose

The Kokoro English voice: `model.onnx`, `voices.bin`, `tokens.txt` and `lexicon-us-en.txt` from the sherpa-onnx
export, the four files the loader in `studyfrog-speech` reads. The `espeak-ng-data` folder is not in this plan
(DEC-0031). Sizes and digests match the Hugging Face LFS records and the spike's extracted copy.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
