use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineKind {
    Chromium,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineStatus {
    ShellOnly,
    Initializing,
    Ready,
    Failed(String),
}

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("The Chromium runtime has not been connected yet")]
    RuntimeNotIntegrated,
    #[error("Browser engine error: {0}")]
    Runtime(String),
}

/// Contract between Wolfy's browser state/UI and the embedded browser engine.
///
/// The first CEF adapter will implement this boundary and own CEF's UI-thread
/// lifecycle, browser hosts, subprocess dispatch, and OSR paint/input callbacks.
pub trait BrowserEngine {
    fn kind(&self) -> EngineKind;
    fn status(&self) -> EngineStatus;
    fn navigate(&mut self, tab_id: u64, url: &str) -> Result<(), EngineError>;
}

pub struct CefEngine {
    status: EngineStatus,
}

impl CefEngine {
    pub fn new() -> Self {
        Self { status: EngineStatus::ShellOnly }
    }
}

impl Default for CefEngine {
    fn default() -> Self { Self::new() }
}

impl BrowserEngine for CefEngine {
    fn kind(&self) -> EngineKind { EngineKind::Chromium }

    fn status(&self) -> EngineStatus { self.status.clone() }

    fn navigate(&mut self, _tab_id: u64, _url: &str) -> Result<(), EngineError> {
        // Deliberately fail closed until the CEF process/bootstrap and browser
        // callbacks are implemented. This prevents the UI from claiming a page loaded.
        Err(EngineError::RuntimeNotIntegrated)
    }
}
