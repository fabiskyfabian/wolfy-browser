use adblock::engine::Engine;
use adblock::lists::FilterFormat;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WolfyAdblock {
    engine: Engine,
    blocked: u64,
    checked: u64,
}

#[wasm_bindgen]
impl WolfyAdblock {
    #[wasm_bindgen(constructor)]
    pub fn new() -> WolfyAdblock {
        WolfyAdblock {
            engine: Engine::from_rules(Vec::new(), Default::default()),
            blocked: 0,
            checked: 0,
        }
    }

    pub fn add_filter_list(&mut self, rules: &str) -> Result<(), JsValue> {
        let parsed = adblock::lists::parse_filter_list(rules, FilterFormat::Standard);
        self.engine.use_content_blocking();
        self.engine.add_filter_list(parsed);
        Ok(())
    }

    pub fn check_network_request(
        &mut self,
        url: &str,
        source_url: &str,
        request_type: &str,
    ) -> bool {
        self.checked += 1;
        let result = self.engine.check_network_request(url, source_url, request_type);
        let blocked = result.matched;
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
}
