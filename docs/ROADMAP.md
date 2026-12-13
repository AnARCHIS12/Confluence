# Feuille de route RADAR

## Phase 0 — Fondations (en cours)
- [x] Créer le dépôt et choisir AGPL-3.0-or-later.
- [x] Définir les principes de collecte et de non-profilage individuel.
- [x] Ajouter une première API Go et un environnement Docker.
- [ ] CI, tests automatisés et formatage.
- [ ] Contrat commun pour les connecteurs.

## Phase 1 — MVP de recherche
- [ ] Collecteur RSS/Atom avec liste de sources explicitement configurées.
- [ ] Normalisation des documents, déduplication et provenance.
- [ ] PostgreSQL pour les métadonnées.
- [ ] Recherche lexicale et filtres par source, langue et date.
- [ ] Interface Vue.js minimale.
- [ ] Suppression/retrait et règles de conservation.

## Phase 2 — Recherche sémantique locale
- [ ] Adaptateur d'inférence compatible Ollama et llama.cpp.
- [ ] Embeddings multilingues configurables (modèle choisi par l'administrateur).
- [ ] Index vectoriel avec pgvector, optionnel.
- [ ] Recherche hybride lexicale + vectorielle.
- [ ] Reranking facultatif.
- [ ] Tests de qualité sur corpus multilingue documenté.

## Phase 3 — Connecteurs communautaires
- [ ] Discourse via API publique configurée.
- [ ] Lemmy et Mastodon via API/flux publics et selon les règles de chaque instance.
- [ ] Reddit et YouTube selon les accès et quotas applicables.
- [ ] Registre des connecteurs, état, quotas et erreurs.
- [ ] Aucun contournement de connexion, CAPTCHA, paywall ou contrôle d'accès.

## Phase 4 — Agent de recherche Web
- [ ] SearXNG configurable comme fournisseur de résultats.
- [ ] Récupération contrôlée des pages publiques autorisées.
- [ ] Citations et URL d'origine pour chaque affirmation.
- [ ] Limites de profondeur, durée, taille et nombre de requêtes.
- [ ] Protection contre les instructions malveillantes présentes dans les pages.
- [ ] L'agent propose des recherches et synthèses ; il ne collecte pas de données privées.

## Phase 5 — Interface et exploration
- [ ] Recherche avancée et filtres.
- [ ] Pages de sources et communautés.
- [ ] Tendances agrégées par thème, langue et période, avec seuils anti-réidentification.
- [ ] Carte uniquement lorsque la localisation est explicitement publique et pertinente.
- [ ] Export des résultats avec provenance.

## Phase 6 — Durcissement et publication
- [ ] Audit sécurité, confidentialité et licences des modèles.
- [ ] Documentation d'installation et sauvegarde/restauration.
- [ ] Tests de charge et profils matériel minimal/standard.
- [ ] Politique de retrait, journalisation minimale et politique de conservation.
- [ ] Première version stable.

## Critères du MVP
Un utilisateur doit pouvoir configurer des flux RSS, lancer une collecte, consulter des documents dédupliqués et rechercher par mots-clés. La recherche doit fonctionner sans aucun modèle d'IA ni compte auprès d'un fournisseur externe.
