---
status: accepted
date: 2026-11-15
---

# Client public sous MIT OR Apache-2.0, plateforme privée

Décisions d'origine : D4, D15 et D26.

## Contexte et problème

Le plugin s'exécute chez les joueurs : il doit pouvoir être audité. La signature gratuite des binaires par la SignPath Foundation exige un dépôt public, une licence approuvée par l'OSI et une compilation automatisée. La plateforme, elle, porte l'essentiel de la valeur du produit et son modèle de financement n'est pas arrêté.

## Options envisagées

- Un seul dépôt, public ou privé.
- Deux dépôts : client public, plateforme privée.

## Décision

Deux dépôts :

- **client** (celui-ci), public : plugin, installeur et protocole, sous double licence **MIT OR Apache-2.0**, l'usage de l'écosystème Rust ;
- **platform**, privé : API, site et traitements. Son ouverture sera réévaluée avant le lancement public ; l'AGPL-3.0 est envisagée.

Le protocole vit ici, car il décrit précisément ce qui quitte la machine du joueur.

## Conséquences

- Bon : transparence là où elle compte, et signature SignPath possible.
- Bon : Apache-2.0 apporte une clause de brevets, MIT la simplicité ; chacun choisit.
- Mauvais : la plateforme récupère schéma et fixtures depuis ce dépôt, à une version donnée.
- Réserve : les en-têtes du SDK de SCS ne seront publiés, et les bindings générés, qu'une fois leur licence vérifiée (spike S3).
