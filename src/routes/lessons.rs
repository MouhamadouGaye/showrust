use axum::{extract::State, response::Html};
use maud::{html, Markup};
use std::sync::Arc;

use crate::{components::layout::shell, config::settings::AppState};

pub(crate) async fn courses(State(state): State<Arc<AppState>>) -> Html<String> {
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
