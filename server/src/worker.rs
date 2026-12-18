use std::{collections::HashMap, sync::Arc, thread, time::Duration};

use itertools::Itertools;
use serde::{Deserialize, Serialize};
use tokio::{fs, process::Command};

use crate::{AppState, ChartList, REPO_TEMP_DIR, print_stdout_stderr, tjaparser::{CourseType, TjaDescriptor}, wave::WaveTracker};


struct StoreWrapper{
    store: Store,
    app_state: Arc<AppState>,
}

impl StoreWrapper{
    async fn write(&self){
        self.store.write("./data/store.json").await;
        let list = self.store.to_chart_entries();
        *self.app_state.store.write().await = Arc::new(list);
    }
}

pub async fn worker_thread(app: Arc<AppState>){
    let store = Store::from_file_or_new("./data/store.json").await;

    let mut wrapper = StoreWrapper{
        store,
        app_state: app
    };

    for line in fs::read_to_string("./source_repos.txt").await.unwrap().lines() {
        if let Some((uname, rname)) = line.split_once(' ') {
            let uname = uname.trim();
            let rname = rname.trim();
            if wrapper.store
                .repos
                .iter()
                .find(|r| r.username == uname && r.repo_name == rname)
                .is_none()
            {
                wrapper.store.repos.push(Repo::new(uname.into(), rname.into()));
            }
        }
    }

    wrapper.write().await;
    // let mut modified = true;


    loop{
        // Print current time 
        let now = chrono::Local::now();
        println!("--- Starting sync at {} ---", now.format("%Y-%m-%d %H:%M:%S"));

        for repo in &mut wrapper.store.repos{
            println!(" --- Processing {}/{} ---", repo.username, repo.repo_name);
            repo.sync_repo().await;
            repo.update_filelist().await;

            repo.sync_tjas().await;
            repo.process_waves().await;
        }

        // if modified {
        wrapper.write().await;
            // modified = false;
        // }
        println!("--- Ready! ---");
        thread::sleep(Duration::from_mins(117));
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Store {
    repos: Vec<Repo>,
}

impl Store {
    async fn from_file_or_new(path: &str) -> Store {
        if let Ok(raw) = fs::read_to_string(path).await
            && let Ok(res) = serde_json::from_str(&raw)
        {
            res
        } else {
            Store { repos: Vec::new() }
        }
    }

    async fn write(&self, path: &str) {
        let raw = serde_json::to_string_pretty(self).unwrap();
        fs::write(path, raw).await.unwrap();
    }

    fn to_chart_entries (&self) -> ChartList {
        let mut charts = vec![];
        for repo in &self.repos{
            for tja in &repo.tjas{
                if let Some(entry) = tja.csv_serialise(format!("{}/{}", repo.username, repo.repo_name).as_str()){
                    charts.push(entry);
                }
            }
        }

        charts.join("\n")
    }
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

    fn get_local_path(&self) -> String {
        format!("{REPO_TEMP_DIR}/{}_{}", self.username, self.repo_name)
    }

    async fn sync_repo(&mut self) {
        let repo_path = self.get_local_path();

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
        let hash = stdout.split_whitespace().next().unwrap();

        if self
            .commit_hash
            .as_ref()
            .is_none_or(|last_hash| last_hash != hash) || fs::metadata(&repo_path).await.is_err()
        {
            println!("Hash out of date");

            if std::fs::exists(&repo_path).unwrap() {
                println!("Repo already exists, refreshing");
                let output = Command::new("git")
                    .args(["-C", &repo_path])
                    .arg("fetch")
                    // .arg("--depth=1")
                    .output()
                    .await
                    .unwrap();

                if !output.status.success() {
                    println!("Fetch fail");
                    print_stdout_stderr(&output);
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
                    print_stdout_stderr(&output);
                    return;
                }
                self.commit_hash = Some(hash.to_string());
            } else {
                println!("Repo doesn't exist, cloning...");
                let output = Command::new("git")
                    .arg("clone")
                    // .arg("--depth=1")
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
                    print_stdout_stderr(&output);
                    return;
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
                    print_stdout_stderr(&output);
                    return;
                }
                self.commit_hash = Some(hash.to_string());
            }
        }
    }

    async fn update_filelist(&mut self) {
        println!("Collecting .tjas...");

        let output = Command::new("git")
            .args(["-C", &self.get_local_path()])
            .args(["-c", "core.quotePath=false"])
            .arg("ls-tree")
            .arg("-r")
            .arg("HEAD")
            .output()
            .await
            .unwrap();

        if !output.status.success() {
            println!("ls-tree failed");
            print_stdout_stderr(&output);
            return;
        }
        let ls_tree = String::from_utf8(output.stdout).unwrap();




        let output = Command::new("git")
            .args(["-C", &self.get_local_path()])
            .args(["-c", "core.quotePath=false"])
            .arg("log")
            .args(["--format=C %at", "--name-status", "--no-renames", "--", ":(icase)*.tja"])
            .output()
            .await
            .unwrap();

        if !output.status.success() {
            println!("git log failed");
            print_stdout_stderr(&output);
            return;
        }
        let log_output = String::from_utf8(output.stdout).unwrap();

        let mut date_hashmap: HashMap<String, (u64, u64)> = HashMap::new();
        let mut current_date = 0;
        for line in log_output.lines(){
            if let Some(c) = line.chars().nth(0){
                match c{
                    'C' => {
                        current_date = line.split_whitespace().nth(1).unwrap_or("0").parse::<u64>().unwrap_or(0);
                    },
                    'A' | 'M' => {
                        if let Some((_, filename)) = line.split_once('\t'){
                            if let Some((creation, _edit)) = date_hashmap.get_mut(filename){
                                *creation = current_date;
                            }else{
                                date_hashmap.insert(filename.to_string(), (current_date, current_date));
                            }
                        }
                    },
                    _=> ()
                }
            }
        }


        let mut hm = HashMap::new();
        for line in ls_tree.lines() {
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
                if let Some((creation, modification)) = date_hashmap.get(path){
                    tjafile.creation_time = Some(*creation);
                    tjafile.modification_time = Some(*modification);
                }
            } else {
                let mut new_tja = TjaFile::new(path.to_owned());
                if let Some((creation, modification)) = date_hashmap.get(path){
                    new_tja.creation_time = Some(*creation);
                    new_tja.modification_time = Some(*modification);
                }
                self.tjas.push(new_tja);
            }
        }

        self.hashes = hm;
    }

    async fn sync_tjas(&mut self) {
        let repo_path = self.get_local_path();
        for tja in &mut self.tjas {
            tja.sync_descriptor(&repo_path, &self.hashes).await;
            // tja.process_wave(&repo_path, &self.hashes).await;
        }
    }

    async fn process_waves(&mut self) {
        let url = self.get_url();
        for tja in &mut self.tjas {
            tja.process_wave(&url, &self.hashes).await;
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct TjaFile {
    tracker: GitFileTracker,
    creation_time: Option<u64>,
    modification_time: Option<u64>,
    descriptor: Option<TjaDescriptor>,
    wave_tracker: Option<WaveTracker>,
}

impl TjaFile {
    fn new(path: String) -> TjaFile {
        TjaFile {
            tracker: GitFileTracker::new(path),
            descriptor: None,
            wave_tracker: None,
            creation_time: None,
            modification_time: None,
        }
    }

    async fn sync_descriptor(&mut self, repo_path: &str, hashes: &HashMap<String, String>) {
        match self.tracker.has_changed(hashes){
            Ok(Some(remote_hash)) => {
                self.tracker.set_unchanged(remote_hash.clone());
                let path = format!("{repo_path}/{}", self.tracker.file_path);
                if let Ok(file) = fs::read_to_string(&path).await {
                    let desc = TjaDescriptor::parse(&file);

                    // If the file has changed, we simply assume we need to reprocess the audio file, 
                    // rather than tracking and diffing eg offset, demo start
                    if let Ok(wt) = WaveTracker::new_from_descriptor(&self.tracker.file_path, &desc).await{
                        self.wave_tracker = Some(wt);
                    }

                    self.descriptor = Some(desc);
                    self.tracker.set_unchanged(remote_hash);
                    println!("Updated descriptor for {}", self.tracker.file_path);
                } else {
                    println!("faild to readd {path}");
                }
            },
            Ok(None) => {
                // println!("Descriptor for {} is up to date", self.tracker.file_path);
            },
            Err(e) => {
                println!("Error checking descriptor for {}: {}", self.tracker.file_path, e);
            }
        }

    }

    pub fn csv_serialise(&self, repo_path: &str) -> Option<String> {
        fn sanitise(input: &str) -> String {
            input.replace(['\t', '\n'], " ")
        }

        if let Some(descriptor) = &self.descriptor{
            let mut res = if let Some(wave) = &self.wave_tracker && wave.processed && let Some(preview_hash) = &wave.tracker.last_processed_hash{
                preview_hash
            }else{
                ""
            }.to_string();
            res += "\t";

            // Drop filename
            let file_dir = self.tracker.file_path.split('/').rev().skip(1).collect::<Vec<&str>>().iter().rev().join("/");
            let path = format!("{repo_path}/src/branch/HEAD/{}", file_dir);

            let mut path_parts = file_dir.split('/');
            let root_folder = match path_parts.next() {
                Some(root_folder) if path_parts.next().is_some() => root_folder,
                _ => "",
            };

            let courses = [CourseType::Easy, CourseType::Normal, CourseType::Hard, CourseType::Oni, CourseType::Ura].map(|difficulty| {
                descriptor.courses.iter().find(|course| course.difficulty == difficulty).map(|course| format!("{}\t{}", course.level, course.notes_per_second)).unwrap_or("\t".to_string())
            }).join("\t");

            res += 
                &format!("{path}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", 
                    sanitise(&self.creation_time.unwrap_or(0).to_string()),
                    sanitise(&self.modification_time.unwrap_or(0).to_string()),
                    sanitise(descriptor.title.as_ref().unwrap_or(&"".to_string())),
                    sanitise(descriptor.titleen.as_ref().unwrap_or(&"".to_string())),
                    sanitise(descriptor.titleja.as_ref().unwrap_or(&"".to_string())),
                    sanitise(descriptor.subtitle.as_ref().unwrap_or(&"".to_string())),
                    sanitise(descriptor.subtitleen.as_ref().unwrap_or(&"".to_string())),
                    sanitise(descriptor.subtitleja.as_ref().unwrap_or(&"".to_string())),
                    sanitise(descriptor.maker.as_ref().unwrap_or(&"".to_string())),
                    descriptor.bpm.map(|bpm| bpm.to_string()).unwrap_or(String::new()),
                    root_folder,
                    courses,
                );

            Some(res)
        }else{
            None
        }
    }

    async fn process_wave(&mut self, url: &str, hashes: &HashMap<String, String>){
        if let Some(wt) = &mut self.wave_tracker && let Some(desc) = &self.descriptor{
            wt.process_if_needed(url, desc, hashes).await;
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GitFileTracker{
    pub file_path: String,
    pub(crate) last_processed_hash: Option<String>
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
            // println!("Descriptor for {} is up to date", self.file_path);
            return Ok(None);
        }
        Ok(Some(remote_hash.to_string()))
    }

    pub fn set_unchanged(&mut self, new_hash: String){
        self.last_processed_hash = Some(new_hash);

    }
}
