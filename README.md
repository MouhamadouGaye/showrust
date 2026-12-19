# Rust Academy

Application web écrite en Rust avec Axum (serveur HTTP) et Maud (HTML généré côté serveur). Trois pages : accueil, cours et pratique. Le formulaire de contact utilise l'API Resend si `RESEND_API_KEY` est configurée. Le lien WhatsApp est configuré par `WHATSAPP_NUMBER`.

## Prérequis macOS

- macOS
- Xcode Command Line Tools
- Rust stable (installé automatiquement par `install.sh` si nécessaire)

## Installation et lancement

```bash
chmod +x install.sh deploy.sh
./install.sh
```

Complète ensuite `.env`, puis :

```bash
./deploy.sh
```

Ouvre http://127.0.0.1:3000.

## Configuration

Variables disponibles dans `.env` :

- `APP_HOST` : adresse d'écoute. `127.0.0.1` pour accès local uniquement ; `0.0.0.0` pour rendre le serveur accessible sur le réseau.
- `APP_PORT` : port HTTP.
- `CONTACT_TO_EMAIL` : adresse qui reçoit les messages.
- `CONTACT_FROM_EMAIL` : expéditeur validé chez Resend.
- `RESEND_API_KEY` : clé API Resend. Ne jamais la publier.
- `WHATSAPP_NUMBER` : numéro international sans `+`, espaces ni tirets.

Sans clé Resend, le formulaire accepte la demande mais l'écrit dans les logs du serveur au lieu d'envoyer un e-mail. Pour envoyer réellement des e-mails, configure Resend et un domaine/expéditeur vérifié.

## Déploiement sur un Mac

`./deploy.sh` compile puis démarre le serveur au premier plan. Pour un déploiement durable sur une machine macOS, il faudra ensuite créer un service `launchd` adapté au compte macOS, puis prévoir l'accès réseau (pare-feu, DNS et HTTPS via un reverse proxy ou tunnel). Ne pas exposer directement le port HTTP sur Internet sans HTTPS.

## Architecture

- `src/main.rs` : routes Axum, rendu HTML, envoi e-mail.
- `public/style.css` : design responsive.
- `.env` : configuration privée, exclue de Git.
- `install.sh` : vérifie les outils et compile.
- `deploy.sh` : charge `.env`, compile et lance l'application.

## Note de sécurité

Le projet est un premier socle fonctionnel. Avant une exposition publique, ajouter une protection anti-spam/rate limiting, validation renforcée du formulaire, politique de confidentialité et configuration HTTPS.
