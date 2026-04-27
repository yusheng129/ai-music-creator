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
pub struct CoverRequest {
    pub model: String,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lyrics: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_base64: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_feature_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_setting: Option<AudioSetting>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<CoverData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_resp: Option<BaseResp>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseResp {
    pub status_code: i32,
    pub status_msg: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverData {
    pub audio: String,
    pub status: i32,
}

pub struct VoiceCover;

impl VoiceCover {
    pub fn new() -> Self {
        VoiceCover
    }

    // 用 cover_feature_id 方式（已有方法）
    pub async fn generate(&self, cover_feature_id: &str, prompt: &str, lyrics: Option<&str>) -> Result<String, String> {
        // 验证 prompt 长度: music-cover 要求 [10, 300] 字符
        if prompt.len() < 10 {
            return Err(format!("prompt 长度不能少于10字符，当前: {}字符", prompt.len()));
        }
        if prompt.len() > 300 {
            return Err(format!("prompt 长度不能超过300字符，当前: {}字符", prompt.len()));
        }

        // 验证 lyrics 长度: 使用 cover_feature_id 时要求 [10, 1000] 字符
        if let Some(lyrics_str) = lyrics {
            if lyrics_str.len() < 10 {
                return Err(format!("歌词长度不能少于10字符，当前: {}字符", lyrics_str.len()));
            }
            if lyrics_str.len() > 1000 {
                return Err(format!("歌词长度不能超过1000字符，当前: {}字符", lyrics_str.len()));
            }
        }

        let api_key = env::var("MINIMAX_API_KEY")
            .map_err(|_| "MINIMAX_API_KEY not set".to_string())?;

        let req = CoverRequest {
            model: "music-cover".to_string(),
            prompt: prompt.to_string(),
            lyrics: lyrics.map(|s| s.to_string()),
            audio_base64: None,
            cover_feature_id: Some(cover_feature_id.to_string()),
            audio_setting: Some(AudioSetting {
                sample_rate: 44100,
                bitrate: 256000,
                format: "mp3".to_string(),
            }),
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
        log::info!("API响应: {}", &resp_text[..resp_text.len().min(500)]);

        let resp: CoverResponse = serde_json::from_str(&resp_text)
            .map_err(|e| format!("JSON解析失败: {}，响应内容: {}", e, &resp_text[..resp_text.len().min(200)]))?;

        if let Some(base_resp) = resp.base_resp {
            if base_resp.status_code != 0 {
                return Err(format!("API错误 {}: {}", base_resp.status_code, base_resp.status_msg));
            }
        }

        let audio = resp.data
            .ok_or_else(|| "响应中缺少 data 字段".to_string())?
            .audio;

        Ok(audio)
    }

    // 新方法：直接用音频 base64 生成翻唱（一步到位，避免 cover_feature_id 的问题）
    pub async fn generate_direct(&self, audio_base64: &str, prompt: &str, lyrics: Option<&str>) -> Result<String, String> {
        // 验证 prompt 长度
        if prompt.len() < 10 {
            return Err(format!("prompt 长度不能少于10字符，当前: {}字符", prompt.len()));
        }
        if prompt.len() > 300 {
            return Err(format!("prompt 长度不能超过300字符，当前: {}字符", prompt.len()));
        }

        // 验证 lyrics 长度
        if let Some(lyrics_str) = lyrics {
            if lyrics_str.len() < 10 {
                return Err(format!("歌词长度不能少于10字符，当前: {}字符", lyrics_str.len()));
            }
            if lyrics_str.len() > 1000 {
                return Err(format!("歌词长度不能超过1000字符，当前: {}字符", lyrics_str.len()));
            }
        }

        let api_key = env::var("MINIMAX_API_KEY")
            .map_err(|_| "MINIMAX_API_KEY not set".to_string())?;

        let req = CoverRequest {
            model: "music-cover".to_string(),
            prompt: prompt.to_string(),
            lyrics: lyrics.map(|s| s.to_string()),
            audio_base64: Some(audio_base64.to_string()),
            cover_feature_id: None,
            audio_setting: Some(AudioSetting {
                sample_rate: 44100,
                bitrate: 256000,
                format: "mp3".to_string(),
            }),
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
        log::info!("API响应: {}", &resp_text[..resp_text.len().min(500)]);

        let resp: CoverResponse = serde_json::from_str(&resp_text)
            .map_err(|e| format!("JSON解析失败: {}，响应内容: {}", e, &resp_text[..resp_text.len().min(200)]))?;

        if let Some(base_resp) = resp.base_resp {
            if base_resp.status_code != 0 {
                return Err(format!("API错误 {}: {}", base_resp.status_code, base_resp.status_msg));
            }
        }

        let audio = resp.data
            .ok_or_else(|| "响应中缺少 data 字段".to_string())?
            .audio;

        Ok(audio)
    }
}

impl Default for VoiceCover {
    fn default() -> Self {
        Self::new()
    }
}
