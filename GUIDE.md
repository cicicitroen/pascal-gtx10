# Guide pas à pas

*[English](GUIDE.en.md)*

Ce guide installe le pack GTX10 sans rien connaître à l'informatique. Compte 10 minutes d'installation, puis une longue attente au premier lancement.

## Ce qu'il te faut

- Windows 10 ou 11.
- Une carte NVIDIA **GTX 1080** : c'est la seule testée. Une 1070 ou une 1080 Ti devrait marcher, sans garantie. Une 1050 ou une 1060 3 Go ne marchera pas (voir le tableau du [README](README.md#cartes)).
- Le pilote NVIDIA à jour.
- Ton jeu, déjà installé : un dossier qui contient le fichier `game_scarlett_master.exe`, **non modifié**. Le lanceur d'AMRIATO modifie ce fichier (il y a alors un `game_scarlett_master.exe.stock` à côté) : larp refusera ce dossier. Si tu utilises AMRIATO, garde une copie du jeu à part, jamais lancée avec AMRIATO.
- **10 Go libres** sur le disque C:.

## 1. Télécharger les deux fichiers

1. Ouvre la page du pack : https://github.com/cicicitroen/pascal-gtx10/releases
   Prends la version la plus récente (tout en haut). Dans sa partie **Assets**, clique sur le zip du pack, **`GTX10-pack-v….zip`**.
2. Dans le texte de cette même version, clique sur le lien vers **larp** : il ouvre la version de larp qui va avec ce pack (une autre version ne marchera pas).
   Dans sa partie **Assets**, clique sur le zip qui finit par **`-windows-FULL.zip`** (`larp-v…-windows-FULL.zip`).

Les deux fichiers arrivent dans ton dossier **Téléchargements**.

## 2. Débloquer les deux fichiers

Windows bloque parfois les fichiers venus d'Internet. Pour chacun des deux zip :

1. Clic droit sur le zip → **Propriétés**.
2. En bas, s'il y a une case **Débloquer**, coche-la.
3. **OK**.

## 3. Extraire larp

