# Confluence

**Logiciel desktop libre de recherche et de découverte de contenus, de communautés et de personnes.**

Confluence est conçu comme une application de bureau multiplateforme développée en Rust. Le logiciel explore des sources publiques et autorisées (blogs, flux RSS, forums et plateformes disposant d'interfaces d'accès adaptées) pour permettre une recherche lexicale et sémantique multilingue. Il permet également de rechercher des personnes qui choisissent de rendre leur profil découvrable, afin de se rencontrer et d'échanger autour d'intérêts, de valeurs ou de projets communs.

## Principes

- Logiciel libre sous GNU AGPL-3.0-or-later.
- Application desktop multiplateforme, sans navigateur intégré ni WebView.
- Linux en première cible ; Windows et macOS dans les objectifs multiplateformes.
- Rust pour l'application, le moteur, les collecteurs et le stockage local.
- Fonctionnement local par défaut ; aucune API d'IA payante obligatoire.
- Modèles locaux interchangeables via Ollama ou llama.cpp.
- Respect des conditions d'utilisation, des limites d'accès et des droits des plateformes et auteurs.
- Pas de profilage politique individuel, de score de persuasion ou de collecte d'espaces privés.
- Minimisation des données, provenance et mécanismes de retrait.

## Démarrage (prototype)

Prérequis : Rust stable et Cargo.

```sh
cargo run
```

Pour compiler une version optimisée :

```sh
cargo build --release
```

Le binaire généré s'appelle `confluence`.

## Technologies

- **Rust** : application desktop et moteur Confluence.
- **Slint** : interface graphique desktop, sans WebView.
- **SQLite + FTS5** : stockage local et recherche textuelle pour le MVP.
- **Ollama / llama.cpp** : exécution facultative de modèles locaux.
- **SearXNG** : fournisseur facultatif de résultats Web ; Confluence conserve ses propres connecteurs.
- **reqwest / feed-rs** : réseau et lecture RSS/Atom.

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Feuille de route](docs/ROADMAP.md)
- [Principes de collecte responsable](docs/RESPONSIBLE-COLLECTION.md)

## Licence

GNU Affero General Public License v3.0 or later. Voir [LICENSE](LICENSE).
