use anyhow::Ok;
use axum::Router;
use axum::routing::post;

use crate::handlers::auth_handler::{prompt, set_preamble};
use crate::state::state::AppState;

pub mod handlers;
pub mod state;
pub mod types;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let state = AppState {
        session: Default::default(),
    };
    let app = Router::new()
        .route("/session/{id}/preamble", post(set_preamble))
        .route("/session/{id}/prompt", post(prompt))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
