// Copyright (c) 2026 AI Music Creator
// All rights reserved. This source code is licensed under MIT License.
// Unauthorized copying, distribution, or modification is strictly prohibited.

use std::io::Write;

pub struct AudioSplicer;

impl AudioSplicer {
    pub fn new() -> Self {
        AudioSplicer
    }

    pub fn hex_to_file(&self, hex_data: &str, output_path: &str) -> Result<(), String> {
        let bytes = hex::decode(hex_data)
            .map_err(|e| format!("Failed to decode hex: {}", e))?;

        let mut file = std::fs::File::create(output_path)
            .map_err(|e| format!("Failed to create file: {}", e))?;

        file.write_all(&bytes)
            .map_err(|e| format!("Failed to write file: {}", e))?;

        Ok(())
    }

    pub fn save_audio(&self, hex_data: &str, output_path: &str) -> Result<u64, String> {
        self.hex_to_file(hex_data, output_path)?;
        let metadata = std::fs::metadata(output_path)
            .map_err(|e| format!("Failed to get file size: {}", e))?;
        Ok(metadata.len())
    }

    pub fn concat_mp3_files(&self, input_files: &[&str], output_path: &str) -> Result<(), String> {
        if input_files.is_empty() {
            return Err("No input files provided".to_string());
        }

        let mut output_file = std::fs::File::create(output_path)
            .map_err(|e| format!("Failed to create output file: {}", e))?;

        for file_path in input_files {
            let bytes = std::fs::read(file_path)
                .map_err(|e| format!("Failed to read {}: {}", file_path, e))?;
            output_file.write_all(&bytes)
                .map_err(|e| format!("Failed to write to output: {}", e))?;
        }

        Ok(())
    }
}

impl Default for AudioSplicer {
    fn default() -> Self {
        Self::new()
    }
}
