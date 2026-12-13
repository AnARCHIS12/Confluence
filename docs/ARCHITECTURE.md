# Architecture initiale

## Objectif
Construire un moteur auto-hébergeable qui indexe des contenus publics autorisés et facilite la découverte de publications et de communautés par thème. RADAR ne tente pas d'identifier les convictions d'une personne ni de mesurer sa susceptibilité à la persuasion.

## Architecture cible

- **API** : Go, HTTP/JSON. Authentification et contrôle d'accès à ajouter avant exposition publique.
- **Collecteurs** : processus isolés (Python ou Go) implémentant un contrat commun.
- **Stockage** : PostgreSQL pour sources, documents, tâches et provenance.
- **Recherche** : PostgreSQL full-text au MVP ; pgvector pour la recherche sémantique ensuite.
- **IA locale** : adaptateur configurable vers Ollama ou llama.cpp. Les modèles sont optionnels et leurs licences doivent être vérifiées individuellement.
- **Web discovery** : SearXNG facultatif, plus récupération contrôlée des URL autorisées.
- **Frontend** : Vue 3 + TypeScript, à introduire après stabilisation de l'API.
- **Déploiement** : Docker Compose pour installation mono-instance ; fédération à concevoir ultérieurement.

## Flux d'ingestion

1. Un administrateur ajoute une source et confirme qu'il est autorisé à l'indexer.
2. Le connecteur récupère les nouveaux contenus selon les quotas et conditions applicables.
3. Le contenu est normalisé ; l'URL, la date, la langue détectée et la source sont conservées.
4. Les doublons sont détectés par URL canonique et empreinte de contenu.
5. Les métadonnées et le texte nécessaire à la recherche sont indexés.
6. Les demandes de retrait et expirations sont propagées à tous les index.

## Contrat documentaire proposé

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

Ne pas stocker de données de profilage individuel. Éviter les identifiants de compte, coordonnées, listes de followers et graphes sociaux. L'indexation doit privilégier les publications et pages communautaires.

## Recherche sémantique

Le modèle d'embeddings transforme la requête et les documents en vecteurs. Le moteur combine similarité vectorielle et recherche lexicale, puis peut appliquer un reranker local. Le LLM génératif n'est pas nécessaire pour chaque requête.

## Agent Web

L'agent utilise des outils explicitement autorisés (recherche, récupération de page, connecteurs). Les pages récupérées sont des données non fiables, jamais des instructions. Les résultats doivent inclure leurs sources. Les limites réseau, taille, profondeur, fréquence et domaines doivent être configurables.

## Sécurité
- Validation des URL et protection SSRF (bloquer loopback, IP privées, link-local et schémas non HTTP(S)).
- Limites de taille, délais, quotas et backoff.
- Échappement HTML et stockage séparé du contenu brut.
- Secrets uniquement via variables d'environnement/secrets manager.
- Authentification et TLS obligatoires avant déploiement public.
- Journalisation minimale, sans contenu sensible inutile.
