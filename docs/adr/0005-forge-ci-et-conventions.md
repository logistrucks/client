---
status: accepted
date: 2026-11-15
---

# GitHub, CI portée par des scripts, et conventions de travail

Décisions d'origine : D29 et D37.

## Contexte et problème

GitLab était préféré pour son indépendance, mais GitHub offre des machines macOS gratuites aux dépôts publics et une communauté plus large. Le projet doit pouvoir changer de forge sans tout réécrire, et garder une discipline d'équipe même avec un seul mainteneur.

## Décision

- **Forge** : GitHub, pour ce dépôt comme pour la plateforme.
- **Portabilité** : la logique de build vit dans `scripts/ci/` ; les workflows ne font que les appeler. `scripts/check.sh` rejoue la CI en local.
- **Chaîne d'approvisionnement** : actions épinglées par empreinte de commit, jeton en lecture seule par défaut, outils téléchargés vérifiés par SHA-256, mises à jour Dependabot après sept jours de recul.
- **CI** : `cargo fmt`, `clippy` (lints pédants, avertissements bloquants), tests, `cargo-deny`, compilations Windows, Linux et macOS.
- **Git** : `main` protégée, branches courtes, pull request même en solo, [Conventional Commits](https://www.conventionalcommits.org/fr/).
- **Versions** : SemVer pour le plugin et l'installeur, entier pour le protocole.
- **Rust** : version figée dans `rust-toolchain.toml`, relevée par une PR dédiée.

## Conséquences

- Bon : passer à GitLab revient à réécrire quelques lignes de YAML.
- Bon : une CI verte en local l'est aussi sur la forge.
- Mauvais : une dépendance de plus envers un acteur dominant, assumée et réversible.
- Mauvais : l'épinglage par empreinte rend les workflows moins lisibles ; chaque empreinte porte la version en commentaire.
