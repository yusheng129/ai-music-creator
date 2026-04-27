// Copyright (c) 2026 AI Music Creator
// All rights reserved. This source code is licensed under MIT License.
// Unauthorized copying, distribution, or modification is strictly prohibited.

use serde::{Deserialize, Serialize};
use reqwest::Client;
use std::env;
use log;

const API_BASE: &str = "https://api.minimaxi.com/v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioSetting {
    pub sample_rate: u32,
    pub bitrate: u32,
    pub format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MusicResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<MusicData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_resp: Option<BaseResp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_info: Option<ExtraInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseResp {
    pub status_code: i32,
    pub status_msg: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MusicData {
    pub audio: String,
    pub status: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtraInfo {
    pub music_duration: u64,
    pub music_sample_rate: u32,
    pub music_channel: u32,
    pub bitrate: u32,
    pub music_size: u64,
}

pub struct MusicComposer;

impl MusicComposer {
    pub fn new() -> Self {
        MusicComposer
    }

    pub async fn compose(&self, prompt: &str, lyrics: &str, is_instrumental: bool) -> Result<(String, Option<ExtraInfo>), String> {
        let api_key = env::var("MINIMAX_API_KEY")
            .map_err(|_| "MINIMAX_API_KEY not set".to_string())?;

        let req = MusicRequest {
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
        };

        let client = Client::new();
        let url = format!("{}/music_generation", API_BASE);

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

        let resp_text = response.text().await.map_err(|e| e.to_string())?;
        log::info!("作曲API响应: {}", &resp_text[..resp_text.len().min(500)]);

        let resp: MusicResponse = serde_json::from_str(&resp_text)
            .map_err(|e| format!("JSON解析失败: {}，响应内容: {}", e, &resp_text[..resp_text.len().min(200)]))?;

        // 检查 API 返回的错误
        if let Some(base_resp) = resp.base_resp {
            if base_resp.status_code != 0 {
                return Err(format!("API错误 {}: {}", base_resp.status_code, base_resp.status_msg));
            }
        }

        let audio = resp.data.as_ref()
            .ok_or_else(|| "响应中缺少 data 字段".to_string())?
            .audio
            .clone();

        Ok((audio, resp.extra_info))
    }

    pub async fn compose_with_style(&self, genre: &str, mood: &str, theme: &str, lyrics: &str) -> Result<(String, Option<ExtraInfo>), String> {
        let prompt = format!("{}, {}, {}", genre, mood, theme);
        self.compose(&prompt, lyrics, false).await
    }

    pub async fn compose_instrumental(&self, prompt: &str) -> Result<(String, Option<ExtraInfo>), String> {
        self.compose(prompt, "", true).await
    }
}

impl Default for MusicComposer {
    fn default() -> Self {
        Self::new()
    }
}
