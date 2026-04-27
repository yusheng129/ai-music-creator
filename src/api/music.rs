// Copyright (c) 2026 AI Music Creator
// All rights reserved. This source code is licensed under MIT License.
// Unauthorized copying, distribution, or modification is strictly prohibited.

use crate::error::MusicError;
use crate::Result;
use actix_web::{web, HttpResponse};
use serde::{Deserialize, Serialize};

const API_BASE: &str = "https://api.minimaxi.com/v1";

#[derive(Debug, Serialize, Deserialize)]
pub struct MusicRequest {
    pub model: String,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lyrics: Option<String>,
    #[serde(default)]
    pub stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_format: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_setting: Option<AudioSetting>,
    #[serde(default)]
    pub aigc_watermark: bool,
    #[serde(default)]
    pub lyrics_optimizer: bool,
    #[serde(default)]
    pub is_instrumental: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_base64: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_feature_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AudioSetting {
    pub sample_rate: u32,
    pub bitrate: u32,
    pub format: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MusicResponse {
    pub data: MusicData,
    pub trace_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_info: Option<ExtraInfo>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MusicData {
    pub audio: String,
    pub status: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExtraInfo {
    pub music_duration: u64,
    pub music_sample_rate: u32,
    pub music_channel: u32,
    pub bitrate: u32,
    pub music_size: u64,
}

pub async fn generate_music(req: web::Json<MusicRequest>) -> Result<HttpResponse> {
    let api_key = std::env::var("MINIMAX_API_KEY")
        .map_err(|_| MusicError::ConfigError("MINIMAX_API_KEY not set".to_string()))?;

    let client = reqwest::Client::new();
    let url = format!("{}/music_generation", API_BASE);

    let response = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&req)
        .send()
        .await
        .map_err(|e| MusicError::ApiError(e.to_string()))?;

    if !response.status().is_success() {
        return Err(MusicError::ApiError(format!(
            "API returned status: {}",
            response.status()
        )));
    }

    let music_resp: MusicResponse = response
        .json()
        .await
        .map_err(|e| MusicError::ParseError(e.to_string()))?;

    Ok(HttpResponse::Ok().json(music_resp))
}

pub fn build_music_request(prompt: &str, lyrics: &str, is_instrumental: bool) -> MusicRequest {
    MusicRequest {
        model: "music-2.6".to_string(),
        prompt: prompt.to_string(),
        lyrics: if is_instrumental { None } else { Some(lyrics.to_string()) },
        stream: false,
        output_format: Some("hex".to_string()),
        audio_setting: Some(AudioSetting {
            sample_rate: 44100,
            bitrate: 256000,
            format: "mp3".to_string(),
        }),
        aigc_watermark: false,
        lyrics_optimizer: false,
        is_instrumental,
        audio_url: None,
        audio_base64: None,
        cover_feature_id: None,
    }
}