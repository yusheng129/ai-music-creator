// Copyright (c) 2026 AI Music Creator
// All rights reserved. This source code is licensed under MIT License.
// Unauthorized copying, distribution, or modification is strictly prohibited.

use crate::api::{lyrics, music, voice};
use crate::error::MusicError;
use crate::Result;
use actix_web::{web, HttpResponse};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct WorkflowRequest {
    pub theme: String,
    pub genre: Option<String>,
    pub mood: Option<String>,
    #[serde(default)]
    pub is_instrumental: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_audio_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct WorkflowResponse {
    pub song_title: String,
    pub style_tags: String,
    pub lyrics: String,
    pub music_audio: Option<String>,
    pub cover_audio: Option<String>,
    pub trace_ids: TraceIds,
}

#[derive(Debug, Serialize)]
pub struct TraceIds {
    pub lyrics: Option<String>,
    pub music: Option<String>,
    pub cover: Option<String>,
}

pub async fn run_workflow(req: web::Json<WorkflowRequest>) -> Result<HttpResponse> {
    log::info!("Starting music creation workflow for theme: {}", req.theme);

    let style_config = crate::workflow::style_selector::StyleSelector::select_style(
        req.genre.as_deref(),
        req.mood.as_deref(),
        Some(&req.theme),
    );
    let style_prompt = style_config.to_prompt();

    log::info!("Step 1: Generating lyrics with prompt: {}", style_prompt);
    let lyrics_req = lyrics::build_lyrics_request(&style_prompt, "write_full_song");
    let lyrics_resp = call_lyrics_api(lyrics_req).await?;
    log::info!("Lyrics generated: {}", lyrics_resp.song_title);

    let music_audio = if req.is_instrumental {
        log::info!("Step 2a: Generating instrumental music");
        let music_req = music::build_music_request(&style_prompt, "", true);
        let music_resp = call_music_api(music_req).await?;
        Some(music_resp.data.audio)
    } else {
        log::info!("Step 2b: Generating music with lyrics");
        let music_req = music::build_music_request(&style_prompt, &lyrics_resp.lyrics, false);
        let music_resp = call_music_api(music_req).await?;
        Some(music_resp.data.audio)
    };

    let cover_audio = if let Some(ref audio_url) = req.reference_audio_url {
        log::info!("Step 3: Processing voice clone cover");
        let preprocess_req = voice::CoverPreprocessRequest {
            audio_url: Some(audio_url.clone()),
            audio_base64: None,
        };
        let preprocess_resp = call_cover_preprocess_api(preprocess_req).await?;

        let cover_req = voice::build_cover_request(
            &preprocess_resp.cover_feature_id,
            &style_prompt,
            if req.is_instrumental { None } else { Some(&lyrics_resp.lyrics) },
        );
        let cover_resp = call_cover_api(cover_req).await?;
        Some(cover_resp.data.audio)
    } else {
        None
    };

    let response = WorkflowResponse {
        song_title: lyrics_resp.song_title,
        style_tags: lyrics_resp.style_tags,
        lyrics: lyrics_resp.lyrics,
        music_audio,
        cover_audio,
        trace_ids: TraceIds {
            lyrics: lyrics_resp.trace_id,
            music: None,
            cover: None,
        },
    };

    Ok(HttpResponse::Ok().json(response))
}

async fn call_lyrics_api(req: lyrics::LyricsRequest) -> Result<lyrics::LyricsResponse> {
    let api_key = std::env::var("MINIMAX_API_KEY")
        .map_err(|_| MusicError::ConfigError("MINIMAX_API_KEY not set".to_string()))?;

    let client = reqwest::Client::new();
    let url = format!("https://api.minimaxi.com/v1/lyrics_generation");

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
            "Lyrics API returned status: {}",
            response.status()
        )));
    }

    let resp: lyrics::LyricsResponse = response
        .json()
        .await
        .map_err(|e| MusicError::ParseError(e.to_string()))?;

    if resp.base_resp.status_code != 0 {
        return Err(MusicError::ApiError(resp.base_resp.status_msg));
    }

    Ok(resp)
}

async fn call_music_api(req: music::MusicRequest) -> Result<music::MusicResponse> {
    let api_key = std::env::var("MINIMAX_API_KEY")
        .map_err(|_| MusicError::ConfigError("MINIMAX_API_KEY not set".to_string()))?;

    let client = reqwest::Client::new();
    let url = format!("https://api.minimaxi.com/v1/music_generation");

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
            "Music API returned status: {}",
            response.status()
        )));
    }

    let resp: music::MusicResponse = response
        .json()
        .await
        .map_err(|e| MusicError::ParseError(e.to_string()))?;

    Ok(resp)
}

async fn call_cover_preprocess_api(req: voice::CoverPreprocessRequest) -> Result<voice::CoverPreprocessResponse> {
    let api_key = std::env::var("MINIMAX_API_KEY")
        .map_err(|_| MusicError::ConfigError("MINIMAX_API_KEY not set".to_string()))?;

    let client = reqwest::Client::new();
    let url = format!("https://api.minimaxi.com/v1/music_cover_preprocess");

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
            "Cover preprocess API returned status: {}",
            response.status()
        )));
    }

    let resp: voice::CoverPreprocessResponse = response
        .json()
        .await
        .map_err(|e| MusicError::ParseError(e.to_string()))?;

    Ok(resp)
}

async fn call_cover_api(req: voice::CoverRequest) -> Result<voice::CoverResponse> {
    let api_key = std::env::var("MINIMAX_API_KEY")
        .map_err(|_| MusicError::ConfigError("MINIMAX_API_KEY not set".to_string()))?;

    let client = reqwest::Client::new();
    let url = format!("https://api.minimaxi.com/v1/music_generation");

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
            "Cover API returned status: {}",
            response.status()
        )));
    }

    let resp: voice::CoverResponse = response
        .json()
        .await
        .map_err(|e| MusicError::ParseError(e.to_string()))?;

    Ok(resp)
}
