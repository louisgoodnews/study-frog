# English source catalogue, area "common". Keys are named by role, not by their English text.
app-name = StudyFrog
common-ok = OK
common-cancel = Cancel
common-greeting = Hello, { $name }!
settings-language-title = Language
settings-language-auto = Follow the system language
common-hint-label = Hint (optional, Markdown)

# The assistant's questions in the prompt run (TASK-0373).
agent-ask-heading = The assistant's questions
agent-ask-answer-label = Your answer
agent-ask-answer-placeholder = Answer the questions here.
agent-ask-send = Send answer
agent-ask-send-hint = Shows what will be sent; nothing is sent until you press Send.
agent-ask-answers-left = { $left } answers left.
agent-ask-write-now = Write the file now
agent-ask-write-now-hint = Asks the assistant to write the file with what it has. Shown before it is sent.
# The trash section of the settings screen (STORY-0327).
trash-title = Trash
trash-hint = Deleted items wait here for 30 days, then they are deleted for good. Restore brings one back where it was.
trash-empty-state = The trash is empty.
trash-days-left = { $days } days left
trash-deleted-on = Deleted on { $date }
trash-restore = Restore
trash-restore-hint = Puts this item back where it was.
trash-delete-now = Delete for good
trash-delete-now-hint = Deletes this item for good now. This cannot be undone.
trash-restore-named = Restore { $item }
trash-delete-now-named = Delete { $item } for good
trash-empty = Empty trash…
trash-empty-hint = Deletes every item in the trash for good.
trash-empty-ask = Delete everything in the trash for good? This cannot be undone.
trash-empty-confirm = Empty trash
trash-failed = The trash could not be changed: { $error }

# The hint of a rehearsal item and the rating names it uses (STORY-0326).
hint-toggle = Hint
hint-saved-as = Saved as { $rating }
hint-opened = Hint opened
hint-review = Hint opened: rated { $pressed }, saved as { $saved }
hint-changed-note = The rating was saved as you chose. A hint lowers the rating only for the rating pressed during rehearsal.
rating-again = Again
rating-hard = Hard
rating-good = Good
rating-easy = Easy

