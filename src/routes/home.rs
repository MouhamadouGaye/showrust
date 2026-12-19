use axum::{extract::State, response::Html};
use maud::{html, Markup};
use std::sync::Arc;

use crate::{components::layout::shell, config::settings::AppState};

pub(crate) async fn home(State(state): State<Arc<AppState>>) -> Html<String> {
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