1. Clic droit sur le zip de larp, **`larp-v…-windows-FULL.zip`** → **Extraire tout...**
2. Dans la case du dossier, efface tout et tape : `C:\`
3. **Extraire**.

Vérifie : le dossier **`C:\Larp`** existe et contient un dossier `bin`.

> Mets-le sur un **SSD** si possible (les tests ont été faits sur un SSD). Ça peut être `C:\` ou un autre lecteur (`D:\`, `E:\`...) : tape simplement la lettre de ce lecteur, et lis `D:\Larp` (par exemple) partout où ce guide dit `C:\Larp`.

## 4. Extraire le pack dans Larp

1. Clic droit sur le zip du pack, **`GTX10-pack-v….zip`** → **Extraire tout...**
2. Dans la case du dossier, efface tout et tape : `C:\Larp`
3. **Extraire**. Si Windows demande quoi faire des fichiers qui existent déjà : **Remplacer les fichiers dans la destination**.

Vérifie : `C:\Larp` contient maintenant **`Jouer-GTX10.cmd`**.

## 5. Premier lancement

1. Ouvre `C:\Larp` et double-clique sur **`Jouer-GTX10.cmd`**.
   Si une fenêtre bleue dit « Windows a protégé votre ordinateur » : clique sur **Informations complémentaires**, puis **Exécuter quand même**. Le pack n'est pas signé, d'où cet avertissement.
2. Une fenêtre noire pose quatre questions :
   - **Langue** : appuie sur `F` (français) ou `E` (anglais).
   - **Dossier du jeu** : ouvre le dossier de ton jeu dans l'Explorateur, **fais-le glisser dans la fenêtre noire**, puis appuie sur `Entrée`. Tu peux aussi taper son chemin.
   - **Clavier** : `A` pour un clavier français (AZERTY), `Q` pour un clavier anglais (QWERTY).
   - **Commandes** : `C` pour jouer au clavier et à la souris, `M` pour jouer à la manette (ses boutons s'affichent alors à l'écran).
3. Le jeu s'ouvre. En haut de l'écran, un compteur affiche **« Compilation des pipelines 1234 / 60616 »**.
   **Laisse faire** : de 30 minutes à 2 h 30, une seule fois. Ne ferme rien. Tu peux utiliser le PC pour autre chose de léger, mais ne lance pas d'autre jeu.
4. Quand le compteur a disparu, appuie sur `Entrée` à l'écran **« Sélecteur de profil »**. Le jeu démarre.

Les premières minutes en jeu, l'image peut se figer un instant quand tu découvres un nouvel endroit. C'est normal, ça disparaît ensuite.

## 6. Les fois suivantes

Double-clique sur **`Jouer-GTX10.cmd`**, c'est tout. Le démarrage est rapide.

Pour quitter : ferme la fenêtre du jeu. Si la fenêtre noire reste ouverte, ferme-la aussi.

## Touches utiles

| Touche | Effet |
|---|---|
| `F10` | menu de larp (image, commandes, langue) |
| `F6` | après `F10` : rend la souris au jeu |
| `F9` | affiche ou cache le compteur d'images par seconde |

Les touches du jeu (se déplacer, viser...) sont dans le [README](README.md#touches-profil-clavier--souris).

## Si ça ne marche pas

- **« Jeu introuvable »** : supprime le fichier `C:\Larp\config-gtx10.cmd`, relance `Jouer-GTX10.cmd` et donne le bon dossier.
- **« n'est pas la version que larp connait »** : l'exe du jeu a été modifié par un autre outil, AMRIATO le plus souvent. Donne un dossier du jeu dont l'exe est d'origine (supprime `config-gtx10.cmd` puis relance).
- **Le jeu se ferme tout seul pendant le compteur** :
  1. clic droit sur `C:\Larp\config-gtx10.cmd` → **Modifier** (ou **Ouvrir avec** → **Bloc-notes**) ;
  2. remplace `GTX10_THREADS_MENU=6` par `GTX10_THREADS_MENU=2` ;
  3. enregistre et relance. Le compteur reprend où il en était, mais ça prend plus de temps.
- **Mauvais clavier ou mauvaise langue** : supprime `C:\Larp\config-gtx10.cmd` et relance pour reposer les questions.
- **L'image est trop lente** : `F10` → **Image** → baisse l'échelle de rendu. Autre gain (~3 %) : ajoute la ligne `set "GTX10_OMBRES=far"` à la fin de `C:\Larp\config-gtx10.cmd` (les ombres du soleil au loin perdent les objets en mesh ; on la retire pour revenir).
- **Ton antivirus bloque `larp.exe` ou `d3d12.dll`** : larp se greffe sur le jeu, ce que certains antivirus n'aiment pas. Si tu as bien pris les fichiers sur les deux pages de l'étape 1, autorise le dossier `C:\Larp` dans ton antivirus.
- **Le jeu plante après quelques minutes (`DEVICE_HUNG`, `0x887A0006`)** : relance. Si ça revient, ouvre une fenêtre de commande dans `C:\Larp`, lance `Jouer-GTX10.cmd dred` (plus lent, mais le log nomme ce qui a planté) et joins ce log dans une *Issue*.
- **Tu as mis à jour le pilote NVIDIA** : le compteur revient au lancement suivant. C'est normal.
- **Tu joues à la manette mais l'écran montre les touches du clavier** :
  1. clic droit sur `C:\Larp\config-gtx10.cmd` → **Modifier** ;
  2. remplace `GTX10_MANETTE=0` par `GTX10_MANETTE=1`. Si la ligne n'existe pas (pack installé avant), ajoute à la fin : `set "GTX10_MANETTE=1"` ;
  3. enregistre et relance. Les boutons de la manette s'affichent ; le clavier marche toujours.
- **Manette PlayStation** : ajoute `SDL3.dll` ([SDL 3](https://github.com/libsdl-org/SDL/releases)) dans `C:\Larp\bin`. Une manette Xbox marche directement.

Pour signaler un problème : ouvre une *Issue* sur la page du pack, avec ta carte graphique et ce que tu vois. Tu peux joindre le dernier fichier du dossier `C:\Larp\logs` (il contient les chemins de ton PC).
