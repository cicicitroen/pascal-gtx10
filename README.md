# Pack GTX10 — larp sur cartes NVIDIA GTX 10 (Pascal)

*[English](README.en.md)*

Un pack pour [larp](https://github.com/larpcity/larp) qui rend le jeu jouable sur une **GTX 1080**, carte sans mesh shaders ni ray tracing matériel : émulation des mesh shaders, rayons qui ratent proprement, lumière indirecte de substitution réglable en direct, exposition douce, réglages graphiques adaptés, lanceur AZERTY/QWERTY et français/anglais.

**Suis le [guide pas à pas](GUIDE.md).**

> [!CAUTION]
> **Sécurité : télécharge le pack uniquement depuis les [Releases de ce dépôt](https://github.com/cicicitroen/pascal-gtx10/releases)**, et larp uniquement depuis le lien donné dans ces releases. Vérifie les SHA-256 indiqués dans la release.
>
> **N'exécute rien qui vienne d'une autre personne** si tu ne sais pas exactement ce que ça fait : scripts (`.ps1`, `.cmd`, `.bat`), `.exe`, `.dll` ou zips proposés dans une *Pull Request*, une *Issue*, un commentaire, un fork, Discord ou ailleurs, même s'ils disent « corriger » le pack ou viennent « de ma part ». Je ne demande jamais de lancer un script envoyé en commentaire ou en PR.

## Cartes

Testée chez moi sur une **GTX 1080 8 Go** : **15 à 22 img/s** en rendu 0.4 (768x432 remonté en 1920x1080 par FSR 3.1).

| Carte | État |
|---|---|
| GTX 1080 8 Go | testée |
| GTX 1080 Ti | marche chez des joueurs (issue #3 : 22 à 30 img/s) |
| GTX 1070 Ti | rendu correct à 15–23 img/s, mais plantage du pilote (`DEVICE_HUNG`) après 9 à 20 min chez un joueur (issue #4), en cours |
| GTX 1070, Quadro P3000/P4000 et autres Pascal 6 Go et plus | pas testées : devrait marcher en théorie, sans garantie |
| GTX 1060 6 Go | pas testée : peu probable (mémoire vidéo juste, image très lente) |
| GTX 1060 3 Go, 1050 Ti, 1050 | ne marchera pas : le jeu occupe environ 5 Go de mémoire vidéo |

Si tu essaies une autre carte, dis-le dans les *Issues* du dépôt (marche ou pas, img/s).

**Réglages mesurés sur une GTX 1080 Ti** (sortie 1920x1080, échelle `balanced` 0.58, même sauvegarde et même vue, références refaites tous les 4 à 5 essais, plus de 110 lancements ; mesuré avec larp 1.3.0, les trois réglages existent déjà dans le pack v1.2) : ajouter dans `config-gtx10.cmd`

```
set "GTX10_OMBRES=far"
set "LARP_REFLEX=off"
set "LARP_ONE_QUEUE=1"
```

- ombres lointaines `far` : +6 à +8 % ; Reflex coupé : +5 % ; une seule file : +4 à +5 % ; **les trois ensemble : +10 %** (19,6 → 21,6 img/s), sans plantage ni défaut visible ;
- sans effet sur cette carte : les réglages « non testés » du jeu, les textures un cran plus bas, les réglages des fils du processeur ; la sortie en 1280x720 gagne 12 % mais l'image devient nettement plus floue.

Détail des mesures : [vp-fraps/pascal-gtx1080ti](https://github.com/vp-fraps/pascal-gtx1080ti/blob/main/docs/NOTES.md).

> Rien du jeu n'est fourni ni modifié. Les pipelines (shaders compilés) ne sont pas partagés : ce sont des dérivés du jeu, propres à chaque carte et pilote. larp les compile au premier lancement.

## Prérequis

- Windows 10 ou 11, 64 bits (testé sous Windows 11).
- Une GTX 10 (voir le tableau), avec un pilote NVIDIA récent (testé : 581.80).
- Processeur avec **AVX2** (exigé par le patch mesh, `d3d12.dll`).
- Mémoire vive : testé avec 32 Go.
- Environ **8 Go libres** sur le disque de `C:\Larp` : larp et le pack (~0,5 Go), plus les pipelines compilés, qui grossissent en jouant (5 Go après plusieurs jours de jeu).
- Le jeu, **d'origine** (l'exe que larp connaît, voir plus bas).
- Rien d'autre à installer : les DLL Visual C++ sont dans le zip de larp.

## Jouer (sans rien compiler)

1. Ouvrir la dernière version du pack dans les [**Releases**](https://github.com/cicicitroen/pascal-gtx10/releases) de ce dépôt : elle indique la version de larp à prendre, avec son lien. Télécharger ce zip de larp (`larp-v…-windows-FULL.zip`) et l'extraire dans `C:\` (le zip contient déjà un dossier `Larp` → `C:\Larp`). Un SSD de préférence (tests faits sur SSD) ; un autre lecteur que `C:` marche aussi (`D:\Larp`...).
2. Télécharger le zip du pack (`GTX10-pack-v….zip`, même release) et l'extraire **dans `C:\Larp`** (remplacer les fichiers : `bin\larp.exe` est remplacé). Chaque pack ne va qu'avec la version de larp indiquée dans sa release.
3. Lancer **`Jouer-GTX10.cmd`**. Au premier lancement :
   - langue : **F**rançais (défaut) ou **E**nglish ;
   - dossier du jeu (celui qui contient `game_scarlett_master.exe`) : **ouvre-le dans l'Explorateur et fais-le glisser dans la fenêtre noire**, puis Entrée ;
   - ce jeu doit être **d'origine**, pas modifié par AMRIATO : son lanceur change `game_scarlett_master.exe` (il laisse l'original en `.stock` à côté) et larp refuse alors de le lancer. Si tu utilises AMRIATO, garde une copie du jeu à part pour larp ;
   - clavier : **A**ZERTY (défaut en français) ou **Q**WERTY (défaut en anglais).

   Réponses gardées dans `config-gtx10.cmd` (le supprimer pour reposer les questions).
4. Premier lancement : larp compile environ 60 000 pipelines pour ta carte (compteur en haut de l'écran ; **de 30 min à 2 h 30**, une seule fois, puis après chaque mise à jour du pilote), puis écran « Sélecteur de profil » → Entrée. Les gels en jeu disparaissent une fois les décors vus.
   Pendant cette attente, 6 threads compilent ; en jeu, 2 seulement (au-delà, le pilote a planté). Si le premier lancement plante, mettre `GTX10_THREADS_MENU=2` dans `config-gtx10.cmd` et relancer : ce qui est déjà compilé est gardé.

**Mise à jour depuis une version précédente du pack** : renommer l'ancien dossier (`C:\Larp` → `C:\Larp-old`), refaire les étapes 1 et 2 avec les nouveaux zips, puis recopier de l'ancien dossier `data\` (sauvegardes et réglages), `config-gtx10.cmd` et `ambient-live.txt`. Si la version de larp a changé, les pipelines sont recompilés une fois. Sous **Windows 10**, la v1.0 ne démarrait pas ou plantait à l’entrée en jeu (« a host command list did not close ») : corrigé depuis la v1.1 (testé avec l’Agility SDK de larp, pas encore confirmé par un joueur sous Windows 10). Si vous aviez mis `LARP_D3D12_DEBUG=1` pour contourner, retirez-le : il coûte des img/s.

Manette PlayStation (DualShock 4 / DualSense) : ajouter `SDL3.dll` ([SDL 3](https://github.com/libsdl-org/SDL/releases), licence zlib) dans `bin\`. Manette Xbox et clavier/souris : rien à faire.

**En jeu** : `F10` menu de larp (puis `F6` pour rendre la souris au jeu), `F9` panneau de performance. La lumière se règle sans relancer dans `ambient-live.txt` : voir [docs/REGLAGES.md](docs/REGLAGES.md).

### Touches (profil clavier + souris)

| Action | AZERTY | QWERTY |
|---|---|---|
| Se déplacer | Z Q S D | W A S D |
| Viser / tirer | clic droit (ou W) / clic gauche | clic droit (ou Z) / clic gauche |
| Sauter / escalader | Maj | Maj |
| Courir | Ctrl | Ctrl |
| Mêlée | Espace | Espace |
| S'accroupir | R | R |
| Couverture | A | Q |
| Monter / ouvrir | F | F |
| Klaxon / phares | G / H | G / H |

Modifiables dans `controls-azerty.ini` / `controls-qwerty.ini` ou en jeu (F10 > Controls).

## Ce que fait le pack

| Fichier | Rôle |
|---|---|
| `bin\larp.exe` | larp + patch GTX10 (sources : [`larp/`](larp), 2e commit) |
| `bin\shader-replace\` | shaders de remplacement de larp compilés avec le patch (ceux du zip larp d'origine ne vont qu'avec son exe) |
| `bin\d3d12.dll`, `bin\meshemu\` | patch mesh shaders (sources : [`meshemu/`](meshemu)) |
| `bin\fsr\` | AMD FSR 3.1 à la place du FSR4 du jeu (image noire sinon) |
| `Jouer-GTX10.cmd` | lanceur : carte, clavier, langue, programmes écartés, réglages |
| `settings-gtx10.ini` | réglages graphiques conseillés, posés au premier lancement |
| `ambient-live-defaut.txt` | réglages de lumière validés |

Détail des mesures, défauts connus et plantages : [docs/NOTES.md](docs/NOTES.md).

## Compiler soi-même

Voir [docs/COMPILER.md](docs/COMPILER.md). En bref : Rust + VS Build Tools + Windows SDK, puis `outils\compiler-larp.ps1` et `outils\compiler-meshemu.ps1`.

## Faire évoluer le pack avec Claude

[CLAUDE.md](CLAUDE.md) décrit la méthode suivie (réglages en direct, bancs A/B sur vue fixe, captures, règles de sécurité). Avec Claude Code : cloner, ouvrir le dossier, et décrire ce qui ne va pas dans le jeu.

## Licences

larp et meshemu : GPL-3.0 ([larp/LICENSE](larp/LICENSE), [meshemu/LICENSE](meshemu/LICENSE)). Le pack (lanceur, scripts, docs) : GPL-3.0 aussi. FSR 3.1 : licence AMD. Projets dont on a repris des idées ou du code : larp, VIctory-Hydra (lumière de substitution), AMRIATO (liste des programmes mesh écartés), meshemu (JamieTheAnything), darner-nomesh-patch (option des ombres lointaines, GPL-3.0).
