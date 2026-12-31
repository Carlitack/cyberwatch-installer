<div align="center">

<img src="docs/images/logo.png" width="112" alt="Logo CYBER WATCH" />

# CYBER WATCH Installateur

**Installez vos apps (fichiers IPA) sur iPhone, iPad, iPod touch et Apple Watch depuis Windows, sans Mac ni Xcode.**

**Français** · [English](README.en.md)

[![Windows](https://github.com/Carlitack/cyberwatch-installer/actions/workflows/windows.yml/badge.svg)](https://github.com/Carlitack/cyberwatch-installer/actions/workflows/windows.yml)
[![Licence MIT](https://img.shields.io/badge/licence-MIT-orange.svg)](LICENSE)
![Windows 10 et 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4)

<img src="docs/images/ecran.png" width="820" alt="Fenêtre de CYBER WATCH Installateur" />

</div>

> [!IMPORTANT]
> Projet indépendant, basé sur [WatchBridge](https://github.com/AdminZachary/WatchBridge) et
> [iLoader](https://github.com/nab138/iloader). Ce n'est une version officielle ni d'Apple ni de ces projets.
> Signalez les problèmes [ici](https://github.com/Carlitack/cyberwatch-installer/issues), pas chez eux.

## Ce que fait le programme

- **Toutes les apps, tous les appareils** : iPhone, iPad, iPod touch, et la partie Apple Watch si l'app en a une.
- **Vérifie l'IPA avant de signer** : app encore protégée, iOS trop ancien, app réservée à l'iPad.
- **Compte Apple gratuit** : signe l'app avec votre propre compte.
- **Mode développeur de la montre** : fait apparaître le réglage. C'est toujours vous qui l'activez.
- **Connexion plus solide** : si un serveur de connexion est en panne, le suivant prend le relais.
  Un mot de passe refusé n'est jamais renvoyé.
- **Renouvellement en Wi-Fi** : peut signer à nouveau une app iPhone avant la fin des 7 jours.
- **Français et anglais complets.** Les autres langues viennent d'iLoader et sont partielles.

L'app CYBER WATCH n'est pas fournie : vous choisissez votre propre fichier IPA.

## Installation

### 1. Préparer le PC

1. Installez [Appareils Apple](https://apps.microsoft.com/detail/9np83lwlpz9k) (Microsoft Store) ou iTunes.
2. Téléchargez le ZIP depuis la [dernière version](https://github.com/Carlitack/cyberwatch-installer/releases/latest)
   et décompressez-le.
3. Fermez iLoader, Sidelight, WatchBridge et les outils semblables.

### 2. Installer l'app

1. Branchez l'appareil en USB, déverrouillez-le et touchez **Se fier** (ou **Faire confiance**).
2. Ouvrez `CYBER-WATCH-Installateur.exe`. Le programme n'est pas signé : si Windows affiche un écran bleu, cliquez sur
   **Informations complémentaires**, puis **Exécuter quand même**.
3. Choisissez l'appareil et connectez-vous à votre compte Apple.
4. Choisissez votre fichier IPA, puis **Signer et installer**.
5. Sur l'appareil, activez si besoin **Réglages → Confidentialité et sécurité → Mode développeur**, puis approuvez votre
   compte dans **Réglages → Général → VPN et gestion de l'appareil**.

### 3. Avec une Apple Watch

Avant l'installation, une seule fois par montre :

1. Gardez la montre déverrouillée, à côté de l'iPhone branché en USB.
2. Cliquez sur **Jumeler la montre** et acceptez sur la montre.
3. Cliquez sur **Afficher l'interrupteur du mode développeur**, activez-le sur la montre, puis redémarrez-la.
4. Cliquez sur **Vérifier à nouveau**, puis installez l'app.

## Vérifier le téléchargement

Comparez le résultat avec `SHA256SUMS.txt`, fourni dans le ZIP :

```powershell
Get-FileHash .\CYBER-WATCH-Installateur.exe -Algorithm SHA256
```

## Vos données

- Votre mot de passe sert à la connexion à Apple. Il n'est enregistré que si vous cochez **Enregistrer les identifiants**,
  dans le Gestionnaire d'identification de Windows.
- La connexion passe aussi par un serveur « anisette » public, tenu par un tiers (StikStore, iLoader, Jkcoxson ou SideStore).
  Il fournit les données d'identification d'appareil qu'Apple exige. Vous pouvez choisir le vôtre dans les réglages.
- Si iLoader ou WatchBridge a déjà créé une clé de signature pour ce compte sur ce PC, elle est réutilisée pour ne pas
  demander un certificat de plus. Leurs données ne sont pas modifiées.
- Relisez toujours les journaux avant de les partager.

Un compte Apple secondaire est conseillé pour ce genre d'outil.

## Limites

| Limite | Détail |
|---|---|
| **7 jours** | Avec un compte gratuit, l'app doit être signée à nouveau chaque semaine |
| **3 apps** | Apple limite un compte gratuit à 3 apps installées par appareil |
| **Version d'iOS** | Celle que demande l'app. Le programme n'en impose pas, mais seul iOS 27.0 a été essayé |
| **Apps protégées** | Un IPA encore protégé par l'App Store ne peut pas fonctionner |
| **Montre seule** | Un paquet sans app iPhone n'est pas pris en charge |
| **Une montre** | La préparation s'arrête si plusieurs montres sont jumelées, pour ne pas agir sur la mauvaise |
| **Windows seulement** | WatchBridge propose aussi des versions macOS et Linux |

### Ce qui a été testé

| Cas | État |
|---|---|
| iPhone 17 Pro Max (iOS 27.0) + Apple Watch, en USB | Installation réussie avec la version 1.0.1 |
| Version 1.2.0 | Tests automatiques et signature de 3 vraies apps vérifiée. **Pas encore essayée sur un vrai appareil** |
| iPad, iPod touch, iPhone sans montre, autres versions d'iOS | **Pas encore essayé sur un vrai appareil** |

Vos retours sont utiles : [ouvrez un ticket](https://github.com/Carlitack/cyberwatch-installer/issues).

## Problèmes fréquents

<details>
<summary><b>L'appareil n'apparaît pas</b></summary>

Déverrouillez-le, touchez « Se fier », essayez un autre câble (certains ne font que charger) et branchez-le directement au PC.
Ouvrez « Appareils Apple » et **laissez-la ouverte** : son service USB s'arrête avec elle. Cette commande doit répondre `True` :

```powershell
Test-NetConnection 127.0.0.1 -Port 27015 -InformationLevel Quiet
```
</details>

<details>
<summary><b>Apple refuse la connexion (-20970 ou -29004)</b></summary>

Le mot de passe n'est probablement pas en cause : Apple refuse la façon dont le programme se présente.
N'insistez pas, prenez la dernière version.
</details>

<details>
<summary><b>Apple ne répond pas (502, 503)</b></summary>

Coupez votre VPN, proxy ou bloqueur de publicités, même en arrière-plan, puis réessayez dans quelques minutes.
</details>

<details>
<summary><b>« Développeur non approuvé »</b></summary>

Réglages → Général → VPN et gestion de l'appareil → votre adresse → **Faire confiance**. L'appareil doit avoir Internet.
</details>

<details>
<summary><b>Le programme ne s'ouvre pas</b></summary>

Certains antivirus, comme AhnLab V3, isolent les programmes non signés. Vérifiez d'abord l'empreinte du fichier
(ci-dessus), puis la liste de quarantaine de votre antivirus.
</details>

<details>
<summary><b>Adresse ou mot de passe refusé (-20101 ou -22406)</b></summary>

Cochez « Afficher le mot de passe » et relisez-le. C'est celui du compte Apple, pas le code de l'iPhone.
N'enchaînez pas les essais : Apple peut bloquer le compte.
</details>

<details>
<summary><b>Nombre maximum de certificats atteint</b></summary>

Révoquer un certificat empêche les apps signées avec lui de fonctionner. N'en révoquez un que si vous ne vous en servez plus.
</details>

<details>
<summary><b>L'app ne s'ouvre plus</b></summary>

Les 7 jours sont sans doute passés. Réinstallez le même IPA avec le même compte, sans supprimer l'app, pour garder ses données.
</details>

## Défauts corrigés

La liste complète est dans le [CHANGELOG](CHANGELOG.md). Les principaux :

- Nouveau PC : l'autorisation « Faire confiance » est demandée au lieu d'échouer (« does not have pairing file »).
- iPad et iPhone sans montre : l'app s'installe, même si l'IPA contient une partie Apple Watch.
- Extensions récentes : elles sont maintenant signées.
- Grosses apps : elles ne sont plus chargées entièrement en mémoire.
- Pannes d'Apple et VPN : nouvel essai automatique, puis un message clair.
- Connexion Apple refusée depuis fin décembre 2026 (-20970).
- Un refus du programme n'est plus présenté comme un mot de passe faux.
- Les serveurs de connexion ne sont plus interrogés chaque minute une fois prêts.

## Compiler

Voir [docs/BUILDING.md](docs/BUILDING.md).

## Crédits

Ce programme existe grâce à leur travail. L'historique complet de WatchBridge et d'iLoader est conservé dans ce dépôt.

| Projet | Apport |
|---|---|
| [WatchBridge](https://github.com/AdminZachary/WatchBridge), AdminZachary | La base directe : préparation de la montre, écran, installation |
| [iLoader](https://github.com/nab138/iloader) et [isideload](https://github.com/nab138/isideload), nab138 | L'application d'origine, la connexion Apple et la signature |
| [Fork d'iLoader](https://github.com/AndreySemjonov/iloader), AndreySemjonov | Wi-Fi, RSD et renouvellement automatique |
| [iloader-watch-companion](https://github.com/Rzbck/iloader-watch-companion), Data_C0re_ (Rzbck) | Signature et installation des apps Apple Watch |
| [xtool](https://github.com/oacevedo/xtool/tree/feat/experimental-watchos), oacevedo et Kabir Oberai | La méthode du mode développeur de la montre |
| [idevice](https://github.com/jkcoxson/idevice), jkcoxson | La communication avec les appareils Apple |
| [apple-codesign-quick](https://crates.io/crates/apple-codesign-quick), Dadoum et nab138 | La signature du code |
| [pymobiledevice3](https://github.com/doronz88/pymobiledevice3), doronz88 | Référence technique, non incluse |

Adaptation : [Carlitack](https://github.com/Carlitack), avec l'aide de Claude (Anthropic) pour le code.

## Licence

Code sous [licence MIT](LICENSE). Le nom et les logos d'iLoader suivent [LICENSE-BRANDING](LICENSE-BRANDING).
Détails dans [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

> [!NOTE]
> La bibliothèque de signature `apple-codesign-quick` est sous licence MPL-2.0, utilisée sans modification.
> Voir [docs/LICENSE_REVIEW.md](docs/LICENSE_REVIEW.md).

Apple, iPhone, iPad et Apple Watch sont des marques d'Apple Inc. Ce programme ne contourne pas la signature d'Apple et ne
nécessite pas de jailbreak. N'installez que des apps que vous avez le droit d'utiliser. Fourni sans garantie.
