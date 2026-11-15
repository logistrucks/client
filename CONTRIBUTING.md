# Contribuer à Logistrucks

Merci de votre intérêt. Le projet est jeune et avance en petits incréments : avant un changement important, ouvrez une issue pour en discuter, cela évite du travail perdu.

## Langues

- Code, identifiants, commentaires et messages de commit : en anglais, comme le SDK et l'écosystème Rust.
- Documentation (README, ADR, CHANGELOG) : en français pour l'instant ; une version anglaise suivra au plus tard en V1.

## Déroulé d'une contribution

1. Partez de `main` à jour et créez une branche courte : `feat/journal-local`, `fix/proton-https`, `docs/adr-0007`.
2. Committez au format [Conventional Commits](https://www.conventionalcommits.org/fr/) (voir plus bas).
3. Lancez `scripts/check.sh` : il rejoue exactement ce que vérifie la CI.
4. Ouvrez une pull request vers `main` et remplissez le modèle. La branche `main` est protégée : tout passe par une PR, y compris pour les mainteneurs.
5. La PR est fusionnée une fois la CI verte et la relecture faite.

## Messages de commit

```
<type>(<portée>): <description à l'impératif, en minuscules>
```

- Types : `feat`, `fix`, `perf`, `refactor`, `test`, `docs`, `build`, `ci`, `chore`.
- Portées : `plugin`, `installer`, `protocol`, `sdk-sys`, `ci`, `deps`, `toolchain`.
- Un changement incompatible porte un `!` (`feat(protocol)!: …`) et un pied `BREAKING CHANGE:` qui l'explique.

Exemple : `feat(plugin): record fines with their last known position`.

Le CHANGELOG et les numéros de version découlent de cet historique : le plugin et l'installeur suivent [SemVer](https://semver.org/lang/fr/), le protocole porte un numéro entier.

## Une tâche est finie quand…

- elle est couverte par des tests ;
- la CI est verte ;
- la documentation est à jour ;
- une ADR consigne la décision, si elle en tranche une ;
- le CHANGELOG a son entrée.

## Faire évoluer le protocole

Le protocole est un contrat entre ce dépôt et la plateforme ([ADR 0003](docs/adr/0003-protocole-v1-faits-bruts.md)). Toute évolution modifie dans la même PR :

1. les types Rust de `crates/protocol` ;
2. le schéma `crates/protocol/schema/v1/batch.schema.json` ;
3. au moins une fixture valide et une invalide dans `crates/protocol/fixtures/v1`.

Les tests de la plateforme valident les mêmes fixtures. Un changement incompatible impose un nouveau numéro de protocole : la plateforme continue alors d'accepter l'ancien.

## Consigner une décision

Une décision d'architecture s'écrit sous forme d'ADR au format [MADR](https://adr.github.io/madr/) : copiez `docs/adr/template.md`, prenez le numéro suivant et ajoutez la fiche à l'index de `docs/adr/README.md`. Une ADR acceptée ne se réécrit pas : on la remplace par une nouvelle, qui la déclare dépassée.

## Règles propres au plugin

Le plugin vit dans le processus du jeu. Trois règles ne se discutent pas :

- **ne jamais faire planter le jeu** : aucune panique ne traverse la frontière FFI, la mémoire et le journal local sont plafonnés ;
- **ne jamais bloquer le fil du jeu** : ni réseau, ni disque, ni verrou disputé dans les rappels du SDK ;
- **rien qui ressemble à de la triche** : ni lecture de la mémoire du jeu, ni injection, ni pilotage des entrées.

## Licence des contributions

Sauf mention contraire explicite, toute contribution soumise pour inclusion est placée sous la double licence MIT OR Apache-2.0 du projet, sans condition supplémentaire.
