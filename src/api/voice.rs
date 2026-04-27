// Copyright (c) 2026 AI Music Creator
// All rights reserved. This source code is licensed under MIT License.
// Unauthorized copying, distribution, or modification is strictly prohibited.

use crate::error::MusicError;
use crate::Result;
use actix_web::{web, HttpResponse};
use serde::{Deserialize, Serialize};

const API_BASE: &str = "https://api.minimaxi.com/v1";

#[derive(Debug, Serialize, Deserialize)]
pub struct CoverPreprocessRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_base64: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CoverPreprocessResponse {
    pub cover_feature_id: String,
    pub trace_id: Option<String>,
    pub base_resp: BaseResp,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BaseResp {
    pub status_code: i32,
    pub status_msg: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CoverRequest {
    pub model: String,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lyrics: Option<String>,
    pub cover_feature_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_setting: Option<crate::api::music::AudioSetting>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CoverResponse {
    pub data: CoverData,
    pub trace_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CoverData {
    pub audio: String,
    pub status: i32,
}

pub async fn preprocess_cover(req: web::Json<CoverPreprocessRequest>) -> Result<HttpResponse> {
    let api_key = std::env::var("MINIMAX_API_KEY")
        .map_err(|_| MusicError::ConfigError("MINIMAX_API_KEY not set".to_string()))?;

    let client = reqwest::Client::new();
    let url = format!("{}/music_cover_preprocess", API_BASE);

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

    let resp: CoverPreprocessResponse = response
        .json()
        .await
        .map_err(|e| MusicError::ParseError(e.to_string()))?;

    Ok(HttpResponse::Ok().json(resp))
}

pub async fn generate_cover(req: web::Json<CoverRequest>) -> Result<HttpResponse> {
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

    let resp: CoverResponse = response
        .json()
        .await
        .map_err(|e| MusicError::ParseError(e.to_string()))?;

    Ok(HttpResponse::Ok().json(resp))
}

pub fn build_cover_request(cover_feature_id: &str, prompt: &str, lyrics: Option<&str>) -> CoverRequest {
    CoverRequest {
        model: "music-cover".to_string(),
        prompt: prompt.to_string(),
        lyrics: lyrics.map(|s| s.to_string()),
        cover_feature_id: cover_feature_id.to_string(),
        audio_setting: Some(crate::api::music::AudioSetting {
            sample_rate: 44100,
            bitrate: 256000,
            format: "mp3".to_string(),
        }),
    }
}