# The hint section of the memory reports (STORY-0326).
reports-hints-title = Hints
reports-hints-none = No hint has been opened in a review yet.
reports-hints-summary = { $hinted } of { $reviews } reviews had their hint opened.
reports-hints-retention = Recall by interval, without a hint and with one
reports-hints-plain = no hint: { $rate } of { $n }
reports-hints-hinted = hint opened: { $rate } of { $n }
reports-hints-weekly = Hint use by stack, in recent weeks
reports-hints-week = { $stack }, { $weeks } weeks ago: { $hinted } of { $reviews } hinted
reports-hints-most = Items that most often needed a hint
reports-hints-item = { $title }: hinted { $hinted } of { $reviews }, familiarity { $percent }
reports-hints-item-new = { $title }: hinted { $hinted } of { $reviews }, no familiarity yet
reports-hints-opened = Median answer { $answer }; the hint was opened after a median of { $hint } ({ $n } openings)
reports-hints-opened-none = No hint has been opened in a run yet.
# The speech-to-text failures (STORY-0322). Each key is also in registry/speech.rs with the same English text.
speech-stt-no-model = No speech-to-text model is installed.
speech-stt-audio-missing = The recording is missing: { $path }
speech-stt-start-dll = A DLL the speech runtime needs was not found, so it cannot load. Its folder may not be on PATH, or the runtime is incomplete ({ $reason }).
speech-stt-start-not-found = The speech runtime program was not found: { $reason }
speech-stt-start-failed = The speech runtime could not start: { $reason }
speech-stt-exit-code = The speech runtime failed (exit code { $code }): { $line }
speech-stt-exit-code-quiet = The speech runtime failed (exit code { $code }) and printed no error text.
speech-stt-signal = The speech runtime failed (no exit code, it was ended by a signal): { $line }
speech-stt-signal-quiet = The speech runtime failed (no exit code, it was ended by a signal) and printed no error text.
speech-stt-no-transcript = The speech runtime printed no transcript.
# Picture placeholders in Markdown text (EPIC-093). The name is the alt text, or the path when there is none.
picture-named = [picture: { $name }]
picture-loading = [loading picture: { $name }]
picture-failed = [picture: { $name } could not be shown]
picture-outside-hint = Only pictures inside the vault are shown.
picture-outside-text = [picture: { $path }] Only pictures inside the vault are shown.
picture-rotate-right = Save a copy turned right
picture-rotate-left = Save a copy turned left
picture-crop = Crop the picture
picture-crop-hint = Drag over the picture to choose the part to keep.
picture-crop-confirm = Save a cropped copy
picture-crop-cancel = Cancel
# The first-use voice notice (DEC-0101 item 7, EPIC-083). Each key is also in registry/speech.rs with the same English text.
speech-notice-heading = Voice: a first-use notice
speech-notice-recorded = While you hold the speak button, StudyFrog records your voice from the microphone. The recording is deleted once it is transcribed.
speech-notice-location = Your voice is processed on this computer, and read-aloud speech is made here too. Nothing is sent to a remote service.
speech-notice-no-id = StudyFrog does not identify who is speaking and makes no voiceprint.
speech-notice-remote = A remote speech service would need your explicit opt-in first. None is used.
speech-notice-ok = I understand
# Prompt graph faults (EPIC-095). Each key is also in registry/prompt_graph.rs with the same English text.
prompt-graph-empty-id = A node has no id.
prompt-graph-duplicate-id = Two nodes share the id { $node }.
prompt-graph-unknown-node = An edge names the node { $node }, which the graph does not have.
prompt-graph-unknown-port = The node { $node } has no port { $port }.
prompt-graph-incompatible-ports = { $from } and { $to } have ports of different types, so they cannot be joined.
prompt-graph-input-taken = Two edges feed the same input of { $node }.
prompt-graph-cycle = The edges form a loop, so the prompt would never finish.
prompt-graph-unknown-library-prompt = The prompt library has no prompt named { $id }.
prompt-graph-condition-needs-rule = The condition { $node } needs a rule: a condition cannot hold a library prompt or text.
prompt-graph-rule-on-non-condition = { $node } holds a rule, but only a condition can.
prompt-graph-no-trigger = The prompt has no trigger, so nothing starts it.
prompt-graph-unreachable = { $node } is not reached from a trigger, so it would be left out of the prompt.
prompt-graph-unknown-option = { $node } picks { $option } for { $key }, which the library does not offer.
prompt-graph-branch-needed = The condition { $node } has no file to check its rule against, and no branch was picked.

# Running a prompt graph from the prompt run (EPIC-095 slice 5).
graph-run-heading = Run a prompt graph
graph-run-path-label = Graph file (TOML)
graph-run-path-hint = /path/to/graph.toml
graph-run-load = Load graph
graph-run-load-hint = Reads the graph file. It runs with the file to attach, if there is one.
graph-run-loaded = Graph: { $name }
graph-run-branch-needed = No file is attached: choose the branch of the condition { $node }.
graph-run-branch-first = First branch
graph-run-branch-second = Second branch
graph-run-no-path = Choose a graph file first.
graph-run-no-graph = Load a graph first.

# The Library and Builder switch of the Prompts screen, and the read-only canvas of the Builder (EPIC-095 slice 3).
prompts-part-library = Library
prompts-part-builder = Builder
graph-canvas-empty = No prompt graph is loaded. Load a graph file in the Library view, then open the Builder.
graph-canvas-hint = Drag empty space to pan, scroll to zoom.
graph-canvas-kind-trigger = Trigger
graph-canvas-kind-action = Action
graph-canvas-kind-condition = Condition
graph-canvas-kind-task = Task
graph-canvas-blank-empty = Empty text
graph-canvas-rule-code = Source code
graph-canvas-rule-markdown = Markdown
graph-canvas-rule-pdf = PDF
graph-canvas-rule-csv = CSV table
graph-canvas-rule-other = Other file

# The palette, the hint and the refusal of the Builder's editing (EPIC-095 slice 4).
graph-edit-add = Add a node
graph-edit-source-library = Library prompt
graph-edit-source-blank = Own text
graph-edit-blank-hint = Type the text of the node
graph-edit-hint = Drag a title to move a node. Drag from an output dot to an input dot to connect them.
graph-edit-refused = The change was not made. { $why }

