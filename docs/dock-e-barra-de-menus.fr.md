# Dock et barre de menus (Sequoia) — spécification

Français · [English](dock-e-barra-de-menus.en.md) · [Русский](dock-e-barra-de-menus.ru.md) · [Português — original](dock-e-barra-de-menus.md)

*Traduction documentaire de l'amont WacOS, blob Git d'origine `1e075051bcd8f74b79d97cb2a189f356f82cbd68`. Cette spécification décrit la phase historique C++ mentionnée dans le texte, et non une qualification du build actuel. Attribution et licence d'origine inchangées.*

Programme : `bin\Shell.exe` (`src\shell\`). À cette étape, il fonctionne par-dessus l'Explorateur : il masque la barre des tâches Windows pendant son fonctionnement et restaure le tout en se fermant (menu du logo → « Quitter le Shell »).

Mesures en points (pt = px à 100 %). Lorsqu'aucun chiffre officiel n'est disponible, la mesure constatée dans le système prévaut et reste configurable dans `%APPDATA%\Shell\ajustes.txt`.

## Barre de menus (en haut)

| | Sequoia | Ici |
|---|---|---|
| Hauteur | 24 pt (écrans sans encoche) | 24 pt |
| Fond | translucide, teinté par le fond d'écran | acrylique Windows, teinte claire/foncée selon le thème |
| Police | SF Pro 13 pt ; nom de l'application en gras | SF Pro Text (si installée) / Inter / Segoe UI, 13 pt |
| Élément ouvert mis en évidence | rectangle arrondi translucide | identique (rayon de 4 pt) |

De gauche à droite : **logo** (propre au projet, pas celui d'Apple) · **nom de l'application active** (gras) · **menus de l'application**.
De droite à gauche : **horloge** (« sam. 7 nov. 10:45 ») · **Centre de contrôle** · **Spotlight** · **icônes d'état** (zone de notification des applications, voir `estudo-bandeja.md`).

Menu du logo (équivalent du menu Apple) :

| Mac | Windows |
|---|---|
| À propos de ce Mac | À propos de cet ordinateur → `ms-settings:about` |
| Réglages Système… | `ms-settings:` |
| App Store… | Microsoft Store |
| Éléments récents ▸ | derniers éléments de `shell:Recent` |
| Forcer à quitter… | Gestionnaire des tâches |
| Suspendre / Redémarrer… / Éteindre… | suspendre / redémarrer / éteindre (avec confirmation) |
| Verrouiller l'écran | `LockWorkStation` |
| Fermer la session de l'*utilisateur*… | déconnexion (avec confirmation) |

Menus de l'application active : si la fenêtre possède un menu Win32 (`GetMenu`), les **menus réels** du programme apparaissent dans la barre, dans le style du projet, et l'élément choisi est transmis au programme (`WM_COMMAND`). Les programmes dépourvus de menu (la plupart des applications modernes) disposent du menu de l'application (À propos, Masquer, Masquer les autres, Tout afficher, Quitter) et du menu **Fenêtre** (Réduire, Zoom, Tout ramener au premier plan, liste des fenêtres), comme sur Mac.

## Dock

| | Sequoia | Ici |
|---|---|---|
| Taille d'icône | 48 pt (par défaut) | 48 pt |
| Agrandissement | désactivé par défaut ; jusqu'à 128 pt | identique (`ampliacao=1` active la fonction) |
| Fond | verre translucide arrondi, bordure fine claire | acrylique + bordure dessinée |
| Indicateur d'application ouverte | petit point sous l'icône | point de 4 pt |
| Nom | étiquette au-dessus de l'icône au survol | identique |
| Ouvrir une application | l'icône rebondit jusqu'à son ouverture | identique (s'arrête quand la fenêtre apparaît) |

Sections : **Fichiers** (le Finder, toujours en premier) · applications épinglées · (séparateur) · applications ouvertes non épinglées et récentes · (séparateur) · **Téléchargements** · dossiers de l'utilisateur · fenêtres réduites · **Corbeille**.

- Clic : ouvre l'application ; si elle est déjà ouverte, ramène toutes ses fenêtres au premier plan (restaure les fenêtres réduites).
- Clic droit (application ouverte) : liste des fenêtres · Options ▸ (Conserver dans le Dock, Ouvrir à l'ouverture de session, Afficher dans le Finder) · Afficher toutes les fenêtres · Masquer · Quitter. Application fermée : Options ▸ · Ouvrir.
- Glisser-déposer pour réorganiser ; faire glisser hors du Dock puis relâcher pour retirer.
- Téléchargements : un clic affiche les éléments les plus récents ; « Ouvrir dans le Finder ».
- Dossiers de l'utilisateur : un par ligne dans `%APPDATA%\Shell\dock-pastas.txt` (variables d'environnement acceptées ; `#` indique un commentaire). Ils se trouvent entre Téléchargements et les fenêtres réduites, comme sur Mac. Un clic ouvre le dossier dans le Finder ; clic droit → « Ouvrir dans le Finder » / « Retirer du Dock » ; glisser des fichiers sur l'icône les déplace dans le dossier (avec annulation). Les dossiers connus (Bureau, Documents, Téléchargements, Musique, Images et Vidéos) utilisent leur propre glyphe ; les autres utilisent le dossier bleu standard.
- Corbeille : icône vide/pleine ; clic pour ouvrir ; clic droit → Vider la Corbeille.
- Première ouverture : les applications épinglées à la barre des tâches Windows deviennent les applications épinglées du Dock.

## Exceptions connues (à cette étape)

- Les fenêtres réduites sont restaurées par l'icône de l'application (option Mac « Réduire les fenêtres dans l'icône de l'application ») ; pas encore de miniatures à droite du Dock ni d'effet « génie ».
- Écran principal uniquement.
- La Corbeille s'ouvre dans l'Explorateur jusqu'à ce que Fichiers dispose d'une vue Corbeille.
- Wi-Fi/son/batterie du Centre de contrôle ouvrent les pages Windows ; les curseurs sont prévus ultérieurement.
