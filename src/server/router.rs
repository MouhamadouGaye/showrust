use std::{net::SocketAddr, sync::Arc};

use axum::{routing::{get, post}, Router};
use tower_http::{services::ServeDir, trace::TraceLayer};

use crate::{
    config::settings::AppState,
    routes::{contact, exercises, home, lessons},
};

pub async fn run(state: Arc<AppState>) {
    let app = Router::new()
        .route("/", get(home::home))
        .route("/cours", get(lessons::courses))
        .route("/pratique", get(exercises::practice))
        .route("/contact", post(contact::contact))
        .nest_service("/assets", ServeDir::new("public"))
        .layer(TraceLayer::new_for_http())
        .with_state(state.clone());

    let addr: SocketAddr = format!("{}:{}", state.host, state.port)
        .parse()
        .expect("APP_HOST ou APP_PORT invalide");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Impossible d'ouvrir le port");

    println!("Rust Academy disponible sur http://{addr}");
    axum::serve(listener, app).await.expect("Erreur serveur");
}
