---
status: accepted
date: 2026-11-15
---

# Consigner les décisions d'architecture en ADR

## Contexte et problème

Trente-sept décisions ont été prises pendant la conception, dans un document de travail privé. Un contributeur qui arrive sur le dépôt doit pouvoir retrouver le pourquoi d'un choix sans ce document, et une décision doit pouvoir évoluer sans que son histoire se perde.

## Options envisagées

- Laisser les décisions dans le document de conception.
- Des fiches ADR au format MADR, versionnées avec le code.

## Décision

Des fiches ADR au format [MADR](https://adr.github.io/madr/), dans `docs/adr`, numérotées et indexées. Chaque fiche cite le numéro de la décision d'origine (D1 à D37) du document de conception.

Une fiche acceptée ne se réécrit pas : une nouvelle fiche la remplace et la déclare dépassée (`status: superseded by ADR-00XX`).

## Conséquences

- Bon : le pourquoi voyage avec le code, se relit en PR et se cite dans un commit.
- Bon : le format court rend l'écriture rapide ; elle fait partie de la définition de « fini ».
- Mauvais : deux sources coexistent jusqu'à ce que le document de conception ne serve plus que d'archive.
