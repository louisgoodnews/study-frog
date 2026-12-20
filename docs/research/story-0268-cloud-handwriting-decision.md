# STORY-0268: opt-in cloud handwriting recognition, yes or no

Date: 2026-12-20. Agent: AGT-232 (research). Item: STORY-0268 (backlog, EPIC-084). Method: reading and grep only;
nothing was built, compiled or tested (DEC-0087). No web source was needed: every rule below is in this repository.

## Decision

**No. Do not implement STORY-0268.** Recommend the coordinator asks the owner to close it as `wont-do` for 1.0.0, with
the reason in section 2. Local recognition remains the only recogniser path (DEC-0012 step 2 and 3, DEC-0090). Cloud
recognition can be reopened later as a new story, but only after an ADR 0009 amendment (section 4).

This is not a finding that the provider rules forbid cloud recognition. ADR 0009 allows a remote provider with consent,
a timeout and no silent retry. The blocker is that the story's own constraints leave no provider that can receive ink.

## 1. What the rules say

- **ADR 0009 Decision 1:** providers are plain data, one function per protocol (`ollama`, `openai-compatible`,
  `anthropic`). Decision 4: a remote provider is off until the user turns it on and sees in words what text is sent.
  Decision 6: every call has a timeout, errors are shown in words, nothing is retried silently.
- **`docs/specs/agent.md` (Connections and Wire):** `protocol` is `ollama`, `openai` or `anthropic`. The wire is a
  non-streaming chat request (`/api/chat`, `/v1/chat/completions`, `/v1/messages`, and Gemini and DeepSeek in the wire
  list). The request carries text from the vault. The spec limits are 30 000 characters per request and 3 000 per item.
  A remote connection is refused until the user ticks "Allow sending text from my vault".
- **`crates/studyfrog-agent`:** no image or base64 input path exists (grep for `image`, `base64`, `vision` finds nothing
  relevant). Every provider call in the crate is a text conversation.
- **STORY-0268 constraints:** the cloud recogniser must use a provider the assistant "already accepts for remote use",
  and "this story adds no new provider". Providers come from `providers.toml`, with no new key store.
- **DEC-0012 step 4:** cloud is last. It starts only after the owner accepts a recogniser, confirms ADR 0009 applies to
  recognition, and answers the localhost question. None of these three is answered (EPIC-084 notes, STORY-0268 open
  questions, DEC-0049 item (f)).

## 2. Why no

1. **No accepted provider can recognise handwriting.** The three protocols are text chat. An ink page or a line image is
   not text, so sending it needs an image-capable request that no protocol has. Adding one changes the wire layer and
   the consent wording, which is ADR 0009 scope, not a story-level change.
2. **The only cloud OCR services are new providers.** Azure AI Vision Read and Google Cloud Vision (the options in
   `docs/research/pdf-ink-and-recognition.md` section 4.2 and `handwriting-options.md` section 3.10) are not in
   `providers.toml` and are not in the spec's protocol list. Taking either would break the story's "no new provider"
   rule.
3. **The consent cannot be fully written yet.** Google's handwriting page states no retention or data-use terms (research
   note section 4.2), and the Azure terms were not read in full. The consent screen must name what is sent; it cannot
   honestly name how long the provider keeps it.
4. **No local baseline.** The local recogniser is unmeasured (DEC-0090: measurement of the German TrOCR fine-tune is
   pending, and the owner's samples are not in). A cloud option has nothing to be compared against, and DEC-0012's sequence
   puts cloud last for that reason.
5. **Cost against value.** Local recognition is the epic's default and its acceptance criterion 4. A cloud path adds a
   second recogniser, a consent screen, a secrets path for keys, timeouts, and failure UI, for a feature no current
   provider can deliver.

## 3. What the story would need, if the owner reopens it

Recorded so that a later decision starts from the same facts. None of this is decided.

- **Consent screen (ADR 0009 Decision 4 applied to ink).** Off by default. A separate tick, not the text permission:
  "Allow sending handwriting from my notes". The screen shows the recogniser name, its host, the page number, the stroke
  count, the point count, or the rendered line count, and the byte estimate, in the same style as "Working the vault".
  It states that the PDF file and other pages are never sent. It states the provider's retention terms, or says that
  they are not known. A press on Send is needed for a remote provider.
- **Data sent.** Only the strokes of the selected page or selection (`name.pdf.ink.toml` points), or the rendered line
  images, per the provider's protocol. Never the PDF file, never other pages, never a key.
- **What is stored.** The converted note's front matter names the recogniser (for example `recogniser: cloud:<name>`).
  The request log holds time, connection, host and status, as `logs/agent.log` already does (spec, Connections). No text,
  no image and no key goes to the log. The stroke sidecar is not changed.
- **Keys.** Only in `secrets.toml` (mode 0600), as ADR 0009 Decision 2 says. The test "no key in the vault or the stroke
  file" stands.
- **How it is turned off.** A settings switch. Off means no request at all (a test that counts outgoing calls). Turning
  it off removes the Send button. Existing notes keep their recogniser name.
- **Failure path.** A timeout (the spec's 180 s is the upper bound; a page budget needs measurement first), an error
  message in words, no silent retry, and a button "Recognise locally" or "Type the text". Both are presses. The
  manual-entry path of DEC-0090 is always there; nothing is saved until the user presses Save.
- **Localhost.** A model server on `localhost` follows ADR 0009's local rule (no consent screen). That is still a text
  protocol, so it does not help recognition by itself. The owner's answer on the localhost question is still needed.

## 4. First slice

Not applicable while the decision is No. If the owner reverses it, the first slice is an ADR 0009 amendment that adds an
image-capable request to one existing protocol, with a test that the consent screen lists the image bytes, and a
measured local baseline to compare against. It is not the cloud recogniser itself.

## 5. Change list

Recommended to the coordinator (not done by this agent, per the brief and CONTRACT section 9):

1. Record a DECISION that STORY-0268 is `wont-do` for 1.0.0 with the reason in section 2 (coordinator, under
   `docs/rules/documentation.md#decisions`). The planning status change is the coordinator's.
2. Note in EPIC-084 that cloud recognition is not offered in 1.0.0. Criterion 4 ("cloud is opt-in") stays true.
3. Optional cleanup, for the owner: `docs/adr/0009` calls the protocol `openai-compatible`, while `docs/specs/agent.md`
   says `openai`, and the spec's wire list includes Gemini and DeepSeek, which the protocol list does not. Not related to
   this decision, but found during the reading.

Changed by this agent: this file only (`docs/research/story-0268-cloud-handwriting-decision.md`), plus a forum entry.
No planning, decision, rule, check or code file was edited.
