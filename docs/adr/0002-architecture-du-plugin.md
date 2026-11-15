---
status: accepted
date: 2026-11-15
---

# Un plugin à trois fils d'exécution, adossé à un journal local

Décision d'origine : D20.

## Contexte et problème

Le SDK appelle le plugin depuis le fil principal du jeu, à chaque image. Le moindre blocage (disque, réseau, verrou) se voit à l'écran ; une panne réseau ne doit pourtant rien faire perdre, et le plugin ne doit jamais faire planter le jeu.

## Options envisagées

- Tout traiter dans les rappels du SDK.
- Un fil unique en arrière-plan, qui assemble et envoie.
- Trois fils spécialisés, reliés par des files bornées.

## Décision

Trois fils d'exécution :

1. **Jeu** : les rappels du SDK copient les valeurs utiles dans un tampon circulaire préalloué, sans allocation ni attente. Si le tampon est plein, l'échantillon le plus ancien est perdu, jamais le jeu ralenti.
2. **Assemblage** : transforme les échantillons en événements du protocole (missions, amendes, tracé du trajet), lit `game.log.txt` et écrit dans le journal local.
3. **Envoi** : lit le journal, envoie des lots compressés en gzip par HTTPS, et reprend là où il s'était arrêté, avec des délais croissants entre les tentatives.

Le journal local est un fichier NDJSON segmenté, plafonné en taille ; il découple entièrement le jeu du serveur.

## Conséquences

- Bon : le fil du jeu ne fait que copier de la mémoire ; son coût par image sera mesuré.
- Bon : panne de réseau ou de serveur, crash du jeu : le journal garde tout ce qui a été écrit.
- Bon : chaque fil se teste isolément.
- Mauvais : plus de pièces mobiles qu'un fil unique ; l'arrêt du plugin doit vider proprement les files.
- Mauvais : le plafond du journal implique, en cas de panne très longue, de perdre les données les plus anciennes ; ce choix est assumé.

## Pour aller plus loin

[ADR 0003](0003-protocole-v1-faits-bruts.md) pour le format des événements. Toute entrée du SDK passe par `catch_unwind` (voir `crates/plugin`).
