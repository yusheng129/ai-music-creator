// Copyright (c) 2026 AI Music Creator
// All rights reserved. This source code is licensed under MIT License.
// Unauthorized copying, distribution, or modification is strictly prohibited.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceProfile {
    pub id: String,
    pub name: String,
    pub cover_feature_id: String,
    pub created_at: String,
    pub file_path: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VoiceStore {
    pub voices: Vec<VoiceProfile>,
}

impl VoiceStore {
    pub fn new() -> Self {
        VoiceStore { voices: Vec::new() }
    }

    pub fn load(path: &str) -> Self {
        if let Ok(content) = fs::read_to_string(path) {
            serde_json::from_str(&content).unwrap_or_default()
        } else {
            Self::new()
        }
    }

    pub fn save(&self, path: &str) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn add_voice(&mut self, voice: VoiceProfile) {
        self.voices.push(voice);
    }

    pub fn get_voice(&self, id: &str) -> Option<&VoiceProfile> {
        self.voices.iter().find(|v| v.id == id)
    }

    pub fn list_voices(&self) -> Vec<&VoiceProfile> {
        self.voices.iter().collect()
    }

    pub fn delete_voice(&mut self, id: &str) -> bool {
        if let Some(pos) = self.voices.iter().position(|v| v.id == id) {
            self.voices.remove(pos);
            true
        } else {
            false
        }
    }
}

impl Default for VoiceStore {
    fn default() -> Self {
        Self::new()
    }
}

pub fn get_voice_store_path() -> PathBuf {
    let mut path = std::env::current_dir().unwrap_or_default();
    path.push("voices.json");
    path
}
