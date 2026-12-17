use std::{collections::HashMap, path::Path};

use serde::{Deserialize, Serialize};
use tokio::fs;

use crate::{ffmpeg, tjaparser::TjaDescriptor, worker::GitFileTracker};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WaveTracker {
    pub tracker: GitFileTracker,
    pub processed: bool,
}

impl WaveTracker {
    pub async fn new_from_descriptor(
        tja_path: &str,
        descriptor: &TjaDescriptor,
    ) -> Result<Self, ()> {
        let chart_path = Path::new(tja_path).parent().unwrap();
        let Some(wavepath) = &descriptor.wave else {
            println!("Missing wave path");
            return Err(());
        };
        let filepath = Path::new(&wavepath);
        // Only allow audio files next to the .tja
        let Some(filename) = filepath.file_name() else {
            println!("Invalid wave path: {}", wavepath);
            return Err(());
        };
        let path = chart_path.join(filename);

        Ok(WaveTracker {
            tracker: GitFileTracker::new(path.to_str().unwrap().replace("\\", "/")),
            processed: false,
        })
    }

    pub async fn process_if_needed(&mut self, url: &str, descriptor: &TjaDescriptor, hashes: &HashMap<String, String>) {

        // If hash has changed, set unprocessed. Otherwise let be. If there's no hash, just return
        match self.tracker.has_changed(hashes) {
            Ok(hash_opt) => {
                if let Some(hash) = hash_opt {
                    self.tracker.set_unchanged(hash);
                    self.processed = false;
                } else {
                    // If there's not a new hash but the file doesn't exist, we must process.
                    if let Some(hash) = &self.tracker.last_processed_hash && fs::metadata(format!("./data/previews/{hash}.ogg")).await.is_err() {
                        self.processed = false;
                    }
                }
            }
            Err(e) => {
                println!("Failed to get hash for wave file: {}", self.tracker.file_path);
                println!("{e}");
                self.processed = false;
                return;
            }
        }

        // self.processed = true;

        if !self.processed && let Some(hash) = &self.tracker.last_processed_hash{
            match self.process(descriptor, url, hash).await{
                Ok(()) => {
                    self.processed = true;
                    self.tracker.set_unchanged(hash.clone());
                    // println!("Audio processed for wave file: {}", self.tracker.file_path);
                }
                Err(e) => {
                    self.processed = false;
                    println!("Audio process error for wave file {}: {e}", self.tracker.file_path);
                }
            }
        }
    }

    async fn process(&self, descriptor: &TjaDescriptor, repo_url: &str, hash: &str) -> Result<(), String> {
        //https://ese.tjadataba.se/grufkork/snowboll-custom-charts/raw/branch/main/Candy/Candy.ogg
        // https://ese.tjadataba.se/grufkork/snowboll-custom-charts/raw/branch/main/Vision%20Wings/%E9%B8%A2%20Vision%20Wings.ogg
        let demostart = descriptor.demostart.unwrap_or(0.);
        let raw_url = format!("{repo_url}/media/{}", self.tracker.file_path);
        let url = reqwest::Url::parse(&raw_url).unwrap().to_string();
        let temp_path = format!("./data/tmp/audio/{hash}.audio");
        println!("Generating preview for {}", self.tracker.file_path);
        ffmpeg::download_audio(&url, &temp_path).await?;
        let transcode_result = ffmpeg::transcode(hash, demostart).await.map_err(|_|"Transcode failed");
        let _ = fs::remove_file(&temp_path).await;
        transcode_result?;
        Ok(())
    }
}
