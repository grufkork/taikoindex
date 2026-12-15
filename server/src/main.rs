use std::{
    collections::HashMap, fs, io::BufReader, path, process::{Output, Stdio}, sync::{Arc, RwLock},
};

use axum::Router;
use serde::{Deserialize, Serialize};
use tokio::{io::AsyncReadExt, process::Command};
use tower_http::services::ServeDir;

use crate::{tjaparser::TjaDescriptor, wave::WaveTracker};

mod tjaparser;
mod wave;
mod server;
mod worker;

pub struct AppState{
    pub store: RwLock<Arc<Store>>,
}

impl AppState{
    fn snapshot_store(&self) -> Arc<Store>{
        self.store.read().unwrap().clone()
    }
}

#[tokio::main]
async fn main() {
    let mut store = Store::from_file_or_new("./data/store.json");

    if store
        .repos
        .iter()
        .find(|r| r.repo_name == "snowboll-custom-charts")
        .is_none()
    {
        store.repos.push(Repo::new(
            "grufkork".to_string(),
            "snowboll-custom-charts".to_string(),
        ));
    }

    let app_state = Arc::new(AppState{
        store: RwLock::new(Arc::new(store))
    });

    let worker_state = app_state.clone();
    let worker_thread = std::thread::Builder::new()
        .name("worker".into())
        .spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build().unwrap();
            rt.block_on(worker::worker_thread(worker_state))
        });

    let static_files = ServeDir::new("./static");

    let router = Router::new()
        .fallback_service(static_files)
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind(LISTEN_ADDR).await.unwrap();
    axum::serve(listener, router).await.unwrap();
}

const REPO_TEMP_DIR: &str = "./data/tmp/repo";
const WAVE_PREVIEW_DIR: &str = "./data/previews";

const STATIC_DIR: &str = "../client/build";
const LISTEN_ADDR: &str = "0.0.0.0:9001";


async fn update_index(app: Arc<AppState>){

    // store.sync_repos().await;
    //
    // println!("Updating chartlist");
    // store.repos[0].update_chartlist().await;
    //
    // println!("Parsing tjas");
    // store.repos[0].sync_tjas().await;
    //
    // store.write("./data/store.json");

}

fn print_stdout_stderr(process: &Output) {
    let stdout = String::from_utf8(process.stdout.clone()).unwrap();
    let stderr = String::from_utf8(process.stderr.clone()).unwrap();

    println!("Stdout: {stdout}");
    println!("Stderr: {stderr}");
}

#[derive(Serialize, Deserialize, Clone)]
struct Repo {
    username: String,
    repo_name: String,
    commit_hash: Option<String>,
    tjas: Vec<TjaFile>,
    hashes: HashMap<String, String>,
}

// fn string_from_process() -> String{
//     let mut reader = BufReader::new()
// }

impl Repo {
    fn new(username: String, repo_name: String) -> Repo {
        Repo {
            username,
            repo_name,
            commit_hash: None,
            tjas: Vec::new(),
            hashes: HashMap::new(),
        }
    }

    fn get_url(&self) -> String {
        format!(
            "https://ese.tjadataba.se/{}/{}",
            self.username, self.repo_name
        )
    }

    fn get_pathname(&self) -> String {
        format!("{REPO_TEMP_DIR}/{}_{}", self.username, self.repo_name)
    }

    async fn sync_repo(&self) {
        let repo_path = self.get_pathname();

        let output = Command::new("git")
            .arg("ls-remote")
            .arg(self.get_url())
            // .arg("refs/heads/master")
            .arg("HEAD")
            .output()
            .await
            .unwrap();

        if !output.status.success() {
            println!("Failed to get hash for {}", self.repo_name);
            print_stdout_stderr(&output);
            return;
        }

        let stdout = String::from_utf8(output.stdout).unwrap();
        println!("Output: {stdout}");
        let hash = stdout.split_whitespace().next().unwrap();

        if self
            .commit_hash
            .as_ref()
            .is_none_or(|last_hash| last_hash != hash)
        {
            println!("Hash out of date");

            if fs::exists(&repo_path).unwrap() {
                println!("Repo already exists, refreshing");
                let output = Command::new("git")
                    .args(["-C", &repo_path])
                    .arg("fetch")
                    .arg("--depth=1")
                    .output()
                    .await
                    .unwrap();

                if !output.status.success() {
                    println!("Fetch fail");
                    return;
                }

                let output = Command::new("git")
                    .args(["-C", &repo_path])
                    .arg("reset")
                    .arg("--hard")
                    .arg("FETCH_HEAD")
                    .output()
                    .await
                    .unwrap();

                if !output.status.success() {
                    println!("Reset fail");
                    return;
                }
            } else {
                println!("Repo doesn't exist, cloning...");
                let output = Command::new("git")
                    .arg("clone")
                    .arg("--depth=1")
                    .arg("--no-checkout")
                    .arg("--filter=blob:none")
                    .arg(self.get_url())
                    .arg(&repo_path)
                    .output()
                    .await
                    .unwrap();

                if !output.status.success() {
                    println!("Failed to clone");
                    print_stdout_stderr(&output);
                    return;
                }

                let output = Command::new("git")
                    .arg("-C")
                    .arg(&repo_path)
                    .arg("sparse-checkout")
                    .args(["set", "--no-cone", "*.[tT][jJ][aA]"])
                    .output()
                    .await
                    .unwrap();

                if !output.status.success() {
                    println!("sparse-checkout failedd");
                }

                let output = Command::new("git")
                    .arg("-C")
                    .arg(&repo_path)
                    .arg("checkout")
                    .output()
                    .await
                    .unwrap();

                if !output.status.success() {
                    println!("Checkout failed");
                }
            }
        }
    }

