pub struct State {
    pub confirm: Option<String>,
    pub pressed: Option<String>,
    pub drag_from: Option<String>,
    pub drag_to: Option<String>,
    /// Set when the panel opens so the code field takes the focus and selects
    /// itself once, instead of on every frame.
    pub focus: bool,
    /// Whether the shelf lays its rooms out as cards or as rows.
    pub grid: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            confirm: None,
            pressed: None,
            drag_from: None,
            drag_to: None,
            focus: false,
            grid: true,
        }
    }
}

/// The row for the room the session is in while it is not saved yet, so it can
/// be saved from the shelf without retyping its code.
pub(crate) const ACTIVE_ROOM: &str = "active-room";
