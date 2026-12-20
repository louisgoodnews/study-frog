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
