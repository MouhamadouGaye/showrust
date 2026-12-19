use axum::{extract::State, response::Html};
use maud::{html, Markup};
use std::sync::Arc;

use crate::{components::layout::shell, config::settings::AppState};

pub(crate) async fn practice(State(state): State<Arc<AppState>>) -> Html<String> {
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
