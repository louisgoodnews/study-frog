//! Prompts: the ready-made conversation starts a client can offer its user, and their arguments.

use serde_json::Value;

use super::McpError;

/// Makes the messages of a prompt from its arguments.
pub type McpPromptFn<C> = fn(&mut C, &Value) -> Result<Vec<McpPromptMessage>, McpError>;

/// An argument of a prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpPromptArgument {
    /// Its name.
    pub name: &'static str,
    /// What it is for.
    pub description: &'static str,
    /// The prompt cannot be made without it.
    pub required: bool,
}

/// One message of a prompt: `user` or `assistant`, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpPromptMessage {
    /// Who says it.
    pub role: &'static str,
    /// What is said.
    pub text: String,
}

/// A ready-made conversation start a client can offer to its user.
#[derive(Debug, Clone, Copy)]
pub struct McpPrompt<C> {
    /// Unique name.
    pub name: &'static str,
    /// What it is for.
    pub description: &'static str,
    /// What it takes.
    pub arguments: &'static [McpPromptArgument],
    /// Make the messages from the arguments.
    pub get: McpPromptFn<C>,
}
