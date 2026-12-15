use std::sync::Arc;
use itertools::Itertools;

use serde::{de, Deserialize};

use axum::{extract::{Query, State}, response::IntoResponse};

use crate::AppState;


pub async fn get_entries (State(app): State<Arc<AppState>>) -> String{
    app.get_snapshot().await.to_string()
}
