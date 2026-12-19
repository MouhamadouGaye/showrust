use axum::{extract::State, response::{IntoResponse, Redirect}, Form};
use serde::Deserialize;
use std::sync::Arc;

use crate::config::settings::AppState;

#[derive(Deserialize)]
pub struct ContactForm {
    pub name: String,
    pub email: String,
    pub message: String,
}

pub(crate) async fn contact(
    State(state): State<Arc<AppState>>,
    Form(form): Form<ContactForm>,
) -> impl IntoResponse {
    if form.name.trim().is_empty() || form.email.trim().is_empty() || form.message.trim().is_empty()
    {
        return Redirect::to("/?contact=error");
    }
    if state.resend_key.is_empty() {
        eprintln!(
            "Contact reçu de {} <{}> mais RESEND_API_KEY n'est pas configurée.",
            form.name, form.email
        );
        return Redirect::to("/?contact=received");
    }
    let payload = serde_json::json!({
        "from": state.from_email,
        "to": [state.to_email],
        "reply_to": form.email,
        "subject": format!("Message Rust Academy — {}", form.name),
        "text": format!("Nom : {}\nE-mail : {}\n\n{}", form.name, form.email, form.message)
    });
    let result = state
        .http
        .post("https://api.resend.com/emails")
        .bearer_auth(&state.resend_key)
        .json(&payload)
        .send()
        .await;
    match result {
        Ok(response) if response.status().is_success() => Redirect::to("/?contact=sent"),
        Ok(response) => {
            eprintln!("Resend a répondu avec le statut {}", response.status());
            Redirect::to("/?contact=error")
        }
        Err(error) => {
            eprintln!("Erreur d'envoi : {error}");
            Redirect::to("/?contact=error")
        }
    }
}
