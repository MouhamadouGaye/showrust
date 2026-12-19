use axum::{
    extract::State,
    response::{Html, IntoResponse, Redirect},
    routing::{get, post},
    Form, Router,
};
use maud::{html, Markup, DOCTYPE};
use serde::Deserialize;
use std::{env, net::SocketAddr, sync::Arc};
use tower_http::{services::ServeDir, trace::TraceLayer};

#[derive(Clone)]
struct AppState {
    http: reqwest::Client,
    resend_key: String,
    to_email: String,
    from_email: String,
    whatsapp: String,
}

#[derive(Deserialize)]
struct ContactForm {
    name: String,
    email: String,
    message: String,
}

fn shell(title: &str, active: &str, body: Markup, whatsapp: &str) -> Markup {
    let wa = whatsapp.trim_start_matches('+');
    html! {
        (DOCTYPE)
        html lang="fr" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="theme-color" content="#101827";
                title { (title) " — Rust Academy" }
                meta name="description" content="Apprenez Rust avec un parcours clair, pratique et progressif." ;
                link rel="stylesheet" href="/assets/style.css";
            }
            body {
                header.site-header {
                    a.brand href="/" { span.brand-mark { "R" } "rust" span.brand-accent { "academy" } }
                    nav {
                        a class={(if active == "home" { "active" } else { "" })} href="/" { "Accueil" }
                        a class={(if active == "courses" { "active" } else { "" })} href="/cours" { "Les cours" }
                        a class={(if active == "practice" { "active" } else { "" })} href="/pratique" { "Pratique" }
                    }
                    a.header-cta href="/#contact" { "Nous contacter" }
                }
                main { (body) }
                footer.site-footer {
                    div.footer-brand { "rust" span.brand-accent { "academy" } }
                    p { "Apprendre Rust. Construire avec confiance." }
                    div.footer-links {
                        a href="/cours" { "Cours" }
                        a href="/pratique" { "Pratique" }
                        a href={(format!("https://wa.me/{}", wa))} target="_blank" rel="noreferrer" { "WhatsApp ↗" }
                    }
                    small { "© 2026 Rust Academy. Fait avec Rust." }
                }
                a.whatsapp-float href={(format!("https://wa.me/{}", wa))} target="_blank" rel="noreferrer" aria-label="Contacter sur WhatsApp" { "✆" }
            }
        }
    }
}

