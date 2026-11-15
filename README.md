# Logistrucks — client

Plugin de télémétrie et installeur de [Logistrucks](https://logistrucks.app), le carnet de bord analytique d'Euro Truck Simulator 2 : chaque mission, chaque amende, chaque kilomètre, transformés en statistiques et en cartes.

> **État : jalon 0, mise en route.** Le dépôt pose ses fondations (workspace, CI, protocole) ; rien n'est encore utilisable en jeu.

## Pourquoi ce dépôt est public

Le plugin s'exécute dans le processus du jeu, sur votre machine. Vous devez pouvoir vérifier ce qu'il fait : ce code est donc ouvert, compilé automatiquement depuis ce dépôt, et les binaires seront signés. La plateforme web, elle, vit dans un dépôt privé (voir [ADR 0006](docs/adr/0006-licence-et-depots.md)).

## Ce que le plugin collecte, et ce qu'il ne collecte pas

Le plugin ne lit que deux sources : le SDK de télémétrie officiel de SCS et le fichier `game.log.txt` du jeu ([ADR 0004](docs/adr/0004-perimetre-de-collecte.md)).

- **Collecté** : missions (marchandise, villes, entreprises, revenu), amendes, péages, ferries, trains, camion et remorques, tracé du trajet, liste des mods chargés.
- **Jamais collecté** : nom de la machine, nom d'utilisateur, chemins de fichiers, contenu de la mémoire du jeu, saisies clavier ou manette. La machine est désignée par un identifiant aléatoire.

Le format exact des données envoyées est public : c'est le [schéma JSON du protocole v1](crates/protocol/schema/v1/batch.schema.json).

## Organisation du code

| Crate | Rôle |
|---|---|
| [`protocol`](crates/protocol) | Types du protocole v1, schéma JSON et fixtures partagées avec la plateforme |
| [`plugin`](crates/plugin) | Bibliothèque chargée par le jeu : `logistrucks.dll`, `liblogistrucks.so`, `liblogistrucks.dylib` |
| [`installer`](crates/installer) | Installeur graphique (egui), un seul exécutable par système |
| [`sdk-sys`](crates/sdk-sys) | Types et constantes de l'ABI C du SDK SCS |

Plateformes visées ([ADR 0001](docs/adr/0001-plugin-et-installeur-en-rust.md)) : Windows, Linux (natif et Steam Deck sous Proton) et macOS (le jeu tourne sous Rosetta 2, le plugin est livré en binaire universel).

## Développer

Prérequis : [rustup](https://rustup.rs). La version de Rust est figée dans `rust-toolchain.toml` et s'installe d'elle-même.

```sh
scripts/check.sh                                # tout ce que vérifie la CI
scripts/ci/build.sh x86_64-unknown-linux-gnu    # plugin et installeur en release, dans dist/
```

Depuis Linux, la DLL Windows se compile avec [cargo-xwin](https://github.com/rust-cross/cargo-xwin) :

```sh
cargo xwin build --release --target x86_64-pc-windows-msvc -p logistrucks-plugin
```

### Essayer le plugin dans le jeu

1. Copiez la bibliothèque dans le dossier `plugins` du jeu (créez-le s'il n'existe pas) :
   - Windows et Proton : `bin/win_x64/plugins/logistrucks.dll`
   - Linux natif : `bin/linux_x64/plugins/liblogistrucks.so`
   - macOS : `Euro Truck Simulator 2.app/Contents/MacOS/plugins/liblogistrucks.dylib`
2. Lancez le jeu et acceptez l'avertissement sur les fonctionnalités avancées du SDK.
3. Après une recompilation, la commande console `sdk reload` recharge les plugins sans relancer le jeu.

### Le SDK de SCS

Le SDK n'est pas inclus dans ce dépôt : nous vérifions d'abord que sa licence en permet la redistribution (spike S3). Téléchargez-le depuis le site de SCS Software et placez-le dans `sdk/`, ignoré par Git.

## Contribuer

Lisez [CONTRIBUTING.md](CONTRIBUTING.md). Les décisions d'architecture sont consignées dans [docs/adr](docs/adr). Pour signaler une faille, suivez [SECURITY.md](SECURITY.md), surtout pas une issue publique.

## Licence

Au choix, sous licence [MIT](LICENSE-MIT) ou [Apache 2.0](LICENSE-APACHE).

Sauf mention contraire explicite, toute contribution soumise pour inclusion dans ce dépôt est placée sous cette même double licence, sans condition supplémentaire.

Logistrucks est un projet indépendant, sans lien avec SCS Software. Euro Truck Simulator 2 et American Truck Simulator sont des marques de SCS Software.
