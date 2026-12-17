use std::sync::Arc;


use axum::extract::State;

use crate::AppState;


pub async fn get_entries (State(app): State<Arc<AppState>>) -> String{
    app.get_snapshot().await.to_string()
}
