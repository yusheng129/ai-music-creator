// Copyright (c) 2026 AI Music Creator
// All rights reserved. This source code is licensed under MIT License.
// Unauthorized copying, distribution, or modification is strictly prohibited.

mod lyrics;
mod voice;
mod music;
mod editor;
mod audio;

use log;
use actix_web::{web, App, HttpResponse, HttpServer, ResponseError};
use actix_cors::Cors;
use actix_multipart::Multipart;
use serde::{Deserialize, Serialize};
use std::env;
use std::io::Write;
use futures_util::StreamExt;
use chrono::Local;
use uuid::Uuid;

pub mod error {
    use thiserror::Error;

    #[derive(Error, Debug)]
    pub enum MusicError {
        #[error("API request failed: {0}")]
        ApiError(String),
        #[error("Parse error: {0}")]
        ParseError(String),
        #[error("Config error: {0}")]
        ConfigError(String),
    }

    impl serde::Serialize for MusicError {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: serde::Serializer,
        {
            serializer.serialize_str(self.to_string().as_ref())
        }
    }
}

impl ResponseError for error::MusicError {
    fn error_response(&self) -> HttpResponse {
        HttpResponse::InternalServerError().json(serde_json::json!({
            "error": self.to_string()
        }))
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        ApiResponse {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn err(msg: &str) -> Self {
        ApiResponse {
            success: false,
            data: None,
            error: Some(msg.to_string()),
        }
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();
    env_logger::init();

    // 确保上传目录存在
    std::fs::create_dir_all("uploads").ok();
    std::fs::create_dir_all("voices").ok();

    let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("PORT").unwrap_or_else(|_| "8081".to_string());
    let addr = format!("{}:{}", host, port);

    log::info!("Starting AI Music Creator (模块化版) at http://{}", addr);

    HttpServer::new(|| {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .wrap(cors)
            .app_data(web::JsonConfig::default().limit(50 * 1024 * 1024)) // JSON body 限制 50MB
            .app_data(web::PayloadConfig::default().limit(50 * 1024 * 1024)) // payload 限制 50MB
            .route("/health", web::get().to(health_check))
            .service(
                web::scope("/api")
                    // 歌词模块
                    .route("/lyrics/generate", web::post().to(lyrics_handler))
                    .route("/lyrics/edit", web::post().to(lyrics_edit_handler))
                    // 作曲模块
                    .route("/music/compose", web::post().to(music_handler))
                    // 音色模块
                    .route("/voice/preprocess", web::post().to(voice_preprocess_handler))
                    .route("/voice/preprocess/file", web::post().to(voice_preprocess_file_handler))
                    .route("/voice/cover", web::post().to(voice_cover_handler))
                    .route("/voice/cover/direct", web::post().to(voice_cover_direct_handler))
                    .route("/voice/upload", web::post().to(voice_upload_handler))
                    .route("/voice/save", web::post().to(voice_save_handler))
                    .route("/voice/list", web::get().to(voice_list_handler))
                    .route("/voice/delete/{id}", web::delete().to(voice_delete_handler))
                    // 音频处理模块
                    .route("/audio/save", web::post().to(audio_save_handler))
                    // 文件服务
                    .route("/uploads/{filename}", web::get().to(static_file_handler))
            )
    })
    .bind(&addr)?
    .run()
    .await
}

async fn health_check() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "ok",
        "service": "ai-music-creator",
        "version": "0.3.0",
        "modules": ["lyrics", "music", "voice", "editor", "audio"]
    }))
}

// ============ 歌词模块 ============

#[derive(Debug, Deserialize)]
struct LyricsRequest {
    theme: String,
    genre: Option<String>,
    mood: Option<String>,
}

async fn lyrics_handler(req: web::Json<LyricsRequest>) -> HttpResponse {
    let generator = lyrics::LyricsGenerator::new();
    let genre = req.genre.as_deref().unwrap_or("流行");
    let mood = req.mood.as_deref().unwrap_or("欢快");

    match generator.generate_full_song(&req.theme, genre, mood).await {
        Ok(resp) => HttpResponse::Ok().json(ApiResponse::ok(resp)),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(&e)),
    }
}

#[derive(Debug, Deserialize)]
struct LyricsEditRequest {
    lyrics: String,
    instruction: String,
}

async fn lyrics_edit_handler(req: web::Json<LyricsEditRequest>) -> HttpResponse {
    let generator = lyrics::LyricsGenerator::new();

    match generator.edit_lyrics(&req.lyrics, &req.instruction).await {
        Ok(resp) => HttpResponse::Ok().json(ApiResponse::ok(resp)),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(&e)),
    }
}

// ============ 作曲模块 ============

#[derive(Debug, Deserialize)]
struct MusicRequest {
    genre: String,
    mood: String,
    theme: String,
    lyrics: String,
}

