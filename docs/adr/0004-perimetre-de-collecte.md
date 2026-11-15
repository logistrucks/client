---
status: accepted
date: 2026-11-15
---

# Le plugin ne lit que le SDK et le journal du jeu

Décisions d'origine : D14 et D17, à amender avec D33.

## Contexte et problème

Certaines données manquent au SDK : profil actif, mods chargés. D'autres outils lisent la mémoire du jeu pour les obtenir. Le plugin doit rester digne de confiance, pour les joueurs comme pour TruckersMP, et ne rien faire qui ressemble à de la triche.

## Décision

Deux sources, et deux seulement :

- le **SDK de télémétrie** officiel ;
- le fichier **`game.log.txt`**, lu en lecture seule : mods chargés à chaque session (seule leur liste est envoyée) et, si le spike S1 le confirme, le profil actif.

Sont exclus : la lecture de la mémoire du jeu, l'injection de code, les périphériques d'entrée du SDK et tout fichier personnel. La machine est désignée par un identifiant aléatoire, jamais par son nom ni par celui de l'utilisateur.

## Conséquences

- Bon : un comportement simple à expliquer, et vérifiable dans ce dépôt public.
- Bon : aucune dépendance aux adresses mémoire, que chaque mise à jour du jeu déplace.
- Mauvais : certaines informations resteront hors de portée, ou approximatives.
- À venir : le régulateur (V2) écrira dans la sauvegarde, en solo et après une copie automatique. Une nouvelle ADR amendera alors celle-ci.
