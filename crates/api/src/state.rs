use std::sync::Arc;

/// Application state shared cross handlers 
#[derive(Clone)]
pub struct AppState {
}

impl AppState {
    pub fn new() -> Self {
        Self {}
    }
}

// Type alias for convenience
pub type SharedState = Arc<AppState>;