async fn home(State(state): State<Arc<AppState>>) -> Html<String> {
    let body = html! {
        section.hero.container {
            div.hero-copy {
                div.eyebrow { span.pulse {} " LE LANGAGE QUI VA PLUS LOIN" }
                h1 { "Passez à Rust." br; span.gradient-text { "Pensez autrement." } }
                p.hero-lead { "Apprenez un langage moderne, performant et fiable. Un parcours concret pour comprendre les fondamentaux et construire vos premiers projets." }
                div.hero-actions {
                    a.button.primary href="/cours" { "Découvrir les cours" span { "→" } }
                    a.button.secondary href="/pratique" { "Essayer en pratique" }
                }
                div.hero-proof {
                    div { strong { "3" } span { "espaces pour progresser" } }
                    div { strong { "100%" } span { "orienté pratique" } }
                }
            }
            div.code-window {
                div.window-top { span.dot.red {} span.dot.yellow {} span.dot.green {} span.window-label { "main.rs" } }
                pre { code {
                    span.code-muted { "// Votre prochain départ" } "\n"
                    span.code-purple { "fn" } " " span.code-blue { "main" } "() {\n"
                    "    " span.code-purple { "let" } " language = " span.code-orange { "\"Rust\"" } ";\n"
                    "    " span.code-green { "println!" } "(" span.code-orange { "\"Hello, {}!\"" } ", language);\n"
                    "}\n\n"
                    span.code-muted { "// rapide, sûr, concurrent." }
                } }
                div.code-status { span.status-dot {} " Compilation réussie " span.status-right { "✓" } }
            }
        }
        section.metrics.container {
            div.metric { strong { "01" } span { "Comprendre" } }
            div.metric { strong { "02" } span { "Pratiquer" } }
            div.metric { strong { "03" } span { "Construire" } }
        }
        section.section.container {
            div.section-heading {
                div.eyebrow { "VOTRE PARCOURS" }
                h2 { "Du premier code au " span.gradient-text { "premier projet." } }
                p { "Une progression guidée, sans brûler les étapes." }
            }
            div.feature-grid {
                article.feature-card { div.feature-icon { "⌘" } div.card-kicker { "01 / FONDATIONS" } h3 { "Les bases de Rust" } p { "Variables, types, fonctions, ownership et borrowing : maîtrisez les concepts essentiels." } a.text-link href="/cours" { "Explorer le cours →" } }
                article.feature-card.feature-highlight { div.feature-icon { "⚡" } div.card-kicker { "02 / ENTRAÎNEMENT" } h3 { "Apprendre en pratiquant" } p { "Des défis courts pour transformer la théorie en réflexes et comprendre les messages du compilateur." } a.text-link href="/pratique" { "Lancer les exercices →" } }
                article.feature-card { div.feature-icon { "◇" } div.card-kicker { "03 / AUTONOMIE" } h3 { "Construire ses projets" } p { "Structurez votre code, utilisez Cargo et avancez vers des applications robustes." } a.text-link href="/cours" { "Voir le parcours →" } }
            }
        }
        section.contact-section id="contact" {
            div.container.contact-layout {
                div.contact-copy {
                    div.eyebrow { "ON EN PARLE ?" }
                    h2 { "Un projet en tête ?" }
                    p { "Une question sur le parcours ou besoin d’un accompagnement ? Écrivez-nous, nous vous répondrons." }
                    a.contact-whatsapp href={(format!("https://wa.me/{}", state.whatsapp.trim_start_matches('+')))} target="_blank" rel="noreferrer" { "Discuter sur WhatsApp ↗" }
                }
                form.contact-form method="post" action="/contact" {
                    label for="name" { "Votre nom" }
                    input id="name" name="name" required placeholder="Jean Dupont";
                    label for="email" { "Votre e-mail" }
                    input id="email" name="email" type="email" required placeholder="jean@exemple.fr";
                    label for="message" { "Votre message" }
                    textarea id="message" name="message" rows="4" required placeholder="Bonjour, je souhaite en savoir plus…";
                    button.button.primary type="submit" { "Envoyer le message →" }
                    small { "Vos informations servent uniquement à répondre à votre demande." }
                }
            }
        }
    };
    Html(shell("Accueil", "home", body, &state.whatsapp).into_string())
}

async fn courses(State(state): State<Arc<AppState>>) -> Html<String> {
    let body = html! {
        section.page-hero.container {
            div.eyebrow { "LE PARCOURS" }
            h1 { "Les fondamentaux, " span.gradient-text { "sans raccourci." } }
            p { "Un chemin progressif pour comprendre pourquoi Rust fonctionne comme il fonctionne — et comment en tirer parti." }
        }
        section.container.lesson-list {
            article.lesson-row { div.lesson-number { "01" } div.lesson-content { div.card-kicker { "DÉMARRER" } h2 { "Découvrir Rust & Cargo" } p { "Installer l’outillage, créer un projet, compiler et exécuter votre premier programme." } span.lesson-tags { "Installation" "Cargo" "Hello, world!" } } span.lesson-time { "20 min" } }
            article.lesson-row { div.lesson-number { "02" } div.lesson-content { div.card-kicker { "LES BASES" } h2 { "Variables, types et fonctions" } p { "Mutabilité, types scalaires et composés, conditions, boucles et fonctions." } span.lesson-tags { "Variables" "Types" "Fonctions" } } span.lesson-time { "45 min" } }
            article.lesson-row { div.lesson-number { "03" } div.lesson-content { div.card-kicker { "LE CŒUR DE RUST" } h2 { "Ownership & borrowing" } p { "Comprendre la propriété, les références et les règles qui rendent la mémoire sûre." } span.lesson-tags { "Ownership" "References" "Slices" } } span.lesson-time { "60 min" } }
            article.lesson-row { div.lesson-number { "04" } div.lesson-content { div.card-kicker { "STRUCTURER" } h2 { "Structs, enums et gestion des erreurs" } p { "Modéliser vos données avec élégance et gérer les cas d’échec avec Result et Option." } span.lesson-tags { "Struct" "Enum" "Result" } } span.lesson-time { "50 min" } }
            article.lesson-row { div.lesson-number { "05" } div.lesson-content { div.card-kicker { "ALLER PLUS LOIN" } h2 { "Collections, traits et modules" } p { "Organiser un code réutilisable et découvrir les outils de l’écosystème Rust." } span.lesson-tags { "Vec" "Traits" "Modules" } } span.lesson-time { "55 min" } }
        }
        section.container bottom-cta { div { h2 { "Prêt à passer à la pratique ?" } p { "Les concepts prennent tout leur sens quand on écrit du code." } } a.button.primary href="/pratique" { "Voir les exercices →" } }
    };
    Html(shell("Les cours", "courses", body, &state.whatsapp).into_string())
}

