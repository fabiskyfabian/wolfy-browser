use serde::{Deserialize, Serialize};

/// Stable identifier for a browser tab.
pub type TabId = u64;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BrowserTab {
    pub id: TabId,
    pub title: String,
    pub url: String,
    pub is_loading: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BrowserState {
    tabs: Vec<BrowserTab>,
    active_tab: Option<TabId>,
    next_tab_id: TabId,
}

impl BrowserState {
    pub fn new() -> Self {
        Self { next_tab_id: 1, ..Self::default() }
    }

    pub fn tabs(&self) -> &[BrowserTab] {
        &self.tabs
    }

    pub fn active_tab_id(&self) -> Option<TabId> {
        self.active_tab
    }

    pub fn active_tab(&self) -> Option<&BrowserTab> {
        let id = self.active_tab?;
        self.tabs.iter().find(|tab| tab.id == id)
    }

    pub fn open_tab(&mut self, url: impl Into<String>) -> TabId {
        let id = self.next_tab_id.max(1);
        self.next_tab_id = id.saturating_add(1);
        self.tabs.push(BrowserTab {
            id,
            title: "New Tab".into(),
            url: url.into(),
            is_loading: false,
        });
        self.active_tab = Some(id);
        id
    }

    pub fn navigate_active(&mut self, url: impl Into<String>) -> bool {
        let Some(id) = self.active_tab else { return false };
        let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == id) else {
            return false;
        };
        tab.url = url.into();
        tab.title = "Loading…".into();
        tab.is_loading = true;
        true
    }

    pub fn close_tab(&mut self, id: TabId) -> bool {
        let Some(index) = self.tabs.iter().position(|tab| tab.id == id) else {
            return false;
        };
        self.tabs.remove(index);
        if self.active_tab == Some(id) {
            self.active_tab = self.tabs.get(index.min(self.tabs.len().saturating_sub(1)))
                .map(|tab| tab.id);
        }
        true
    }

    pub fn set_active_tab(&mut self, id: TabId) -> bool {
        if self.tabs.iter().any(|tab| tab.id == id) {
            self.active_tab = Some(id);
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_and_selects_tabs() {
        let mut state = BrowserState::new();
        let first = state.open_tab("wolfy://newtab");
        let second = state.open_tab("https://example.com");
        assert_eq!(state.tabs().len(), 2);
        assert_eq!(state.active_tab_id(), Some(second));
        assert!(state.set_active_tab(first));
        assert_eq!(state.active_tab_id(), Some(first));
    }

    #[test]
    fn navigation_updates_active_tab() {
        let mut state = BrowserState::new();
        state.open_tab("wolfy://newtab");
        assert!(state.navigate_active("https://example.com"));
        assert_eq!(state.active_tab().unwrap().url, "https://example.com");
        assert!(state.active_tab().unwrap().is_loading);
    }

    #[test]
    fn closing_active_tab_selects_another() {
        let mut state = BrowserState::new();
        let first = state.open_tab("wolfy://newtab");
        let second = state.open_tab("https://example.com");
        assert!(state.close_tab(second));
        assert_eq!(state.active_tab_id(), Some(first));
    }
}
