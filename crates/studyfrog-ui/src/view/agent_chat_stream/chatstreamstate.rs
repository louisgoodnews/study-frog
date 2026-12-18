use super::*;

/// Streaming buffer and animation state for the chat assistant view.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChatStreamState {
    /// Whether token streaming is currently active.
    pub is_streaming: bool,
    /// Whether the model is currently in prefill or vault retrieval reasoning.
    pub is_thinking: bool,
    /// Accumulated text buffer of generated tokens.
    pub buffer: String,
    /// Error message if token generation failed.
    pub error: Option<String>,
}

/// Creates a new, blank [`ChatStreamState`].
pub fn new_chat_stream_state() -> ChatStreamState {
    ChatStreamState {
        is_streaming: false,
        is_thinking: false,
        buffer: String::new(),
        error: None,
    }
}

/// Resets a [`ChatStreamState`] to empty and inactive.
pub fn clear_chat_stream(state: &mut ChatStreamState) {
    state.is_streaming = false;
    state.is_thinking = false;
    state.buffer.clear();
    state.error = None;
}

/// Returns whether the stream is actively generating or reasoning.
pub fn is_stream_active(state: &ChatStreamState) -> bool {
    state.is_streaming || state.is_thinking
}

/// Returns the currently accumulated text buffer.
pub fn stream_text(state: &ChatStreamState) -> &str {
    &state.buffer
}

/// Updates the streaming buffer state upon receiving a new [`StreamChunk`].
pub fn apply_stream_chunk(state: &mut ChatStreamState, chunk: StreamChunk) {
    match chunk {
        StreamChunk::Thinking(_msg) => {
            state.is_streaming = true;
            state.is_thinking = true;
            state.error = None;
        }
        StreamChunk::Token(token) => {
            state.is_streaming = true;
            // The first token chunk seamlessly terminates the prefill thinking indicator
            state.is_thinking = false;
            state.error = None;
            state.buffer.push_str(&token);
        }
        StreamChunk::Complete(final_text) => {
            state.is_streaming = false;
            state.is_thinking = false;
            if !final_text.is_empty() && state.buffer.is_empty() {
                state.buffer = final_text;
            }
        }
        StreamChunk::Error(err) => {
            state.is_streaming = false;
            state.is_thinking = false;
            state.error = Some(err);
        }
    }
}
