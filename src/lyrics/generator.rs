// Copyright (c) 2026 AI Music Creator
// All rights reserved. This source code is licensed under MIT License.
// Unauthorized copying, distribution, or modification is strictly prohibited.

use serde::{Deserialize, Serialize};
use reqwest::Client;
use std::env;

const API_BASE: &str = "https://api.minimaxi.com/v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LyricsGenRequest {
    pub mode: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lyrics: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LyricsGenResponse {
    pub song_title: String,
    pub style_tags: String,
    pub lyrics: String,
    pub base_resp: BaseResp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseResp {
    pub status_code: i32,
    pub status_msg: String,
}

pub struct LyricsGenerator;

impl LyricsGenerator {
    pub fn new() -> Self {
        LyricsGenerator
    }

    pub async fn generate(&self, prompt: &str, mode: &str) -> Result<LyricsGenResponse, String> {
        let api_key = env::var("MINIMAX_API_KEY")
            .map_err(|_| "MINIMAX_API_KEY not set".to_string())?;

        let req = LyricsGenRequest {
            mode: mode.to_string(),
            prompt: Some(prompt.to_string()),
            lyrics: None,
            title: None,
        };

        let client = Client::new();
        let url = format!("{}/lyrics_generation", API_BASE);

        let response = client
            .post(&url)
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .json(&req)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !response.status().is_success() {
            return Err(format!("API returned status: {}", response.status()));
        }

        let resp: LyricsGenResponse = response
            .json()
            .await
            .map_err(|e| e.to_string())?;

        if resp.base_resp.status_code != 0 {
            return Err(resp.base_resp.status_msg);
        }

        Ok(resp)
    }

    pub async fn generate_full_song(&self, theme: &str, genre: &str, mood: &str) -> Result<LyricsGenResponse, String> {
        let prompt = format!("{}, {}, {}", genre, mood, theme);
        self.generate(&prompt, "write_full_song").await
    }

    pub async fn edit_lyrics(&self, existing_lyrics: &str, instruction: &str) -> Result<LyricsGenResponse, String> {
        let prompt = instruction.to_string();
        let req = LyricsGenRequest {
            mode: "edit".to_string(),
            prompt: Some(prompt),
            lyrics: Some(existing_lyrics.to_string()),
            title: None,
        };

        let api_key = env::var("MINIMAX_API_KEY")
            .map_err(|_| "MINIMAX_API_KEY not set".to_string())?;

        let client = Client::new();
        let url = format!("{}/lyrics_generation", API_BASE);

        let response = client
            .post(&url)
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .json(&req)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !response.status().is_success() {
            return Err(format!("API returned status: {}", response.status()));
        }

        let resp: LyricsGenResponse = response
            .json()
            .await
            .map_err(|e| e.to_string())?;

        if resp.base_resp.status_code != 0 {
            return Err(resp.base_resp.status_msg);
        }

        Ok(resp)
    }
}

impl Default for LyricsGenerator {
    fn default() -> Self {
        Self::new()
    }
}
