// Copyright (c) 2026 AI Music Creator
// All rights reserved. This source code is licensed under MIT License.
// Unauthorized copying, distribution, or modification is strictly prohibited.

use std::io::Write;
use std::fs::File;

pub struct AudioUtils;

impl AudioUtils {
    pub fn new() -> Self {
        AudioUtils
    }

    pub fn hex_to_file(&self, hex_data: &str, output_path: &str) -> Result<u64, String> {
        let bytes = hex::decode(hex_data)
            .map_err(|e| format!("Hex decode error: {}", e))?;

        let mut file = File::create(output_path)
            .map_err(|e| format!("File create error: {}", e))?;

        file.write_all(&bytes)
            .map_err(|e| format!("File write error: {}", e))?;

        let size = file.metadata()
            .map_err(|e| format!("Metadata error: {}", e))?
            .len();

        Ok(size)
    }

    pub fn file_to_hex(&self, file_path: &str) -> Result<String, String> {
        let bytes = std::fs::read(file_path)
            .map_err(|e| format!("Read file error: {}", e))?;

        Ok(hex::encode(bytes))
    }

    pub fn save_hex_to_file(hex_data: &str, output_path: &str) -> Result<u64, String> {
        let utils = AudioUtils::new();
        utils.hex_to_file(hex_data, output_path)
    }
}

impl Default for AudioUtils {
    fn default() -> Self {
        Self::new()
    }
}
