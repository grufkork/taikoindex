use std::{collections::HashMap, path::Path};

use serde::{Deserialize, Serialize};
use tokio::process::Command;

use crate::{GitFileTracker, TjaFile, print_stdout_stderr, tjaparser::TjaDescriptor};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WaveTracker {
    tracker: GitFileTracker,
    processed: bool,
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
        let filename = filepath.file_name().unwrap();
        let path = chart_path.join(filename);

        // let output = Command::new("git")
        //     .args(["-C", repo_path])
        //     .arg("ls-files")
        //     .args(["-s", path.to_str().unwrap()])
        //     .output()
        //     .await
        //     .unwrap();
        //
        // if !output.status.success() {
        //     println!("Failed to get hash for wave");
        //     print_stdout_stderr(&output);
        //     return Err(());
        // }

        // let stdout = String::from_utf8(output.stdout).unwrap();
        // println!("Output: {stdout}");
        // let hash = stdout.split_whitespace().nth(1).unwrap();
        // println!("Hash for wave {path:?}: {hash}");
        Ok(WaveTracker {
            tracker: GitFileTracker::new(path.to_str().unwrap().into()),
            processed: false,
        })
    }

    pub async fn process_if_needed(&mut self, repo_path: &str, descriptor: &TjaDescriptor, hashes: &HashMap<String, String>) {
        match self.tracker.has_changed(hashes) {
            Ok(hash) => {
                if let Some(hash) = hash{
                    self.process(repo_path, descriptor).await;
                    self.tracker.set_unchanged(hash);
                }else{
                    println!("Wave up to date: {}", self.tracker.file_path);
                }
            }
            Err(_) => {
                println!("Failed to get hash for wave file: {}", self.tracker.file_path);
            }
        }
    }

    async fn process(&mut self, repo_path: &str, descriptor: &TjaDescriptor){
        
    }
}