async fn practice(State(state): State<Arc<AppState>>) -> Html<String> {
    let body = html! {
        section.page-hero.container {
            div.eyebrow { "LABORATOIRE" }
            h1 { "C’est en codant qu’on " span.gradient-text { "progresse." } }
            p { "Quelques défis pour vérifier vos acquis. Prenez le temps de réfléchir avant de regarder la solution." }
        }
        section.container.exercise-grid {
            article.exercise-card { div.exercise-top { span.level { "DÉBUTANT" } span.exercise-index { "EXERCICE 01" } } h2 { "Variables mutables" } p { "Déclarez une variable score initialisée à 10, puis ajoutez 5 à sa valeur." } pre { code { "let mut score = 10;\nscore += 5;" } } details { summary { "Voir l’explication" } p { "Le mot-clé mut rend la liaison modifiable. Sans mut, Rust interdit la réaffectation." } } }
            article.exercise-card { div.exercise-top { span.level.intermediate { "INTERMÉDIAIRE" } span.exercise-index { "EXERCICE 02" } } h2 { "Emprunter une valeur" } p { "Écrivez une fonction qui reçoit une référence à une String et renvoie sa longueur." } pre { code { "fn longueur(s: &String) -> usize {\n    s.len()\n}" } } details { summary { "Voir l’explication" } p { "La référence &String permet de lire la valeur sans en prendre la propriété. La fonction n’a donc pas besoin de rendre la String." } } }
            article.exercise-card { div.exercise-top { span.level.intermediate { "INTERMÉDIAIRE" } span.exercise-index { "EXERCICE 03" } } h2 { "Gérer l’absence" } p { "Utilisez Option pour retourner le premier élément d’un tableau, s’il existe." } pre { code { "fn premier(v: &[i32]) -> Option<&i32> {\n    v.first()\n}" } } details { summary { "Voir l’explication" } p { "first renvoie Some(&valeur) si la tranche contient un élément, ou None si elle est vide." } } }
        }
        section.container.practice-note { span.note-icon { "✦" } div { h3 { "Le compilateur est votre allié." } p { "Lisez les messages d’erreur : ils vous donnent souvent une piste précise pour corriger votre code." } } }
    };
    Html(shell("Pratique", "practice", body, &state.whatsapp).into_string())
}

async fn contact(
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

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let state = Arc::new(AppState {
        http: reqwest::Client::new(),
        resend_key: env::var("RESEND_API_KEY").unwrap_or_default(),
        to_email: env::var("CONTACT_TO_EMAIL").unwrap_or_else(|_| "hello@example.com".into()),
        from_email: env::var("CONTACT_FROM_EMAIL")
            .unwrap_or_else(|_| "onboarding@resend.dev".into()),
        whatsapp: env::var("WHATSAPP_NUMBER").unwrap_or_else(|_| "33600000000".into()),
    });
    let app = Router::new()
        .route("/", get(home))
        .route("/cours", get(courses))
        .route("/pratique", get(practice))
        .route("/contact", post(contact))
        .nest_service("/assets", ServeDir::new("public"))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let host = env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port: u16 = env::var("APP_PORT")
        .unwrap_or_else(|_| "3001".into())
        .parse()
        .expect("APP_PORT doit être un nombre");
    let addr: SocketAddr = format!("{host}:{port}")
        .parse()
        .expect("APP_HOST ou APP_PORT invalide");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Impossible d'ouvrir le port");
    println!("Rust Academy disponible sur http://{addr}");
    axum::serve(listener, app).await.expect("Erreur serveur");
}
