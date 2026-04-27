// Copyright (c) 2026 AI Music Creator
// All rights reserved. This source code is licensed under MIT License.
// Unauthorized copying, distribution, or modification is strictly prohibited.

use serde::{Deserialize, Serialize};
use reqwest::Client;
use std::env;

const API_BASE: &str = "https://api.minimaxi.com/v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloneRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_base64: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloneResponse {
    pub cover_feature_id: String,
    pub formatted_lyrics: Option<String>,
    pub structure_result: Option<String>,
    pub audio_duration: Option<f64>,
    pub base_resp: BaseResp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloneResult {
    pub cover_feature_id: String,
    pub formatted_lyrics: Option<String>,
    pub structure_result: Option<String>,
    pub audio_duration: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseResp {
    pub status_code: i32,
    pub status_msg: String,
}

pub struct VoiceCloner;

impl VoiceCloner {
    pub fn new() -> Self {
        VoiceCloner
    }

    pub async fn preprocess(&self, audio_url: &str) -> Result<CloneResult, String> {
        let api_key = env::var("MINIMAX_API_KEY")
            .map_err(|_| "MINIMAX_API_KEY not set".to_string())?;

        let req = CloneRequest {
            audio_url: Some(audio_url.to_string()),
            audio_base64: None,
            model: Some("music-cover".to_string()),
        };

        let client = Client::new();
        let url = format!("{}/music_cover_preprocess", API_BASE);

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

        let resp: CloneResponse = response
            .json()
            .await
            .map_err(|e| e.to_string())?;

        if resp.base_resp.status_code != 0 {
            return Err(resp.base_resp.status_msg);
        }

        Ok(CloneResult {
            cover_feature_id: resp.cover_feature_id,
            formatted_lyrics: resp.formatted_lyrics,
            structure_result: resp.structure_result,
            audio_duration: resp.audio_duration,
        })
    }

    pub async fn preprocess_with_base64(&self, audio_base64: &str) -> Result<CloneResult, String> {
        let api_key = env::var("MINIMAX_API_KEY")
            .map_err(|_| "MINIMAX_API_KEY not set".to_string())?;

        let req = CloneRequest {
            audio_url: None,
            audio_base64: Some(audio_base64.to_string()),
            model: Some("music-cover".to_string()),
        };

        let client = Client::new();
        let url = format!("{}/music_cover_preprocess", API_BASE);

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

        let resp: CloneResponse = response
            .json()
            .await
            .map_err(|e| e.to_string())?;

        if resp.base_resp.status_code != 0 {
            return Err(resp.base_resp.status_msg);
        }

        Ok(CloneResult {
            cover_feature_id: resp.cover_feature_id,
            formatted_lyrics: resp.formatted_lyrics,
            structure_result: resp.structure_result,
            audio_duration: resp.audio_duration,
        })
    }
}

impl Default for VoiceCloner {
    fn default() -> Self {
        Self::new()
    }
}
