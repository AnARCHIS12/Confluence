# Architecture Confluence — Desktop Rust

## Objectif

Construire une application de bureau multiplateforme, locale et auto-hébergeable, qui permet de rechercher des contenus publics et des communautés par thème. Confluence ne tente pas d'identifier les convictions d'une personne ni de mesurer sa susceptibilité à la persuasion.

## Décisions structurantes

- **Application** : Rust stable, une application desktop autonome.
- **Interface** : Slint, interface compilée et rendue par le moteur Slint, sans WebView.
- **Moteur** : bibliothèque Rust interne, indépendante de l'interface.
- **Stockage MVP** : SQLite avec FTS5 ; base locale dans le répertoire de données de l'utilisateur.
- **Collecteurs** : connecteurs Rust isolés derrière un contrat commun.
- **Réseau** : reqwest avec limites de temps, taille, domaines et débit.
- **Flux RSS/Atom** : feed-rs.
- **IA locale** : adaptateur HTTP configurable vers Ollama ou serveur llama.cpp ; aucun fournisseur distant obligatoire.
- **Recherche sémantique** : embeddings via endpoint local, stockage vectoriel local à choisir après benchmark ; FTS5 reste disponible sans IA.
- **Recherche Web** : SearXNG facultatif comme métamoteur, plus connecteurs directs autorisés.
- **Plateformes** : chaque connecteur est optionnel et indépendant ; les accès API et conditions de chaque service sont vérifiés avant implémentation.

## Architecture logique

1. **UI Slint** : écrans, navigation, filtres et état de présentation.
2. **Application** : orchestration des actions de l'utilisateur.
3. **Core Rust** : modèles de données, indexation, recherche, déduplication et planification.
4. **Connecteurs** : RSS/Atom en premier, puis forums et plateformes via API/flux autorisés.
5. **Persistance** : SQLite, migrations et FTS5.
6. **IA locale** : embeddings, reranking et synthèse facultative via adaptateurs.
7. **Web discovery** : recherche et récupération contrôlée de pages publiques.

L'interface ne doit pas contenir de logique métier ni accéder directement à la base. Le moteur doit pouvoir être testé sans lancer la fenêtre graphique.

## Modèle documentaire MVP

- id interne opaque
- source_id
- canonical_url
- title
- text
- language
- published_at
- fetched_at
- content_hash
- attribution / licence si disponible
- retrieval_status

Ne pas stocker de données de profilage individuel. Éviter les identifiants de compte, coordonnées, listes de followers et graphes sociaux. L'indexation privilégie les publications, pages et communautés.

## Pipeline d'ingestion

1. L'utilisateur ajoute une source et confirme qu'il est autorisé à l'indexer.
2. Le connecteur récupère les contenus selon les quotas et conditions applicables.
3. Le contenu est normalisé ; provenance, URL et dates sont conservées.
4. Les doublons sont détectés par URL canonique et empreinte de contenu.
5. Les documents sont enregistrés dans SQLite et indexés dans FTS5.
6. Les demandes de retrait et expirations sont propagées à tous les index dérivés.

## IA locale et recherche

La recherche lexicale fonctionne sans modèle. Pour la recherche sémantique, un modèle d'embeddings local transforme la requête et les documents en vecteurs. Le moteur combine les résultats lexicaux et vectoriels, puis peut appliquer un reranker local. Le LLM génératif n'est pas nécessaire pour chaque requête.

Le profil matériel minimal doit pouvoir désactiver l'IA et conserver la recherche lexicale. Les modèles sont téléchargés uniquement à la demande ; leur licence, taille et empreinte sont affichées.

## Agent Web

L'agent utilise des outils explicitement autorisés (recherche, récupération de page, connecteurs). Les pages récupérées sont des données non fiables, jamais des instructions. Les résultats doivent inclure leurs sources. Les limites réseau, taille, profondeur, fréquence et domaines doivent être configurables.

## Sécurité

- Validation des URL et protection SSRF (bloquer loopback, IP privées, link-local et schémas non HTTP(S) lorsque la récupération distante est déclenchée).
- Limites de taille, délais, quotas et backoff.
- Secrets conservés dans le trousseau du système ou dans un stockage local protégé, jamais dans le dépôt.
- Aucun serveur local exposé au réseau par défaut.
- Journalisation minimale, sans contenu sensible inutile.
- Mises à jour et signatures des paquets à prévoir avant diffusion publique.
