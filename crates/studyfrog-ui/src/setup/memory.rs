//! Memory mode on the rehearse screen: the game's state and its pure update. The engine
//! ([`studyfrog_rehearsal::memory`]) decides the rules; this module keeps the session on screen,
//! starts it from the open stack with the chosen timing, and feeds it the clock. No egui, no I/O.
//! The game's steps are in `memory/game.rs`.
use studyfrog_rehearsal::memory_summary::MemoryTimer;

use crate::effect::Effect;
use crate::setup::stack_source::{StackSource, stack_source};
use crate::state::{Selection, State};

mod game;

/// The most pairs in one game (a 4 x 4 grid of cards).
pub const MAX_PAIRS: usize = 8;
/// How long a mismatched pair stays face up, in milliseconds.
pub const MISMATCH_MS: u64 = 900;

/// Messages of the memory game.
#[derive(Debug, Clone, PartialEq)]
pub enum MemoryMsg {
    /// Start a game from the stack ticked in the What step, or else the open one, with the chosen timing.
    Start,
    /// Start a game from this stack (the stack page's action).
    StartStack(String),
    /// Play the same stack again (the end of a game).
    Again,
    /// Choose the timing of the next game.
    Mode(MemoryTimer),
    /// The cards of the stack, as (front, back), or why they could not be read.
    Loaded(Result<Vec<(String, String)>, String>),
    /// A card was pressed.
    Flip(usize),
    /// A frame passed: move the clock on.
    Clock,
    /// The game is closed.
    Close,
}

/// The memory game on screen. `session` is `None` while the cards load or when loading failed.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MemoryUi {
    /// The game in progress or finished.
    pub session: Option<studyfrog_rehearsal::memory::MemorySession>,
    /// The cards are being read.
    pub loading: bool,
    /// Why the game could not start.
    pub error: Option<String>,
    /// The wall clock (Unix ms) when the game started; the clock counts from here.
    pub started_ms: i64,
    /// The timing of this game.
    pub timer: MemoryTimer,
    /// The stack this game is played with (empty for the inbox), for its record.
    pub stack: String,
    /// The best time before this game started, in milliseconds.
    pub prior_best_ms: Option<u64>,
    /// Whether this game's time has been counted towards the best.
    pub recorded: bool,
}

/// Handle a memory message. Every change is applied in place by [`apply`].
pub fn update(state: State, msg: MemoryMsg) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = apply(&mut state, msg);
    (state, fx)
}

/// Applies a memory message to the state in place and returns its effects.
pub fn apply(state: &mut State, msg: MemoryMsg) -> Vec<Effect> {
    match msg {
        MemoryMsg::Start => {
            let source = stack_source(state);
            game::start(state, source)
        }
        MemoryMsg::StartStack(folder) => {
            state.browser.selection = Selection::Stack(folder.clone());
            game::start(state, StackSource::Stack(folder))
        }
        MemoryMsg::Again => {
            let source = match state.rehearse.memory.as_ref().map(|m| m.stack.clone()) {
                Some(stack) if stack.is_empty() => StackSource::Inbox,
                Some(stack) => StackSource::Stack(stack),
                None => StackSource::Nothing,
            };
            game::start(state, source)
        }
        MemoryMsg::Mode(timer) => {
            state.rehearse.memory_timer = timer;
            Vec::new()
        }
        MemoryMsg::Loaded(result) => {
            super::memory_deck::loaded(state, result);
            Vec::new()
        }
        MemoryMsg::Flip(idx) => game::flip(state, idx),
        MemoryMsg::Clock => game::clock(state),
        MemoryMsg::Close => {
            state.rehearse.memory = None;
            Vec::new()
        }
    }
}

/// Advance the clock of a running game (called on every tick). Its effects are not used.
pub fn tick(state: &mut State) -> Vec<Effect> {
    game::clock(state)
}

/// The engine's time limit for a timing, in milliseconds.
pub fn limit_ms(timer: MemoryTimer) -> Option<u64> {
    match timer {
        MemoryTimer::Stopwatch => None,
        MemoryTimer::TimeAttack(sec) => Some(u64::from(sec) * 1000),
    }
}

/// Whether the rehearse screen shows the open run. A memory game on screen takes the page over an
/// open run, which waits underneath and returns when the game is closed.
pub fn run_on_screen(state: &State) -> bool {
    state.rehearse.run.is_some() && state.rehearse.memory.is_none()
}
