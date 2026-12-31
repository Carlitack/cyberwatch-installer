# Journal des versions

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
