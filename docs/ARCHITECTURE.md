# Architecture Confluence — Desktop Rust

## Objectif produit

Confluence est un logiciel de découverte et de mise en relation entre personnes. Son usage principal consiste à rechercher des profils dont les titulaires ont volontairement choisi de rendre certaines informations découvrables, à consulter ces profils et à proposer une prise de contact.

Les personnes décrivent elles-mêmes leurs centres d'intérêt, convictions, engagements, compétences, langues, activités et projets. Elles décident quelles informations sont visibles et peuvent modifier ou retirer leur profil. Confluence ne doit pas constituer une base de données aspirée à partir de personnes repérées sur Internet.

La découverte de communautés, collectifs, contenus et projets est complémentaire : elle aide à trouver des sujets et des initiatives, mais le profil volontaire et la prise de contact restent au centre du produit.

## Principes structurants

- **Application** : Rust stable, application desktop autonome.
- **Interface** : Slint, interface compilée et rendue nativement, sans WebView.
- **Moteur** : bibliothèque Rust indépendante de l'interface.
- **Stockage MVP** : SQLite avec FTS5, base locale dans le répertoire de données de l'utilisateur.
- **Profils** : données créées ou importées avec l'accord explicite de leur titulaire.
- **Recherche** : recherche textuelle en premier ; recherche sémantique facultative par la suite.
- **Contact** : demandes de contact avec acceptation ou refus par le destinataire.
- **IA locale** : adaptateur configurable vers Ollama ou serveur llama.cpp ; aucun fournisseur distant obligatoire.
- **Fédération / annuaire** : à étudier après le MVP, avec consentement, authentification, contrôle d'accès et mécanismes de suppression.
- **Communautés et contenus** : connecteurs optionnels, séparés du moteur de profils.

## Architecture logique

1. **UI Slint** : navigation, recherche de personnes, résultats, fiches de profil, création/édition de profil, demandes de contact et paramètres de visibilité.
2. **Application** : orchestration des actions et validation des règles d'accès.
3. **Core Rust** : modèles, recherche, validation, gestion des consentements et règles de visibilité.
4. **Persistance SQLite** : profils locaux, champs visibles, préférences, demandes de contact et index FTS5.
5. **Services de contact** : interface abstraite ; en MVP local, simulation ou carnet de demandes local. Toute messagerie distante nécessite une architecture authentifiée et sécurisée dédiée.
6. **IA locale facultative** : aide à la recherche dans les champs explicitement publiés ; aucune inférence de traits sensibles.
7. **Connecteurs complémentaires** : communautés, projets et ressources publiques via interfaces autorisées.

L'interface ne contient pas de logique métier ni d'accès SQL direct. Le moteur doit être testable sans lancer la fenêtre graphique.

## Modèle de données MVP

### Profile

- id interne opaque
- display_name ou pseudonyme
- presentation
- interests : liste de termes déclarés
- convictions : uniquement si explicitement renseignées et volontairement visibles
- activities / commitments
- skills
- languages
- projects
- location_label : facultatif et approximatif
- contact_preferences
- visibility_status : privé, découvrable ou désactivé
- created_at / updated_at

### ProfileFieldVisibility

La visibilité est définie par champ ou catégorie. Un champ privé ne doit jamais apparaître dans les résultats, extraits, suggestions, exports ou index de recherche accessibles à d'autres utilisateurs.

### ContactRequest

- id interne opaque
- sender_profile_id
- recipient_profile_id
- message facultatif
- status : pending, accepted, declined, cancelled
- created_at / updated_at

Ne pas exposer les coordonnées privées. Une demande de contact n'est pas une acceptation automatique d'échange.

## Recherche

La recherche porte uniquement sur les champs que le titulaire a activement rendus découvrables. FTS5 assure la recherche textuelle initiale avec filtres par intérêts, activités, compétences, langues et localisation facultative.

Une recherche sémantique locale pourra être ajoutée ensuite. Elle doit interroger les mêmes champs autorisés que la recherche textuelle. Aucun modèle ne doit déduire une opinion politique, une religion, une origine, une santé ou un autre trait sensible à partir des textes, comportements ou relations d'une personne.

Les résultats ne doivent pas afficher de score de valeur humaine ou de compatibilité idéologique. L'ordre des résultats doit être explicable et contrôlable par l'utilisateur (pertinence textuelle, filtres explicites, récence si activée).

## Parcours de prise de contact

1. L'utilisateur ouvre un profil découvrable.
2. Il consulte uniquement les champs rendus publics.
3. Il peut envoyer une demande de contact avec un message facultatif.
4. Le destinataire accepte, refuse ou ignore la demande.
5. Les coordonnées ou moyens d'échange privés ne sont partagés qu'avec l'accord explicite de leur titulaire.

Prévoir blocage, signalement, limitation anti-spam et révocation du consentement.

## Fédération future

Le MVP est local et ne prétend pas fournir un annuaire mondial. Une future fédération devra définir l'identité, l'authentification, les signatures, la synchronisation, la révocation, la suppression propagée, la modération et les protections anti-harcèlement avant toute mise en réseau. Aucun profil ne doit être publié sur un serveur distant par défaut.

## Sécurité et confidentialité

- Consentement explicite et documenté pour rendre un profil découvrable.
- Visibilité configurable champ par champ.
- Désactivation et suppression accessibles depuis le profil.
- Pas de collecte de profils depuis les réseaux sociaux, forums ou sites tiers sans action et autorisation explicites de la personne concernée.
- Pas de messages privés, de groupes fermés ou de données obtenues par fuite.
- Pas d'inférence, de classification ou de scoring de convictions ou autres traits sensibles.
- Minimisation des données et durée de conservation définie.
- Secrets conservés dans le trousseau du système ou stockage local protégé, jamais dans le dépôt.
- Aucun serveur local exposé au réseau par défaut.
- Journalisation minimale, sans contenu sensible inutile.
- Protection contre les demandes automatisées, le scraping de profils et l'énumération de l'annuaire dans toute version réseau.
