# Journal des modifications

Toutes les évolutions notables du plugin et de l'installeur sont consignées ici. Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et les versions respectent [SemVer](https://semver.org/lang/fr/).

## [Non publié]

### Ajouté

- Workspace Cargo : crates `protocol`, `plugin`, `installer` et `sdk-sys`.
- Protocole v1 : enveloppe des lots, champs communs, événements `session.started` et `session.ended`, schéma JSON et fixtures partagées.
- Plugin : points d'entrée du SDK, négociation de la version de l'API, aucune panique ne traverse la frontière FFI.
- Installeur : emplacements du plugin pour Windows, Linux (natif et Proton) et macOS.
- CI : lint, tests, audit des dépendances et compilations Windows, Linux et macOS (binaire universel).
- Premières ADR, licences, guide de contribution et politique de sécurité.
