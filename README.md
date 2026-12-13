# Confluence

**Logiciel desktop libre pour découvrir des personnes et entrer en contact autour d'intérêts, de convictions et de projets communs.**

Confluence est une application de bureau multiplateforme développée en Rust. Son objectif principal est de permettre à chacun de rechercher des profils de personnes qui ont volontairement choisi de rendre leurs informations découvrables, de consulter leurs présentations et de leur proposer une prise de contact.

La recherche s'appuie sur les informations déclarées par les personnes elles-mêmes : centres d'intérêt, convictions, engagements, activités, compétences, langues, projets et localisation facultative. Une personne peut ainsi trouver d'autres personnes avec lesquelles discuter, partager des expériences ou envisager une initiative commune.

Les contenus publics et les communautés constituent des pistes complémentaires pour découvrir des sujets, des collectifs et des projets. Ils ne remplacent pas la mise en relation entre personnes, qui est le cœur du logiciel.

## Ce que Confluence doit permettre

- **Créer un profil volontaire** : présentation, centres d'intérêt, convictions et engagements déclarés, compétences, langues, projets et moyens de contact choisis.
- **Rechercher des personnes** : recherche textuelle et, à terme, sémantique sur les informations que les personnes ont explicitement renseignées et rendues visibles.
- **Découvrir des profils** : filtres par intérêts, sujets, activités, langues et zone géographique facultative.
- **Consulter une fiche** : voir les informations publiques choisies par la personne, sans données cachées ni déductions automatiques.
- **Proposer un échange** : envoyer une demande de contact que le destinataire peut accepter ou refuser.
- **Explorer des communautés et des projets** : découvrir les collectifs, initiatives et ressources associés aux intérêts recherchés.

## Principes de confidentialité et de fonctionnement

- Logiciel libre sous GNU AGPL-3.0-or-later.
- Application desktop multiplateforme, sans navigateur intégré ni WebView.
- Linux en première cible ; Windows et macOS dans les objectifs multiplateformes.
- Rust pour l'application, le moteur et le stockage local.
- Fonctionnement local par défaut ; aucune API d'IA payante obligatoire.
- Les profils sont créés et renseignés volontairement par leurs titulaires.
- La visibilité de chaque information de profil est contrôlée par son titulaire.
- Aucune collecte de profils personnels à partir de publications ou de plateformes tierces sans autorisation explicite.
- Aucune déduction automatique de convictions politiques, religieuses ou autres données sensibles.
- Aucune notation de personnes, de compatibilité politique, de persuasion ou de « convertibilité ».
- Contrôle du profil, désactivation, suppression et retrait des données.
- Les demandes de contact ne révèlent pas les coordonnées privées et nécessitent l'accord du destinataire.

Les convictions politiques ou religieuses peuvent constituer des données sensibles. Elles ne doivent être affichées ou utilisées dans la recherche que si la personne les a explicitement renseignées et a choisi de les rendre visibles, avec un consentement adapté et révocable.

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
- **SQLite + FTS5** : stockage local des profils, des préférences et de la recherche textuelle pour le MVP.
- **Ollama / llama.cpp** : exécution facultative de modèles locaux pour améliorer la recherche, sans inférer de données sensibles.
- **Connecteurs futurs** : découverte de communautés et projets via des interfaces publiques et autorisées.

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Feuille de route](docs/ROADMAP.md)
- [Principes de confidentialité et de découverte](docs/RESPONSIBLE-COLLECTION.md)

## Licence

GNU Affero General Public License v3.0 or later. Voir [LICENSE](LICENSE).
