# Feuille de route Confluence Desktop

## Phase 0 — Socle desktop (en cours)
- [x] Dépôt public et licence AGPL-3.0-or-later.
- [x] Choix d'une application desktop Rust sans WebView.
- [x] Prototype de fenêtre Slint.
- [ ] CI Linux et tests de compilation.
- [ ] Icônes, métadonnées et packaging Linux.

## Phase 1 — Moteur local
- [ ] Crate Rust `confluence-core` indépendant de l'interface.
- [ ] Modèle Source / Document / SearchResult.
- [ ] SQLite, migrations et FTS5.
- [ ] Ajout, pause, suppression et test d'une source.
- [ ] Recherche textuelle avec filtres source/langue/date.
- [ ] Déduplication et provenance.
- [ ] Tests unitaires et tests d'intégration.

## Phase 2 — Premier connecteur
- [ ] Connecteur RSS/Atom en Rust.
- [ ] Planification des mises à jour et backoff.
- [ ] Limites de taille, fréquence et durée.
- [ ] Respect des demandes de retrait et de suppression locale.
- [ ] Écran Sources et historique de collecte.

## Phase 3 — IA locale
- [ ] Adaptateur Ollama.
- [ ] Adaptateur llama.cpp server.
- [ ] Détection des modèles et test de connexion.
- [ ] Embeddings multilingues configurables.
- [ ] Recherche hybride FTS5 + vecteurs.
- [ ] Reranker facultatif.
- [ ] Aucun modèle obligatoire pour utiliser le logiciel.

## Phase 4 — Recherche Web et connecteurs
- [ ] Intégration SearXNG facultative.
- [ ] Récupération contrôlée de pages publiques.
- [ ] Discourse, Lemmy et Mastodon selon API et règles des instances.
- [ ] Reddit et YouTube selon accès et quotas.
- [ ] Connecteurs Meta, TikTok et X uniquement si les accès officiels permettent le cas d'usage.
- [ ] Registre des connecteurs, quotas, erreurs et état.

## Phase 5 — Exploration
- [ ] Recherche sémantique multilingue.
- [ ] Catégories thématiques appliquées aux publications, pas aux personnes.
- [ ] Pages de sources et communautés.
- [ ] Tendances agrégées avec seuils anti-réidentification.
- [ ] Carte uniquement lorsque la localisation est explicitement publique et pertinente.
- [ ] Export avec URL et provenance.

## Phase 6 — Qualité et publication
- [ ] Tests Linux, Windows et macOS.
- [ ] Audit sécurité, confidentialité et licences des modèles.
- [ ] Paquets natifs (AppImage / Flatpak / RPM / DEB selon plateforme).
- [ ] Documentation installation, sauvegarde et restauration.
- [ ] Tests de charge et profils matériel minimal/standard.
- [ ] Première version stable.

## Critères du MVP

L'utilisateur peut lancer Confluence sur son ordinateur, ajouter des flux RSS, collecter des publications, les indexer localement dans SQLite/FTS5 et effectuer une recherche textuelle avec provenance. Le tout fonctionne sans compte distant, sans modèle IA et sans service cloud.
