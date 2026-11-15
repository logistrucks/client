---
status: accepted
date: 2026-11-15
---

# Protocole v1 : le plugin envoie des faits bruts, le serveur interprète

Décisions d'origine : D6, D11 et D23.

## Contexte et problème

Le plugin évolue lentement : une nouvelle version exige que chacun réinstalle. Le serveur, lui, se déploie en continu. Les statistiques vont s'enrichir pendant des années, et une même mission peut commencer sur une machine et s'achever sur une autre.

## Options envisagées

- Le plugin calcule les statistiques et envoie des résumés.
- Le plugin envoie des faits bruts, versionnés comme une API publique.

## Décision

Le plugin envoie des **faits bruts** ; le serveur les stocke tels quels et en dérive tout, y compris l'empreinte qui reconnaît une mission d'une machine à l'autre.

- **Lot** : version du protocole (entier), du plugin, du jeu et du SDK, heure d'envoi, puis les événements.
- **Événement** : `id` (UUIDv7, rend l'envoi idempotent), `seq` (compteur par machine, révèle les trous), `session_id`, `occurred_at`, `game_time` (ordonne les événements d'un profil, jamais l'heure de réception), `profile`, `type` et `payload`.
- **Unités** : mètres du monde du jeu pour les positions, km, kg, entiers dans la monnaie du jeu, minutes de jeu, millisecondes Unix pour l'heure de la machine.
- **Types inconnus** : le serveur les accepte et les stocke bruts, puis les traite le jour où il sait les lire.
- **Référence commune** : le schéma JSON `crates/protocol/schema/v1/batch.schema.json` fait foi ; les fixtures de `crates/protocol/fixtures/v1` sont validées par les tests Rust *et* PHP.
- **Compatibilité** : ajouter un type ne change pas de version ; un changement incompatible crée la version 2, et le serveur continue d'accepter la 1.

## Conséquences

- Bon : une nouvelle statistique ne demande qu'un déploiement du serveur, et s'applique à tout l'historique.
- Bon : renvois et doublons sont sans effet, grâce aux identifiants.
- Mauvais : plus de volume qu'avec des résumés (de l'ordre du gigaoctet par mois pour cent joueurs assidus), absorbé par la compression et le format en colonnes du tracé.
- Mauvais : schéma, types Rust et fixtures doivent évoluer ensemble ; la CI y veille.
