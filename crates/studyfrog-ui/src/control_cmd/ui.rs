//! The widget commands of the control protocol: the window's widget tree (AccessKit), a widget found
//! by its label, a click on one, a pointer scroll over one, and the window's size. Only a window has a
//! widget tree; a headless instance refuses.

/// What `ui ...` asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiCmd {
    /// The named widgets of the frame, in reading order.
    Tree,
    /// The widgets labelled with this text (exactly, else containing it).
    Find(String),
    /// Click the widget labelled with this text.
    Click(String),
    /// Move the pointer onto the widget labelled with this text and turn the wheel by `points`
    /// (positive scrolls the view down, negative up), as a person with a mouse would.
    Scroll {
        /// The label of the widget the pointer goes to.
        label: String,
        /// The wheel turn in points: positive down, negative up.
        points: i32,
    },
    /// Resize the window to this many points wide and high.
    Resize(u32, u32),
}
