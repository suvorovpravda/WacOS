# WacOS — traduction française

> **État courant / Status / Состояние · 1/01/2027.** [FR / EN / RU](STATUS.md) — LIMEN-01 : 15/15 exécutions, 11 tests distincts, Shell/Settings compilés ; personnalisation et voix en travaux séparés. Pas de qualification graphique ni PR amont.

[English, original amont](README.md) · Français · [Русский](README.ru.md)

<p align="center"><img src="docs/logo-256.png" alt="Logo WacOS" width="128" height="128"></p>

**macOS par-dessus Windows 11 : barre de menus, Dock, Finder, Spotlight, Centre de contrôle et Liquid Glass, en Rust natif.**

[Étoiles](https://github.com/renzyxreal/WacOS/stargazers) · [Téléchargements](https://github.com/renzyxreal/WacOS/releases) · [Forks](https://github.com/renzyxreal/WacOS/forks) · [Dernière build](https://github.com/renzyxreal/WacOS/releases/latest) · [GitLab officiel](https://gitlab.com/renzyx/WacOS) · [Discord WacOS](https://discord.gg/bDVydgSKPv) · [Soutenir renzyx](https://buymeacoffee.com/renzyx).

Cette traduction informative présente le projet de l'auteur ; les déclarations de l'amont ne sont pas toutes qualifiées par Ardoise. Ce fork personnel est dédié aux contributions VOX et LIMEN, non commerciales. Aucune redistribution.

![WacOS dans ses cinq thèmes](docs/screenshots/themes.png)

System 1, Leopard, Sequoia, Tahoe et Golden Gate : sélectionner dans Réglages système > Apparence > Thème.

## Présentation

WacOS remplace l'apparence du bureau Windows 11 par celle du Mac : barre de menus, Dock, Finder, Spotlight, Centre de contrôle, Liquid Glass et applications Mac. Il fonctionne au-dessus de Windows ; l'auteur indique que les applications, jeux et pilotes restent utilisables. [Vidéo de démonstration originale](https://github.com/user-attachments/assets/02e58b90-9ccb-4b63-852a-8c0ebd2c3375).

## Points forts annoncés par l'amont

- **Thèmes :** macOS 27 Golden Gate, macOS Tahoe, macOS Sequoia, Mac OS X Leopard et System 1 de 1984. Changer de thème ne modifie pas le fond d'écran.
- **Liquid Glass** avec réfraction en temps réel de l'arrière-plan.
- **Dock, Spotlight, Centre de contrôle**, Centre de notifications, Mission Control, Launchpad et îlot dynamique facultatif.
- Barres de titre Mac, alertes et panneaux Ouvrir/Enregistrer à la place des éléments Windows, y compris dans les autres applications.
- Applications intégrées : Finder, Réglages système, Notes, Calendrier, Musique, Photos, Aperçu, Terminal, Météo, Cartes et autres.
- **Siri avec IA** utilisant le fournisseur choisi et votre propre clé, ou un modèle exécuté sur le PC.
- Rust natif, sans Electron ni webview ; l'auteur annonce environ 1 % d'un cœur au repos.

**Nouveau dans build 72 (note historique amont) :** thème System 1, animations de ressort liquide, fonds dynamiques, Photo Booth, alertes style Mac et symboles SF. Safari annoncé pour une build ultérieure.

## Installation

1. Télécharger `WacOS-build-<N>.zip` dans les [versions officielles](https://github.com/renzyxreal/WacOS/releases/latest), puis extraire.
2. Ouvrir `WacOSSetup.exe` et choisir l'ensemble WacOS, les applications seules ou les barres de titre seules.
3. Choisir le thème dans Réglages système > Apparence > Thème.

Pour retrouver Windows, l'amont indique de désinstaller WacOS depuis Paramètres > Applications > Applications installées > WacOS ou de rouvrir l'installateur. Raccourcis documentés : `Ctrl+Alt+Shift+F12` pour quitter ; `Ctrl+Alt+Shift+F11` pour la sortie d'urgence rétablissant Explorer. Ces comportements dépendent de la version et doivent rester qualifiés.

## Sécurité

Selon l'auteur, code source intégral accessible, pas de télémétrie ni de compte, installation par utilisateur sans services, pilotes ou privilèges administrateur. Le code de barre de titre n'est pas chargé dans les jeux avec anti-triche. L'auteur classe les alertes antivirus liées au shell et aux crochets clavier comme heuristiques ; cela **n'est pas une preuve d'innocuité** ni une invitation à désactiver la protection. Les fichiers officiels et les réglages doivent être vérifiés.

## Contribuer et soutenir

Les PR sont les bienvenues ; lire [CONTRIBUTING.md](CONTRIBUTING.md#fr), y compris les conditions de compilation, et rejoindre le [Discord](https://discord.gg/bDVydgSKPv). [Historique des étoiles](https://www.star-history.com/?repos=renzyxreal%2FWacOS&type=date&legend=top-left).

WacOS est gratuit et développé par son auteur pendant son temps libre. Un [don à renzyx](https://buymeacoffee.com/renzyx), une étoile ou un partage du dépôt peuvent soutenir le projet.

## Licence

**WacOS est source-available, pas open source.** Copyright (c) 2026 renzyxx, tous droits réservés. Seul [LICENSE](LICENSE) fait foi.

- Autorisé : lire le code, compiler et utiliser WacOS sur vos ordinateurs à des fins personnelles et envoyer des PR.
- Sans autorisation écrite, interdit de copier le code ou ses parties vers un autre projet, redistribuer WacOS (miroirs, reconditionnements, builds modifiées) ou l'utiliser commercialement.
- Pour demander une réutilisation ou un portage, ouvrir une issue et obtenir l'accord avant de commencer.

Icônes, polices, sons, fonds Apple et packs tiers d'icônes et de curseurs inclus dans la distribution sont exclus de la licence WacOS ; ils appartiennent à leurs titulaires et sont destinés à l'usage personnel uniquement.

**Écran de verrouillage Mac expérimental (`tools\authux`) :** construit à partir d'[AuthUX](https://github.com/world-windows-federation/AuthUX) par la World Windows Federation et ses contributeurs (wiktorwiktor12, Amrsatrio, rounk-ctrl, AM_Erizur, aubymori, CatmanFan, LuisYeah1234-hub, Isabella Lulamoon, __haeppy), basé sur la décompilation [ConsoleLogon](https://github.com/world-windows-federation/ConsoleLogon). Il s'agit d'un programme distinct sous GPL-3.0, hors licence WacOS ; ses sources modifiées sont jointes aux versions qui l'incluent. Remerciements à tous les contributeurs.

Apple, macOS, Finder et noms/icônes associés appartiennent à Apple Inc. Projet personnel non commercial, sans affiliation à Apple ; ressources incluses à usage personnel uniquement.

Traduction de l'original anglais amont (blob `f696685f1f4e0f9972c07297359a585df6bc985f`). Le texte et la licence d'origine priment.
