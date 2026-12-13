# Feuille de route Confluence Desktop

## Phase 0 — Socle desktop
- [x] Dépôt public et licence AGPL-3.0-or-later.
- [x] Choix d'une application desktop Rust sans WebView.
- [x] Prototype de fenêtre Slint.
- [ ] CI Linux et tests de compilation.
- [ ] Icônes, métadonnées et packaging Linux.

## Phase 1 — Profils locaux (MVP prioritaire)
- [ ] Crate Rust `confluence-core` indépendant de l'interface.
- [ ] Modèle Profile, ProfileFieldVisibility et ContactRequest.
- [ ] Stockage SQLite et migrations.
- [ ] Création, modification, désactivation et suppression d'un profil.
- [ ] Choix de visibilité champ par champ.
- [ ] Recherche textuelle FTS5 sur les seuls champs explicitement découvrables.
- [ ] Filtres par intérêts, convictions déclarées et visibles, activités, compétences et langues.
- [ ] Fiches de profils avec présentation et informations choisies par leur titulaire.
- [ ] Demande de contact locale avec message facultatif et statuts accepter/refuser/annuler.
- [ ] Profils de démonstration clairement identifiés pour tester le parcours.
- [ ] Tests unitaires et tests d'intégration des permissions et de la visibilité.

## Phase 2 — Expérience de découverte
- [ ] Suggestions basées uniquement sur les critères explicitement choisis par l'utilisateur.
- [ ] Recherche multilingue et synonymes.
- [ ] Favoris et listes locales privées.
- [ ] Filtres de localisation approximative facultatifs.
- [ ] Blocage, signalement et protections anti-spam.
- [ ] Export et suppression complète des données de profil.

## Phase 3 — Annuaire et échanges entre utilisateurs
- [ ] Étude d'une architecture d'annuaire distant ou fédéré.
- [ ] Authentification et contrôle d'accès.
- [ ] Publication volontaire des profils, désactivée par défaut.
- [ ] Synchronisation et révocation du consentement.
- [ ] Demandes de contact sécurisées et notifications.
- [ ] Messagerie uniquement après conception du chiffrement, de la modération et de la récupération de compte.
- [ ] Audit sécurité et protection contre le scraping et l'énumération.

## Phase 4 — Recherche sémantique locale
- [ ] Adaptateur Ollama.
- [ ] Adaptateur llama.cpp server.
- [ ] Détection des modèles et test de connexion.
- [ ] Embeddings multilingues des seuls champs découvrables.
- [ ] Recherche hybride FTS5 + vecteurs.
- [ ] Explication des correspondances ; aucun score de compatibilité politique.
- [ ] Aucun modèle obligatoire pour utiliser le logiciel.

## Phase 5 — Communautés, projets et contenus complémentaires
- [ ] Découverte de communautés, collectifs et projets publics.
- [ ] Connecteurs Discourse, Lemmy et Mastodon selon API et règles des instances.
- [ ] Flux RSS/Atom pour les ressources et publications.
- [ ] Référencement de ressources et contenus avec provenance.
- [ ] Association de communautés et projets à un profil uniquement sur déclaration ou autorisation du titulaire.
- [ ] Respect des conditions d'utilisation, quotas et demandes de retrait.

## Phase 6 — Qualité et publication
- [ ] Tests Linux, Windows et macOS.
- [ ] Audit sécurité, confidentialité et licences des modèles.
- [ ] Paquets natifs (AppImage / Flatpak / RPM / DEB selon plateforme).
- [ ] Documentation installation, sauvegarde et restauration.
- [ ] Tests de charge et profils matériel minimal/standard.
- [ ] Première version stable.

## Critères du MVP

L'utilisateur peut lancer Confluence, créer ou modifier son profil local, choisir les informations qu'il rend découvrables, rechercher des profils de démonstration ou des profils ajoutés volontairement, consulter leurs fiches et envoyer une demande de contact locale. La recherche fonctionne sans compte distant, sans modèle IA et sans service cloud.

Le MVP ne doit pas aspirer des profils depuis des plateformes tierces et ne doit pas publier de profil sur Internet sans consentement explicite.
