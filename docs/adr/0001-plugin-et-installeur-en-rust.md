---
status: accepted
date: 2026-11-15
---

# Plugin et installeur en Rust, pour Windows, Linux et macOS

Décisions d'origine : D3, D5, D25 et D36.

## Contexte et problème

Le SDK de télémétrie de SCS est une API C : le jeu charge une bibliothèque dynamique et l'appelle à chaque image. Le plugin doit tourner sur Windows, sur Linux (version native et version Windows sous Proton, Steam Deck compris) et sur macOS, sans jamais déstabiliser le jeu. L'installeur doit être simple à distribuer à des amis peu techniciens.

## Options envisagées

- C ou C++, la voie des exemples du SDK.
- C# avec exportation native.
- Rust.

## Décision

Rust pour le plugin comme pour l'installeur, dans un même workspace Cargo.

- **Windows et Proton** : une seule DLL x86_64, CRT liée statiquement. Sous Proton, le jeu Windows la charge comme sur un PC.
- **Linux natif** : un `.so` x86_64. L'installeur Linux dépose la DLL *et* le `.so`, car Steam peut lancer l'une ou l'autre version du jeu ; chacune ne charge que la bibliothèque qui la concerne.
- **macOS** : le jeu tourne sous Rosetta 2, il lui faut donc un plugin x86_64. Nous livrons un binaire universel (x86_64 et arm64) pour être prêts le jour d'une version native.
- **Installeur** : une fenêtre egui, un seul exécutable par système, sans environnement d'exécution à installer.
- **Jeux** : ETS2 d'abord ; le code reste prêt pour ATS (identifiant de jeu dans le protocole, chemins paramétrés).

## Conséquences

- Bon : sûreté mémoire et absence de ramasse-miettes dans le processus du jeu ; FFI C directe ; compilation croisée vers les trois systèmes.
- Bon : un même code pour l'installeur sur PC, Deck et Mac.
- Mauvais : la frontière FFI reste `unsafe` ; elle est réduite au minimum, documentée bloc par bloc et protégée par `catch_unwind`.
- Mauvais : macOS impose une notarisation Apple payante avant toute diffusion large (spike S10).

## Pour aller plus loin

Spikes associés : S5 (Proton), S10 (macOS et Gatekeeper).
