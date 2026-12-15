use std::{ops::Deref, sync::Arc, thread, time::Duration};

use crate::AppState;

pub async fn worker_thread(app: Arc<AppState>){
    let arc = Arc::clone(&app.store.read().unwrap());
    let mut store = Arc::unwrap_or_clone(arc);
    let mut modified = true;

    loop{
        store.sync_repos().await;

        store.repos[0].update_filelist().await;

        store.repos[0].sync_tjas().await;

        if modified {
            modified = false;
            store.write("./data/store.json");
            *app.store.write().unwrap() = Arc::new(store.clone());
        }
        thread::sleep(Duration::from_mins(1));
    }
}