# The Builder's saved prompts: save, open and rename (EPIC-095 slice 7).
prompt-file-name-label = Name
prompt-file-name-hint = The name of the saved prompt
prompt-file-save = Save
prompt-file-save-hint = Saves the graph in the prompts folder under the name above, or under its own name when the box is empty.
prompt-file-open = Open a saved prompt
prompt-file-none = No saved prompts yet.
prompt-file-rename = Rename
prompt-file-rename-hint = Renames the open saved prompt to the name above.
prompt-file-discard = Discard changes and open
prompt-file-saved = Saved as { $name }.
prompt-file-opened = Opened { $name }.
prompt-file-renamed = Renamed to { $name }.
prompt-file-name-empty = Give the prompt a name first.
prompt-file-name-not-file = { $name } cannot be a file name.
prompt-file-name-builtin = { $name } is a built-in prompt, so it cannot be changed.
prompt-file-name-taken = A saved prompt named { $name } already exists.
prompt-file-failed = The change was not made. { $why }
prompt-file-no-home = No home folder is known, so saved prompts cannot be read or written.
prompt-file-no-graph = There is no graph to save. Load or open one first.
prompt-file-no-open = Open a saved prompt before renaming it.
prompt-file-rename-unsaved = Save the graph before renaming the prompt.
prompt-file-unsaved = The graph has unsaved changes. Choose the prompt again to discard them.

graph-edit-delete = Delete the selection
graph-edit-undo = Undo
graph-edit-select-hint = Click a node or an edge to select it. Delete removes the selection; Ctrl+Z undoes the last change.
graph-edit-no-trigger = The graph has no trigger, so it cannot run until one is added. It can still be saved as a draft.

speech-notice-ok-hint = Confirms you have read this notice.
graph-run-branch-first-hint = Takes the first branch of the condition for this run.
graph-run-branch-second-hint = Takes the second branch of the condition for this run.
picture-rotate-right-hint = Saves a copy of the picture turned a quarter turn to the right. The original is kept.
picture-rotate-left-hint = Saves a copy of the picture turned a quarter turn to the left. The original is kept.
picture-crop-confirm-hint = Saves the chosen part as a new copy. The original is kept.
picture-crop-cancel-hint = Ends the crop without saving anything.
graph-edit-add-hint = Adds a node of this kind to the graph, from the source chosen beside it.
graph-edit-add-condition-hint = Adds a condition that checks the file type chosen beside it.
graph-edit-undo-hint = Undoes the last change to the graph. Ctrl+Z does the same.
trash-empty-cancel-hint = Keeps the trash as it is.

# Push-to-talk, microphone, and speech model chooser (EPIC-083).
speech-mic-dir-failed = the recording folder could not be made: { $reason }
speech-mic-unavailable = the recorder is unavailable
speech-mic-not-started = no recording was started
speech-mic-stopped = the recording stopped unexpectedly
speech-mic-device = no microphone is available
speech-mic-format = the microphone could not be opened: unsupported sample format { $format }
speech-mic-stream = the microphone could not be opened: { $reason }
speech-mic-save = the recording could not be saved: { $reason }
speech-ptt-no-folders = the application folders are not known
speech-ptt-hold-button = Hold to speak
speech-ptt-hold-hint = Hold the button and speak your answer; release it to transcribe.
speech-ptt-recording = Recording. Release the button to transcribe.
speech-ptt-transcribing = Transcribing your answer.
speech-ptt-transcribed = Transcribed. { $status }
speech-ptt-too-short = The recording was too short, so nothing was transcribed.
speech-ptt-failed = Speech failed: { $message }
speech-answer-label = Your answer
speech-answer-placeholder = type your answer
speech-answer-submit = Submit answer
speech-answer-submit-hint = Checks your typed answer.
speech-no-model = No speech model is downloaded yet. Download one in the setup, then it is used here.
speech-in-use = Using { $model }.
speech-in-use-fallback = Using { $model }. The model you chose could not load, so the fallback is in use.
speech-chooser-heading = Speech-to-text model
speech-chooser-subtitle = Choose the model that suits your computer and connection. Choosing downloads nothing.
speech-chooser-open-setup = Open setup for speech downloads…
speech-chooser-answer-time = Answer time for 10 seconds of speech: { $value }
speech-chooser-download = Download: { $value }
speech-chooser-accuracy = Accuracy: { $value }
speech-chooser-memory = Memory: { $value }
speech-chooser-licence = Licence: { $value }
speech-choice-parakeet-name = Parakeet TDT v3
speech-choice-parakeet-title = Parakeet TDT v3 (recommended)
speech-choice-parakeet-answer-time = About 1 to 2 seconds
speech-choice-parakeet-download = About 671 MB
speech-choice-parakeet-accuracy = Equal to Whisper within this sample (German 4 errors, English 8 errors in about 6 clips). The sample is too small to tell them apart.
speech-choice-parakeet-memory = Not yet measured on Windows
speech-choice-parakeet-licence = Attribution to NVIDIA is shown in the app (CC-BY-4.0)
speech-choice-whisper-name = Whisper small
speech-choice-whisper-title = Whisper small (alternative)
speech-choice-whisper-answer-time = About 5 seconds
speech-choice-whisper-download = About 375 MB
speech-choice-whisper-accuracy = Equal to Parakeet within this sample (German 3 errors, English 9 errors in about 6 clips). The sample is too small to tell them apart.
speech-choice-whisper-memory = About 0.96 GB on Windows, measured another way, so not comparable with Parakeet
speech-choice-whisper-licence = MIT code; the attribution notice is shown in the app

