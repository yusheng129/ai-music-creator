// Copyright (c) 2026 AI Music Creator
// All rights reserved. This source code is licensed under MIT License.
// Unauthorized copying, distribution, or modification is strictly prohibited.

use crate::error::MusicError;
use crate::Result;
use actix_web::{web, HttpResponse};
use serde::{Deserialize, Serialize};

const API_BASE: &str = "https://api.minimaxi.com/v1";

#[derive(Debug, Serialize, Deserialize)]
pub struct LyricsRequest {
    pub mode: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lyrics: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LyricsResponse {
    pub song_title: String,
    pub style_tags: String,
    pub lyrics: String,
    pub trace_id: Option<String>,
    pub base_resp: BaseResp,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BaseResp {
    pub status_code: i32,
    pub status_msg: String,
}

pub async fn generate_lyrics(req: web::Json<LyricsRequest>) -> Result<HttpResponse> {
    let api_key = std::env::var("MINIMAX_API_KEY")
        .map_err(|_| MusicError::ConfigError("MINIMAX_API_KEY not set".to_string()))?;

    let client = reqwest::Client::new();
    let url = format!("{}/lyrics_generation", API_BASE);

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

    let lyrics_resp: LyricsResponse = response
        .json()
        .await
        .map_err(|e| MusicError::ParseError(e.to_string()))?;

    if lyrics_resp.base_resp.status_code != 0 {
        return Err(MusicError::ApiError(lyrics_resp.base_resp.status_msg));
    }

    Ok(HttpResponse::Ok().json(lyrics_resp))
}

pub fn build_lyrics_request(prompt: &str, mode: &str) -> LyricsRequest {
    LyricsRequest {
        mode: mode.to_string(),
        prompt: Some(prompt.to_string()),
        lyrics: None,
        title: None,
    }
}
