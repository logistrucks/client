# logistrucks-protocol

Format des lots d'événements que le plugin envoie à la plateforme. Les règles sont posées par l'[ADR 0003](../../docs/adr/0003-protocole-v1-faits-bruts.md).

| Chemin | Contenu |
|---|---|
| `schema/v1/batch.schema.json` | Schéma JSON (draft 2020-12) d'un lot v1 : il fait foi |
| `fixtures/v1/valid/` | Lots que tout serveur v1 doit accepter |
| `fixtures/v1/invalid/` | Lots que tout serveur v1 doit refuser |
| `src/` | Types Rust utilisés par le plugin |

`tests/fixtures.rs` vérifie que le schéma accepte et refuse ce qu'il faut, que les types Rust relisent puis réécrivent les fixtures à l'identique, et que chaque type d'événement produit par Rust respecte le schéma.

La plateforme valide les mêmes fichiers avec sa propre suite de tests, en les récupérant depuis une version étiquetée de ce dépôt.