    async fn update_filelist(&mut self) {
        println!("Collecting .tjas...");

        let output = Command::new("git")
            .args(["-C", &self.get_pathname()])
            .args(["-c", "core.quotePath=false"])
            .arg("ls-tree")
            .arg("-r")
            .arg("HEAD")
            .stdout(Stdio::piped())
            .output()
            .await
            .unwrap();

        if !output.status.success() {
            println!("ls-tree failed");
            return;
        }

        print_stdout_stderr(&output);

        let stdout = String::from_utf8(output.stdout).unwrap();

        // let files = stdout.split_whitespace().next().unwrap();

        let mut hm = HashMap::new();
        for line in stdout.lines() {
            // println!("Line: {line:?}");
            let mut parts = line.split_whitespace();
            parts.next();
            parts.next();
            let hash = parts.next().unwrap().to_owned();
            let path = line.split('\t').next_back().unwrap();
            hm.insert(path.to_string(), hash.clone());
            // let filename = path.split("/").last().unwrap();
            if !(path.ends_with(".tja") || path.ends_with(".TJA")) {
                continue;
            }

            if let Some(tjafile) = self.tjas.iter_mut().find(|tjafile| tjafile.tracker.file_path == path) {
            } else {
                self.tjas.push(TjaFile::new(path.to_owned()));
            }
        }

        self.hashes = hm;
    }

    async fn sync_tjas(&mut self) {
        let repo_path = self.get_pathname();
        for tja in &mut self.tjas {
            tja.sync_descriptor(&repo_path, &self.hashes).await;
            // tja.process_wave(&repo_path, &self.hashes).await;
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct TjaFile {
    tracker: GitFileTracker,
    descriptor: Option<TjaDescriptor>,
    wave_tracker: Option<WaveTracker>,
}

impl TjaFile {
    fn new(path: String) -> TjaFile {
        TjaFile {
            tracker: GitFileTracker::new(path),
            descriptor: None,
            wave_tracker: None,
        }
    }

    async fn sync_descriptor(&mut self, repo_path: &str, hashes: &HashMap<String, String>) {
        match self.tracker.has_changed(hashes){
            Ok(Some(remote_hash)) => {
                self.tracker.set_unchanged(remote_hash.clone());
                let path = format!("{repo_path}/{}", self.tracker.file_path);
                if let Ok(file) = fs::read_to_string(&path) {
                    let desc = TjaDescriptor::parse(&file);

                    // If the file has changed, we simply assume we need to reprocess the audio file, 
                    // rather than tracking and diffing eg offset, demo start
                    if let Ok(wt) = WaveTracker::new_from_descriptor(&self.tracker.file_path, &desc).await{
                        self.wave_tracker = Some(wt);
                    }

                    self.descriptor = Some(desc);
                    self.tracker.set_unchanged(remote_hash);
                    println!("Updated descriptor for {path}");
                } else {
                    println!("faild to readd {path}");
                }
            },
            Ok(None) => {
                println!("Descriptor for {} is up to date", self.tracker.file_path);
            },
            Err(e) => {
                println!("Error checking descriptor for {}: {}", self.tracker.file_path, e);
            }
        }

    }

    async fn process_wave(&mut self, repo_path: &str, hashes: &HashMap<String, String>){
        if let Some(wt) = &mut self.wave_tracker && let Some(desc) = &self.descriptor{
            wt.process_if_needed(repo_path, desc, hashes).await;
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct GitFileTracker{
    file_path: String,
    last_processed_hash: Option<String>
}

impl GitFileTracker{
    pub fn new(file_path: String) -> GitFileTracker{
        GitFileTracker{
            file_path,
            last_processed_hash: None
        }
    }

    pub fn has_changed(&mut self, hashes: &HashMap<String, String>) -> Result<Option<String>, String> {
        let Some(remote_hash) = hashes.get(&self.file_path) else{
            return Err(format!("File {} not found in remote hashes", self.file_path));
        };
        if let Some(hash) = &self.last_processed_hash && hash == remote_hash
        {
            println!("Descriptor for {} is up to date", self.file_path);
            return Ok(None);
        }
        Ok(Some(remote_hash.to_string()))
    }

    pub fn set_unchanged(&mut self, new_hash: String){
        self.last_processed_hash = Some(new_hash);

    }
}


#[derive(Serialize, Deserialize, Clone)]
pub struct Store {
    repos: Vec<Repo>,
}

impl Store {
    fn from_file_or_new(path: &str) -> Store {
        if let Ok(raw) = fs::read_to_string(path)
            && let Ok(res) = serde_json::from_str(&raw)
        {
            res
        } else {
            Store { repos: Vec::new() }
        }
    }

    fn write(&self, path: &str) {
        let raw = serde_json::to_string_pretty(self).unwrap();
        fs::write(path, raw).unwrap();
    }

    async fn sync_repos(&mut self) {
        for repo in &mut self.repos {
            repo.sync_repo().await;
        }
    }
}

// !cargo r
