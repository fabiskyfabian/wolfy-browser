use adblock::request::Request;
use adblock::Engine;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WolfyAdblock {
    engine: Engine,
    filter_text: String,
    blocked: u64,
    checked: u64,
}

#[wasm_bindgen]
impl WolfyAdblock {
    #[wasm_bindgen(constructor)]
    pub fn new() -> WolfyAdblock {
        WolfyAdblock {
            engine: Engine::new_with_list_text(String::new()),
            filter_text: String::new(),
            blocked: 0,
            checked: 0,
        }
    }

    /// Add a complete ABP/uBlock-compatible filter list.
    /// The engine is rebuilt because adblock-rust compiles all rules at initialization.
    pub fn add_filter_list(&mut self, rules: &str) {
        if rules.trim().is_empty() {
            return;
        }
        if !self.filter_text.is_empty() {
            self.filter_text.push('\n');
        }
        self.filter_text.push_str(rules);
        self.engine = Engine::new_with_list_text(self.filter_text.clone());
    }

    /// Returns true when adblock-rust says the request should be cancelled.
    pub fn check_network_request(
        &mut self,
        url: &str,
        source_url: &str,
        request_type: &str,
    ) -> bool {
        self.checked += 1;
        let request = match Request::new(url, source_url, request_type, "GET") {
            Ok(request) => request,
            Err(_) => return false,
        };
        let blocked = self.engine.check_network_request(&request).should_block();
        if blocked {
            self.blocked += 1;
        }
        blocked
    }

    pub fn blocked_count(&self) -> u64 {
        self.blocked
    }

    pub fn checked_count(&self) -> u64 {
        self.checked
    }
}

impl Default for WolfyAdblock {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_constructs() {
        let engine = WolfyAdblock::new();
        assert_eq!(engine.checked_count(), 0);
        assert_eq!(engine.blocked_count(), 0);
    }

    #[test]
    fn blocks_matching_network_rule() {
        let mut engine = WolfyAdblock::new();
        engine.add_filter_list("||ads.example^");
        assert!(engine.check_network_request(
            "https://ads.example/banner.js",
            "https://publisher.example/",
            "script"
        ));
        assert_eq!(engine.blocked_count(), 1);
    }

    #[test]
    fn allows_non_matching_network_request() {
        let mut engine = WolfyAdblock::new();
        engine.add_filter_list("||ads.example^");
        assert!(!engine.check_network_request(
            "https://cdn.example/app.js",
            "https://publisher.example/",
            "script"
        ));
        assert_eq!(engine.checked_count(), 1);
        assert_eq!(engine.blocked_count(), 0);
    }
}
