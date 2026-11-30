#![forbid(unsafe_code)]
//! SigmaOS PostHog integration: event capture and feature flag management.
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PosthogError {
    #[error("event invalid: {0}")]
    InvalidEvent(String),
    #[error("feature flag not found: {0}")]
    FlagNotFound(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PosthogEvent {
    pub event: String,
    pub distinct_id: String,
    pub properties: Vec<(String, String)>,
}
impl PosthogEvent {
    pub fn new(event: &str, distinct_id: &str) -> Result<Self, PosthogError> {
        if event.is_empty() {
            return Err(PosthogError::InvalidEvent(
                "event name cannot be empty".into(),
            ));
        }
        Ok(Self {
            event: event.into(),
            distinct_id: distinct_id.into(),
            properties: vec![],
        })
    }
    pub fn add_property(&mut self, key: &str, value: &str) {
        self.properties.push((key.into(), value.into()));
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureFlag {
    pub key: String,
    pub enabled: bool,
    pub rollout_pct: u8,
}
impl FeatureFlag {
    pub fn new(key: &str, rollout_pct: u8) -> Self {
        Self {
            key: key.into(),
            enabled: rollout_pct > 0,
            rollout_pct,
        }
    }
    pub fn is_enabled_for(&self, pct: u8) -> bool {
        self.enabled && pct <= self.rollout_pct
    }
}

pub struct PosthogManager {
    events: Vec<PosthogEvent>,
    flags: Vec<FeatureFlag>,
}
impl PosthogManager {
    pub fn new() -> Self {
        Self {
            events: vec![],
            flags: vec![],
        }
    }
    pub fn capture(&mut self, e: PosthogEvent) {
        self.events.push(e);
    }
    pub fn add_flag(&mut self, f: FeatureFlag) {
        self.flags.push(f);
    }
    pub fn get_flag(&self, key: &str) -> Result<&FeatureFlag, PosthogError> {
        self.flags
            .iter()
            .find(|f| f.key == key)
            .ok_or_else(|| PosthogError::FlagNotFound(key.into()))
    }
    pub fn event_count(&self) -> usize {
        self.events.len()
    }
}
impl Default for PosthogManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_capture_event_aaa() {
        // Arrange
        let mut mgr = PosthogManager::new();
        let mut ev = PosthogEvent::new("page_view", "user_123").unwrap();
        ev.add_property("url", "/dashboard");
        // Act
        mgr.capture(ev);
        // Assert
        assert_eq!(mgr.event_count(), 1);
    }
    #[test]
    fn test_feature_flag_rollout_aaa() {
        // Arrange
        let flag = FeatureFlag::new("dark_mode", 50);
        // Act + Assert
        assert!(flag.is_enabled_for(30));
        assert!(!flag.is_enabled_for(80));
    }
    #[test]
    fn test_flag_not_found_aaa() {
        // Arrange
        let mgr = PosthogManager::new();
        // Act / Assert
        assert!(matches!(
            mgr.get_flag("missing"),
            Err(PosthogError::FlagNotFound(_))
        ));
    }
    #[test]
    fn test_invalid_event_aaa() {
        // Arrange / Act
        let result = PosthogEvent::new("", "user");
        // Assert
        assert!(matches!(result, Err(PosthogError::InvalidEvent(_))));
    }

    #[test]
    fn test_event_properties_preserved_aaa() {
        // Arrange
        let mut e = PosthogEvent::new("signup", "user-1").unwrap();
        // Act
        e.add_property("plan", "pro");
        e.add_property("source", "web");
        // Assert
        assert_eq!(e.properties.len(), 2);
        assert_eq!(e.properties[0], ("plan".to_string(), "pro".to_string()));
    }

    #[test]
    fn test_flag_disabled_at_zero_rollout_aaa() {
        // Arrange / Act
        let flag = FeatureFlag::new("exp", 0);
        // Assert
        assert!(!flag.enabled);
        assert!(!flag.is_enabled_for(0));
    }

    #[test]
    fn test_capture_multiple_events_aaa() {
        // Arrange
        let mut mgr = PosthogManager::new();
        // Act
        mgr.capture(PosthogEvent::new("a", "u1").unwrap());
        mgr.capture(PosthogEvent::new("b", "u2").unwrap());
        // Assert
        assert_eq!(mgr.event_count(), 2);
    }

    #[test]
    fn test_add_and_get_flag_full_rollout_aaa() {
        // Arrange
        let mut mgr = PosthogManager::new();
        mgr.add_flag(FeatureFlag::new("new_ui", 100));
        // Act / Assert
        let f = mgr.get_flag("new_ui").unwrap();
        assert!(f.enabled);
        assert!(f.is_enabled_for(100));
    }

    #[test]
    fn test_flag_rollout_boundary_aaa() {
        // Arrange
        let flag = FeatureFlag::new("f", 50);
        // Act / Assert
        assert!(flag.is_enabled_for(50));
        assert!(!flag.is_enabled_for(51));
    }
}
