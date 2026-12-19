use std::{env, sync::Arc};

#[derive(Clone)]
pub struct AppState {
    pub http: reqwest::Client,
    pub resend_key: String,
    pub to_email: String,
    pub from_email: String,
    pub whatsapp: String,
    pub host: String,
    pub port: u16,
}

pub fn load() -> Arc<AppState> {
    Arc::new(AppState {
        http: reqwest::Client::new(),
        resend_key: env::var("RESEND_API_KEY").unwrap_or_default(),
        to_email: env::var("CONTACT_TO_EMAIL").unwrap_or_else(|_| "hello@example.com".into()),
        from_email: env::var("CONTACT_FROM_EMAIL")
            .unwrap_or_else(|_| "onboarding@resend.dev".into()),
        whatsapp: env::var("WHATSAPP_NUMBER").unwrap_or_else(|_| "33600000000".into()),
        host: env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".into()),
        port: env::var("APP_PORT")
            .unwrap_or_else(|_| "3001".into())
            .parse()
            .expect("APP_PORT doit être un nombre"),
    })
}
