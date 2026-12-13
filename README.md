# RADAR

**Moteur libre de recherche et de découverte de contenus et de communautés publiques.**

RADAR explore des sources ouvertes et autorisées (blogs, flux RSS, forums et plateformes disposant d'interfaces d'accès adaptées) pour permettre une recherche lexicale et sémantique multilingue. Il indexe des **contenus et des communautés**, pas des profils politiques individuels.

> Statut : prototype en construction. Les fonctionnalités décrites dans la feuille de route ne sont pas toutes implémentées.

## Principes

- Logiciel libre sous GNU AGPL-3.0-or-later.
- Auto-hébergement, transparence des sources et portabilité.
- Modèles d'IA locaux et interchangeables ; aucune API d'IA payante obligatoire.
- Respect des conditions d'utilisation, des limites d'accès et des droits des plateformes et auteurs.
- Pas de profilage politique individuel, de score de persuasion ou de collecte d'espaces privés.
- Minimisation des données, provenance et mécanismes de retrait.

## Démarrage

Le prototype initial expose une API Go avec un endpoint de santé.

```sh
docker compose up --build
curl http://localhost:8080/healthz
```

Réponse attendue :

```json
{"status":"ok","service":"radar-api"}
```

## Structure

- `backend/api` : API HTTP Go.
- `collectors` : futurs connecteurs de sources publiques autorisées.
- `ai` : contrats et configuration des modèles locaux.
- `docs` : architecture, feuille de route et décisions.

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Feuille de route](docs/ROADMAP.md)
- [Principes de collecte responsable](docs/RESPONSIBLE-COLLECTION.md)

## Licence

GNU Affero General Public License v3.0 or later. Voir [LICENSE](LICENSE).
