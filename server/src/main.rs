use std::{
    process::Output, sync::{Arc},
};

use axum::{Router, routing::get};
use tokio::sync::RwLock;
use tower_http::services::ServeDir;


mod tjaparser;
mod wave;
mod server;
mod worker;
mod ffmpeg;

type ChartList = String;

pub struct AppState{
    pub store: RwLock<Arc<String>>,
}

impl AppState{
    async fn get_snapshot(&self) -> Arc<String>{
        self.store.read().await.clone()
    }
}

#[tokio::main]
async fn main() {


    let app_state = Arc::new(AppState{
        store: RwLock::new(Arc::new(String::new()))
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

    let static_files = ServeDir::new("../client/build");
    let previews = ServeDir::new("./data/previews");

    let router = Router::new()
        .route("/get_charts", get(server::get_entries))
        .nest_service("/preview", previews)
        .fallback_service(static_files)
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind(LISTEN_ADDR).await.unwrap();
    axum::serve(listener, router).await.unwrap();
}

pub const REPO_TEMP_DIR: &str = "./data/tmp/repo";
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


struct ChartEntry {
    title: String,
    subtitle: String,
}



// !cargo r