async fn music_handler(req: web::Json<MusicRequest>) -> HttpResponse {
    let composer = music::MusicComposer::new();

    match composer.compose_with_style(&req.genre, &req.mood, &req.theme, &req.lyrics).await {
        Ok((audio, extra_info)) => HttpResponse::Ok().json(ApiResponse::ok(serde_json::json!({
            "audio": audio,
            "extra_info": extra_info
        }))),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(&e)),
    }
}

// ============ 音色模块 ============

#[derive(Debug, Deserialize)]
struct VoicePreprocessRequest {
    audio_url: String,
}

async fn voice_preprocess_handler(req: web::Json<VoicePreprocessRequest>) -> HttpResponse {
    let cloner = voice::VoiceCloner::new();

    match cloner.preprocess(&req.audio_url).await {
        Ok(result) => HttpResponse::Ok().json(ApiResponse::ok(serde_json::json!({
            "cover_feature_id": result.cover_feature_id,
            "formatted_lyrics": result.formatted_lyrics,
            "structure_result": result.structure_result,
            "audio_duration": result.audio_duration
        }))),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(&e)),
    }
}

// 处理本地文件上传后的预处理
#[derive(Debug, Deserialize)]
struct VoicePreprocessFileRequest {
    file_path: String,
}

async fn voice_preprocess_file_handler(req: web::Json<VoicePreprocessFileRequest>) -> HttpResponse {
    // 读取文件并转base64
    let file_data = match std::fs::read(&req.file_path) {
        Ok(data) => data,
        Err(e) => return HttpResponse::BadRequest().json(ApiResponse::<()>::err(&format!("读取文件失败: {}", e))),
    };

    // 使用base64简单编码
    let base64_data = base64::encode(&file_data);

    let cloner = voice::VoiceCloner::new();
    match cloner.preprocess_with_base64(&base64_data).await {
        Ok(result) => HttpResponse::Ok().json(ApiResponse::ok(serde_json::json!({
            "cover_feature_id": result.cover_feature_id,
            "formatted_lyrics": result.formatted_lyrics,
            "structure_result": result.structure_result,
            "audio_duration": result.audio_duration
        }))),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(&e)),
    }
}

#[derive(Debug, Deserialize)]
struct VoiceCoverRequest {
    cover_feature_id: String,
    prompt: String,
    lyrics: Option<String>,
}

async fn voice_cover_handler(req: web::Json<VoiceCoverRequest>) -> HttpResponse {
    let cover = voice::VoiceCover::new();

    match cover.generate(&req.cover_feature_id, &req.prompt, req.lyrics.as_deref()).await {
        Ok(audio) => HttpResponse::Ok().json(ApiResponse::ok(serde_json::json!({
            "audio": audio
        }))),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(&e)),
    }
}

// 第三种模式：直接用音频base64生成翻唱
#[derive(Debug, Deserialize)]
struct VoiceCoverDirectRequest {
    audio_base64: String,
    prompt: String,
    lyrics: Option<String>,
}

async fn voice_cover_direct_handler(req: web::Json<VoiceCoverDirectRequest>) -> HttpResponse {
    let cover = voice::VoiceCover::new();

    log::info!("收到直接翻唱请求，audio_base64长度: {}", req.audio_base64.len());

    match cover.generate_direct(&req.audio_base64, &req.prompt, req.lyrics.as_deref()).await {
        Ok(audio) => HttpResponse::Ok().json(ApiResponse::ok(serde_json::json!({
            "audio": audio
        }))),
        Err(e) => {
            log::error!("直接翻唱失败: {}", e);
            HttpResponse::InternalServerError().json(ApiResponse::<()>::err(&e))
        }
    }
}

// 文件上传处理
async fn voice_upload_handler(mut payload: Multipart) -> HttpResponse {
    let mut file_path = String::new();

    while let Some(item) = payload.next().await {
        let mut field = match item {
            Ok(f) => f,
            Err(e) => return HttpResponse::BadRequest().json(ApiResponse::<()>::err(&format!("上传失败: {}", e))),
        };

        let content_disposition = field.content_disposition();
        let filename = content_disposition
            .get_filename()
            .unwrap_or_else(|| "audio.mp3");

        let file_id = Uuid::new_v4().to_string();
        let ext = std::path::Path::new(filename)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("mp3");
        let saved_filename = format!("{}.{}", file_id, ext);
        let saved_path = format!("uploads/{}", saved_filename);

        let mut f = match std::fs::File::create(&saved_path) {
            Ok(f) => f,
            Err(e) => return HttpResponse::InternalServerError().json(ApiResponse::<()>::err(&format!("创建文件失败: {}", e))),
        };

        while let Some(chunk) = field.next().await {
            match chunk {
                Ok(data) => {
                    if let Err(e) = f.write_all(&data) {
                        return HttpResponse::InternalServerError().json(ApiResponse::<()>::err(&format!("写入文件失败: {}", e)));
                    }
                }
                Err(e) => return HttpResponse::BadRequest().json(ApiResponse::<()>::err(&format!("读取数据失败: {}", e))),
            }
        }

        file_path = saved_path;
    }

    if file_path.is_empty() {
        return HttpResponse::BadRequest().json(ApiResponse::<()>::err("未上传文件"));
    }

    // 返回文件路径（相对路径，供前端使用）
    HttpResponse::Ok().json(ApiResponse::ok(serde_json::json!({
        "file_path": file_path,
        "file_url": format!("/uploads/{}", std::path::Path::new(&file_path).file_name().unwrap().to_str().unwrap())
    })))
}

