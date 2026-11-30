slint::include_modules!();

use wolfy_core::BrowserState;
use wolfy_engine::{BrowserEngine, CefEngine};

fn normalize_url(input: &str) -> String {
    let input = input.trim();
    if input.is_empty() {
        return "wolfy://newtab".into();
    }
    if input.contains("://") || input.starts_with("wolfy:") {
        input.to_string()
    } else if input.contains(' ') {
        format!("https://www.google.com/search?q={}", input.replace(' ', "+"))
    } else {
        format!("https://{input}")
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = MainWindow::new()?;
    let mut state = BrowserState::new();
    let initial_tab = state.open_tab("wolfy://newtab");
    let mut engine = CefEngine::new();

    ui.set_address("wolfy://newtab".into());
    ui.set_status("Wolfy Chromium Edition · CEF runtime integration pending".into());

    let ui_handle = ui.as_weak();
    ui.on_navigate(move |raw_url| {
        let url = normalize_url(&raw_url);
        if let Some(window) = ui_handle.upgrade() {
            window.set_address(url.clone().into());
            window.set_status(
                "Browser shell is ready. Chromium page rendering is the next integration milestone.".into()
            );
        }
        let _ = engine.navigate(initial_tab, &url);
        let _ = state.navigate_active(url);
    });

    ui.run()?;
    Ok(())
}
