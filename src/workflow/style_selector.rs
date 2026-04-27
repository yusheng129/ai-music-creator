// Copyright (c) 2026 AI Music Creator
// All rights reserved. This source code is licensed under MIT License.
// Unauthorized copying, distribution, or modification is strictly prohibited.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleConfig {
    pub genre: String,
    pub mood: String,
    pub theme: String,
    pub description: String,
}

impl StyleConfig {
    pub fn new(genre: &str, mood: &str, theme: &str) -> Self {
        let description = format!("{}, {}, {}", genre, mood, theme);
        StyleConfig {
            genre: genre.to_string(),
            mood: mood.to_string(),
            theme: theme.to_string(),
            description,
        }
    }

    pub fn to_prompt(&self) -> String {
        self.description.clone()
    }
}

pub struct StyleSelector;

impl StyleSelector {
    pub fn select_style(genre: Option<&str>, mood: Option<&str>, theme: Option<&str>) -> StyleConfig {
        StyleConfig::new(
            genre.unwrap_or("流行"),
            mood.unwrap_or("欢快"),
            theme.unwrap_or("爱情"),
        )
    }

    pub fn extract_tags(style_config: &StyleConfig) -> Vec<String> {
        vec![
            style_config.genre.clone(),
            style_config.mood.clone(),
            style_config.theme.clone(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_style_config() {
        let config = StyleConfig::new("摇滚", "激昂", "梦想");
        assert_eq!(config.genre, "摇滚");
        assert_eq!(config.mood, "激昂");
        assert_eq!(config.theme, "梦想");
    }

    #[test]
    fn test_style_selector() {
        let config = StyleSelector::select_style(Some("民谣"), Some("忧郁"), Some("乡愁"));
        assert_eq!(config.genre, "民谣");
        assert_eq!(config.mood, "忧郁");
        assert_eq!(config.theme, "乡愁");
    }
}
