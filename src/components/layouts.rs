use maud::{html, Markup, DOCTYPE};

pub(crate) fn shell(title: &str, active: &str, body: Markup, whatsapp: &str) -> Markup {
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