#[derive(Debug, Deserialize)]
struct VoiceSaveRequest {
    name: String,
    cover_feature_id: String,
    file_path: Option<String>,
    formatted_lyrics: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct VoiceProfile {
    id: String,
    name: String,
    cover_feature_id: String,
    created_at: String,
    file_path: Option<String>,
    formatted_lyrics: Option<String>,
}

fn get_voices_path() -> std::path::PathBuf {
    std::path::PathBuf::from("voices.json")
}

fn load_voices() -> Vec<VoiceProfile> {
    let path = get_voices_path();
    if let Ok(content) = std::fs::read_to_string(&path) {
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        Vec::new()
    }
}

fn save_voices(voices: &[VoiceProfile]) -> Result<(), String> {
    let path = get_voices_path();
    let json = serde_json::to_string_pretty(voices).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

async fn voice_save_handler(req: web::Json<VoiceSaveRequest>) -> HttpResponse {
    let voices = &mut load_voices();

    let profile = VoiceProfile {
        id: Uuid::new_v4().to_string(),
        name: req.name.clone(),
        cover_feature_id: req.cover_feature_id.clone(),
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        file_path: req.file_path.clone(),
        formatted_lyrics: req.formatted_lyrics.clone(),
    };

    let profile_id = profile.id.clone();
    let profile_name = profile.name.clone();
    voices.push(profile);

    if let Err(e) = save_voices(voices) {
        return HttpResponse::InternalServerError().json(ApiResponse::<()>::err(&e));
    }

    HttpResponse::Ok().json(ApiResponse::ok(serde_json::json!({
        "id": profile_id,
        "name": profile_name,
        "message": "音色保存成功"
    })))
}

async fn voice_list_handler() -> HttpResponse {
    let voices = load_voices();
    HttpResponse::Ok().json(ApiResponse::ok(voices))
}

async fn voice_delete_handler(path: web::Path<String>) -> HttpResponse {
    let id = path.into_inner();
    let voices = &mut load_voices();

    if let Some(pos) = voices.iter().position(|v| v.id == id) {
        voices.remove(pos);
        if let Err(e) = save_voices(voices) {
            return HttpResponse::InternalServerError().json(ApiResponse::<()>::err(&e));
        }
        HttpResponse::Ok().json(ApiResponse::ok(serde_json::json!({ "message": "删除成功" })))
    } else {
        HttpResponse::NotFound().json(ApiResponse::<()>::err("音色不存在"))
    }
}

// ============ 音频处理模块 ============

#[derive(Debug, Deserialize)]
struct AudioSaveRequest {
    hex_data: String,
    output_path: String,
}

async fn audio_save_handler(req: web::Json<AudioSaveRequest>) -> HttpResponse {
    let hex_len = req.hex_data.len();
    log::info!("收到保存请求，hex长度: {} (约{}MB)", hex_len, hex_len / 1024 / 1024);

    // 限制最大音频大小 (50MB hex ≈ 25MB 二进制)
    const MAX_HEX_SIZE: usize = 100 * 1024 * 1024;
    if hex_len > MAX_HEX_SIZE {
        log::error!("音频数据过大: {}", hex_len);
        return HttpResponse::BadRequest().json(ApiResponse::<()>::err(&format!("音频数据过大: {}MB", hex_len / 1024 / 1024)));
    }

    match audio::AudioUtils::save_hex_to_file(&req.hex_data, &req.output_path) {
        Ok(size) => {
            log::info!("保存成功: {} bytes", size);
            HttpResponse::Ok().json(ApiResponse::ok(serde_json::json!({
                "file_size": size,
                "path": req.output_path
            })))
        },
        Err(e) => {
            log::error!("保存失败: {}", e);
            HttpResponse::InternalServerError().json(ApiResponse::<()>::err(&e))
        }
    }
}

// ============ 静态文件服务 ============

async fn static_file_handler(path: web::Path<String>) -> HttpResponse {
    let filename = path.into_inner();
    let file_path = format!("uploads/{}", filename);

    match std::fs::read(&file_path) {
        Ok(data) => {
            let content_type = if filename.ends_with(".mp3") {
                "audio/mpeg"
            } else if filename.ends_with(".wav") {
                "audio/wav"
            } else {
                "application/octet-stream"
            };

            HttpResponse::Ok()
                .content_type(content_type)
                .body(data)
        }
        Err(_) => HttpResponse::NotFound().body("File not found"),
    }
}
