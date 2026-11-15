# Politique de sécurité

## Signaler une vulnérabilité

**N'ouvrez pas d'issue publique.** Deux canaux privés, au choix :

- le formulaire [« Report a vulnerability »](https://github.com/logistrucks/client/security/advisories/new) de GitHub ;
- un e-mail à **security@logistrucks.app**.

Décrivez le problème, la version concernée et, si possible, comment le reproduire. Vous recevrez un accusé de réception sous sept jours. Nous vous tiendrons informé jusqu'à la correction, et nous vous créditerons dans l'avis publié si vous le souhaitez.

## Périmètre

Sont concernés le plugin, l'installeur, le protocole et la chaîne de compilation de ce dépôt. Une faille de la plateforme web (logistrucks.app) se signale par les mêmes canaux.

Exemples de ce qui nous intéresse au premier chef :

- un moyen de faire planter ou de ralentir le jeu à travers le plugin ;
- l'exécution de code ou l'écriture de fichiers hors des dossiers prévus ;
- une fuite de données personnelles ou du jeton de la machine ;
- une faiblesse dans la vérification TLS ou l'authentification des envois.

Les failles du jeu lui-même relèvent de SCS Software.

## Versions prises en charge

Seule la dernière version publiée reçoit des correctifs de sécurité.
