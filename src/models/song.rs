// Copyright (c) 2026 AI Music Creator
// All rights reserved. This source code is licensed under MIT License.
// Unauthorized copying, distribution, or modification is strictly prohibited.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Song {
    pub title: String,
    pub lyrics: String,
    pub style_tags: Vec<String>,
    pub genre: String,
    pub mood: String,
    pub theme: String,
}

impl Song {
    pub fn new(title: &str, lyrics: &str, style_tags: &str) -> Self {
        Song {
            title: title.to_string(),
            lyrics: lyrics.to_string(),
            style_tags: style_tags.split(',').map(|s| s.trim().to_string()).collect(),
            genre: String::new(),
            mood: String::new(),
            theme: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LyricLine {
    pub section: String,
    pub content: String,
}

impl LyricLine {
    pub fn parse(lyrics: &str) -> Vec<LyricLine> {
        let mut lines = Vec::new();
        for line in lyrics.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if trimmed.starts_with('[') {
                let section_end = trimmed.find(']').map(|i| i + 1).unwrap_or(trimmed.len());
                let section = &trimmed[..section_end];
                let content = trimmed[section_end..].trim();
                lines.push(LyricLine {
                    section: section.to_string(),
                    content: content.to_string(),
                });
            } else {
                lines.push(LyricLine {
                    section: String::new(),
                    content: trimmed.to_string(),
                });
            }
        }
        lines
    }
}