# Image editor resize, annotation, and edited-copy controls (EPIC-094).
picture-edit-actions = Edit picture…
picture-resize = Resize the picture
picture-resize-hint = Saves a resized copy of the picture. The original is kept.
picture-resize-width = Width (px)
picture-resize-height = Height (px)
picture-resize-keep-aspect = Keep proportions
picture-resize-filter-lanczos = Smooth (Lanczos)
picture-resize-filter-nearest = Sharp pixels (nearest)
picture-resize-confirm = Save a resized copy
picture-annotate = Annotate a copy
picture-annotate-hint = Draw boxes, arrows, or text labels, then save a copy. The original is kept.
picture-annotate-box = Box
picture-annotate-arrow = Arrow
picture-annotate-text = Text
picture-annotate-label = Label
picture-annotate-undo = Undo mark
picture-annotate-clear = Clear marks
picture-annotate-confirm = Save annotated copy
picture-use-copy = Use this copy in the open item
picture-edited-notice = Saved copy: { $path }
speech-chooser-open-setup-hint = Opens the setup wizard to download speech models.
picture-edit-actions-hint = Opens crop, rotate, resize, and annotate actions for this picture.
picture-resize-save-hint = Saves a resized copy of the picture in the vault.
picture-resize-cancel-hint = Closes resize mode without saving.
picture-annotate-undo-hint = Removes the last mark you added.
picture-annotate-clear-hint = Clears all marks on the picture.
picture-annotate-save-hint = Saves a new marked copy of the picture in the vault.
picture-annotate-cancel-hint = Closes annotation mode without saving.
picture-use-copy-hint = Replaces the picture path in the open item editor with this edited copy.
picture-add-failed = Could not add the picture: { $error }

# Read-aloud speech status and errors (EPIC-083).
speech-read-english-only = Read aloud is English only for now
speech-read-no-voice = Read aloud needs the English voice, which is not installed. Install it in the setup wizard's speech section.
speech-read-bad-text = There is no English text to read.
speech-read-failed = Read aloud failed: { $reason }
speech-read-wav-unreadable = Read aloud failed: the runtime wrote an unreadable file.
speech-read-no-audio-error = No audio output is available ({ $error }).
speech-read-no-audio = No audio output is available.
speech-read-no-folders = The application folders are not known.
speech-read-models-folder = the models folder

prompt-file-delete = Delete
prompt-file-delete-hint = Deletes the open saved prompt from the prompts folder.
prompt-file-delete-confirm = Confirm delete
prompt-file-deleted = Deleted { $name }.
prompt-file-export = Export .md
prompt-file-export-hint = Exports the compiled prompt as a Markdown file to a folder you choose.
prompt-file-exported = Exported { $name }.md.
prompt-file-export-cancelled = Export cancelled.
