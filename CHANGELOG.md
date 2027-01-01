# Journal des versions

## 1.2.1

- Connexion Apple à nouveau refusée depuis le 1er janvier 2027 (-20970) : reprise du correctif d'isideload 1.0.4.

## 1.2.0

Un installateur pour tous les appareils, et les pannes les plus signalées par la communauté d'iLoader et de WatchBridge.

### Nouveau
- **L'installation d'une app est au centre de l'écran.** La préparation de la montre est une section facultative, masquée
  pour un iPad et ouverte seulement si l'app contient une partie Apple Watch.
- **L'IPA est vérifié avant de signer** : nom, version, iOS minimum. Le programme prévient tout de suite si l'app est encore
  protégée par l'App Store, demande un iOS plus récent ou n'est faite que pour l'iPad.
- **Bouton « Ouvrir Appareils Apple »** quand aucun appareil n'apparaît.
- Le modèle et la version d'iOS sont affichés à côté de chaque appareil.

### Corrigé
- **« device does not have pairing file »** : sur un nouveau PC, ou après une remise à zéro, le programme fait apparaître
  « Faire confiance à cet ordinateur ? » au lieu d'échouer.
- **App avec partie Apple Watch sur un iPad ou un iPhone sans montre** : le reste de l'app est installé.
- **Extensions récentes (ExtensionKit) et contenus imbriqués** : ils sont maintenant signés (0xe8008014).
- **IPA modifiés** dont la partie Watch gardait l'ancien identifiant : corrigé au lieu d'être refusé.
- **Grosses apps** : les fichiers sont envoyés au fur et à mesure au lieu d'être chargés entièrement en mémoire.
- **Service Apple en panne ou VPN (502, 503)** : trois essais, puis un message clair au lieu d'une erreur technique.
- **Code à 6 chiffres faux** : message clair, aussi par SMS.
- **Certificats** : ceux qui ne sont pas des certificats iOS ne sont plus proposés à la révocation.

### Changé
- Bibliothèque de signature : version publiée d'`apple-codesign-quick` (0.2.1, licence MPL-2.0), à la place d'une copie sans
  licence déclarée.

## 1.1.0

Première version publique.

### Corrigé
- **iPad et iPhone sans montre** : l'installation USB exigeait le service Apple Watch et échouait sans lui. Il n'est
  demandé que si l'app contient une partie Apple Watch.
- **Apps sans partie Apple Watch** : elles étaient refusées avant la signature.
- **Serveurs de connexion** : ils étaient interrogés chaque minute. Ils ne le sont plus une fois la connexion prête.
- **Aide en cas d'erreur** : le lien mène aux tickets de ce dépôt.

### Changé
- L'app CYBER WATCH n'est plus incluse : chacun choisit son fichier IPA.
- Textes adaptés à l'iPhone, à l'iPad et à l'Apple Watch ; préparation de la montre indiquée comme facultative.

### Repris de WatchBridge 0.1.10
- Les réponses brutes d'Apple et des serveurs ne sont plus affichées ni détaillées dans les journaux.
- Resynchronisation de l'identité de connexion (code 434).

## 1.0.1

- Connexion Apple à nouveau acceptée (-20970) : reprise des correctifs d'isideload.
- « Afficher le mot de passe », nettoyage de l'adresse, messages distincts pour un mot de passe faux et un programme refusé.

## 1.0.0

- Première version, basée sur WatchBridge : choix automatique du serveur de connexion, clé de signature d'iLoader ou
  WatchBridge réutilisée, écran en français.
