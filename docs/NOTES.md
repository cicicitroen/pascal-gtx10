# Notes techniques (ce qu'on a mesuré)

Tout a été mesuré sur une GTX 1080 8 Go, larp 1.2.3, sortie 1920x1080, rendu FSR 3.1 à 0.4. Les chiffres d'img/s viennent du panneau de larp (F9) ou de son log.

## Performance

- **La carte est le plafond** : la ligne du log « the card about N% busy » est à 95–100 % et suit les img/s. ~41–50 ms de GPU par image → 15–22 img/s.
- Les img/s suivent le **nombre de draws**, pas les pixels : ~20 % seulement du temps dépend de la résolution interne. Échelle 0.333 : +3 % (feuillage en blocs) ; 0.5 : −8 %.
- L'émulation des mesh shaders (d3d12.dll) prend 1/3 à 40 % du temps GPU. `meshemu\wave-reads-all.txt` fait passer ~950 paires de la voie lente (compute + barrière + draw) à la voie « corner » (un draw) : +23 % chez Jason. `bin\meshemu-corner-maj.ps1` (lancé par le lanceur) convertit les paires vues aux parties précédentes.
- Réglages F10 « bas » : chacun ±1–7 %. Ensemble : ~+4 %.
- Le zip larp 1.2.3 FULL livre l'Agility SDK 1.620 (`bin\D3D12\D3D12Core.dll`). Avec lui, sur une GTX 1080 + meshemu, le jeu plante ~5 s après l'entrée en jeu : « a host command list did not close (0x80004005) ». Avec la couche de debug D3D12, plus de plantage (elle masque le problème). Le lanceur v1.0 mettait `LARP_AGILITY=0` (runtime D3D12 de Windows), comme une installation sans `bin\D3D12`. Écartés en cherchant : langue, sauvegarde, réglages, caches, `msvcp140/vcruntime140` du zip, exe et d3d12.dll.
  - Retour des joueurs (issues #1, #2, #3, #5) : sous **Windows 10**, le runtime de Windows n'a pas les barrières « enhanced » (SDK 602, ou 4 sur un vieux Windows 10) → larp ne crée aucun périphérique, le jeu ne démarre pas. Avec l'Agility SDK, ils retombent sur le plantage ; la couche de debug le masque (22 à 30 img/s sur 1080 Ti).
  - Cause (trouvée le 8/12, pack v1.1) : meshemu. Avec l'Agility SDK 1.620, chaque command list reçoit sa propre vtable, sur le tas, remplie pour le GPU : DispatchMesh y pointe vers un bout de code « non supporté » qui fait échouer le `Close` (E_FAIL) sur une carte sans mesh shaders. meshemu accrochait ses hooks vtable par vtable, avec 8 places : au-delà de 8 listes, les suivantes n'étaient plus accrochées et leurs DispatchMesh partaient tels quels. La couche de debug et DRED enveloppent les listes (une seule vtable), d'où le masquage. Correctif (`meshemu/proxy/proxy.cpp`, `HookSlot`/`OrigFor`) : une vtable est rangée par « sorte » (QueryInterface et GetType, slots 0 et 8) et par original ; une vtable de même sorte est accrochée sans nouvelle place, et son original est celui de sa sorte. Vérifié : 6 min en jeu avec l'Agility 1.620, sans couche de debug, plus de 7 millions de draws émulés.
  - Fausse piste : les barrières `SyncAfter = NONE` corrigées dans larp 1.2.5 (#2389) ne changeaient rien à ce plantage. Pour retrouver une liste refusée : build `diagnostics` + `LARP_GTX10_NOTES=1`, le log liste ses commandes et le module de son DispatchMesh (`D3D12Core.dll` = liste non accrochée).
- larp 1.2.6 arrête le jeu (code 78) sur une carte sans `SV_Barycentrics`. Le patch continue quand meshemu est chargé, comme en 1.2.3. En pratique aucun pipeline n'est refusé (0 dans 41 logs) : meshemu-conv retire les barycentriques des pixel shaders qui vont avec un mesh shader (`remove_barycentrics` : entrées interpolées par la carte, barycentriques au centre du triangle), la même méthode que le repli de darner-nomesh-patch.
- `LARP_PRELOAD_THREADS` au-delà de 2 : le pilote (nvwgf2umx.dll) plantait parfois en compilant (4 et 12 testés en jeu, sur un PC dont la RAM était instable à ce moment-là). Le premier lancement à 2 threads prend ~2 h 20 (~430 pipelines/min sur un Ryzen 7 3700X). D'où `LARP_PRELOAD_THREADS_MENU` (ajouté par le patch) : `GTX10_THREADS_MENU` threads (6) pendant l'attente au menu, 2 en jeu.
- Chaque changement F10 marqué « (reset) » recrée les cibles de rendu : la VRAM monte (5,2 → 7,3 Go après ~20) puis 3 img/s. Relancer après une dizaine de changements.

## Image

- **Grain blanc / parquet blanc / tee-shirt bizarre en intérieur** : 3 programmes d'éclairage indirect parcourent des structures RT que rien ne construit et lisent n'importe quoi. Sautés par le lanceur (`LARP_SKIP_PIPELINES=f22a…,b58e…,f607…`), mêmes img/s.
- **Diffusion sous-surface** medium = grain blanc en bas des vêtements en mouvement ; low = propre.
- **Intérieurs noirs** sans RT : lumière de substitution (`ambient.rs`, portée de VIctory-Hydra), voir [REGLAGES.md](REGLAGES.md).
- **Éclairage dehors qui suivait l'écran en roulant** : le plancher (6 × l'estimation) passait au-dessus de la lumière du ciel du jeu. `knee` n'abaisse plus que ce plancher.
- **Bas d'écran noir / vue plongeante noire** : le plafond `most=4` écrasait la lumière du jeu quand l'écran est sombre. `most=12`.
- **Coins noirs la nuit sans lampe** : l'estimation y est quasi nulle (rien à l'écran pour l'alimenter) ; ni `most` ni `least` n'y font rien. Plancher absolu `night=0.05`.
- **Exposition** : l'EV de larp multipliait l'image finie puis coupait → blanc brûlé à +0.5. Épaule douce (`evsoft`).

## Défauts connus (non corrigés)

- **Parquet brillant de jour** (voile blanc granuleux) : reflet du ciel par les rayons de reflet qui ratent tous sans RT. Ni `most`, ni `ambient`, ni `raymiss`, ni `specular` n'y changent rien. Sauter au lancement `6d7fe7745ab9c6d8` (RaytraceVBuffer) + `3592426e3e9142d8` (Primary_Gather) rend le parquet mat **mais abîme l'eau** (plaques sombres bavées) : l'eau passe aussi par ces programmes. `17e736204a05a105` (PrefilterRadianceMips) : aucun effet. Piste : décider par pixel dedans/dehors dans un hook de reflets.
- **Lumière de jour dans la maison** (toujours là avec le pack v1.1, vu le 8/12) : intérieur de jour encore faux ; à reprendre avec le parquet ci-dessus.
- **Téléphone invisible en pleine journée** (8/12, pack v1.1) : le téléphone du personnage ne s'affiche pas de jour, s'affiche la nuit. Non étudié (piste : exposition / substitut de jour, ou un programme refusé).
- **Arbres et palmiers sans feuilles** (issues #7 et #8, packs v1.0 et v1.1) : **voulu** : `LARP_LEAVE_OUT` du lanceur reprend le préréglage « cars » d'AMRIATO (feuillages, traces de feu et leurs ombres, brume de chaleur : 34 programmes mesh). Mesuré avec AMRIATO sur la 1080 : les arbres coûtent ~20 ms par image. Les remettre = option à mesurer (img/s contre qualité).
- **Sol qui scintille** (issue #8, GTX 1080) : non reproduit ici.
- **Saccades d'une demi-seconde** (issue #8, GTX 1080 + i9-11900K) : absentes selon lui avec un autre patch « sans mesh ». Cause trouvée et corrigée le 8/12 (voir le comparatif plus bas) : meshemu compilait sur le thread de rendu les pipelines dont la conversion arrivait en cours de jeu. À confirmer par lui.
- **Points violets / bleus / verts sur la végétation aux jumelles** : présents avec tous les substituts coupés (ambient, specular, raymiss, night à 0) → rendu du jeu traduit, pas nos réglages.
- **Blocs sur l'eau par intermittence** : programmes 64 voies sur des vagues de 32 voies dans le traducteur ; VIctory-Hydra corrige ça (`VICTORY_LOOPS_WAVE`), pas encore porté.
- Transitoire ~1 s sombre + points lumineux après une désocclusion (accumulation du jeu).
- Compresseurs de textures BC1/BC3 (`CS_CompressBC1Mip0`, `CS_CompressBC3Mip0`) refusés par le compilateur NVIDIA en 1.2.3.

## Plantages vus

- **1070 Ti, pack v1.1** (issue #4) : `DEVICE_HUNG` au premier vol de voiture du prologue ; avec `dred`, rien en 30 min (dred ralentit et peut masquer le problème). En attente du log d'un plantage sans dred.
- `DXGI_ERROR_DEVICE_HUNG` (0x887A0006) + nvlddmkm 13/153 avec VRAM ~6,9 Go : larp ≥ 1.1.12 baisse le budget de streaming sur les cartes < 10 Go. Si ça revient : `Jouer-GTX10.cmd dred` (le log nomme la commande fautive ; −25 % d'img/s).
- Xid 13 « TEX LAYOUT » : un shader lit une texture avec un descripteur de mauvaise dimension.
- Sortie 1280x720 + FSR4 du jeu : division par zéro. Le pack force 1920x1080 et FSR 3.1.

## À faire (lanceur)

- **Choix « manette » au premier lancement** (issue #9) : **fait** (10/12). Question « Commandes » après le clavier, `GTX10_MANETTE` dans `config-gtx10.cmd` ; à 1 : `LARP_CONTROLS=pad` et `LARP_PROMPTS=auto` (boutons Xbox, ou PlayStation si une DualSense/DS4 est branchée, issue #8). Les réglages clavier (`LARP_CONTROLS_INI`, `LARP_MOUSE_CAMERA`, `LARP_KEYBOARD_DRIVING`) restent posés : essayé en jeu avec une manette Xbox (`pad` + boutons Xbox), boutons justes et manette sans défaut. Sans la ligne (anciennes configurations) : clavier comme avant. Manette PlayStation non essayée.

## Comparatif avec darner-nomesh-patch (8/12)

Leur patch (cgz12345/darner-nomesh-patch : émulation mesh dans larp, repli sans barycentriques) appliqué sur le même larp que le nôtre et compilé avec les mêmes options. Même sauvegarde (balcon de Jason, visée W tenue, 30 s), même lanceur (sortie 1920x1080, FSR 3.1, mêmes programmes écartés), échelle imposée aux deux, essais alternés. img/s :

| Essai | Nous | Eux |
|---|---|---|
| 0.4, sans arbres (lanceur actuel) | 21,2 / 21,3 / 20,6 | 20,5 / 19,9 / 20,5 |
| 0.4, rotation de caméra 20 s | 19,3 (p99 115 ms) | 17,5 (p99 260 ms) |
| 0.4, arbres remis | 18,7 puis 19,1 | 19,0 |
| 0.4, arbres, rotation | 15,4 (gel de 3,5 s la 1re fois) puis 17,2 (p99 86 ms) | 16,3 (p99 90 ms) |
| 0.5 | 18,4 (19,7 l'après-midi) | 19,3 |
| 1 (natif) | 13,3 | 13,0 |
| 0.4, ombres lointaines sautées (`LARP_SKIP_SHADOW_MESH=far`) | option absente | 21,3 (sans arbres), 20,4 (avec) |
| 0.4, sans leurs lots de draws | — | 9,1 |
| VRAM | 4,7–5,3 Go | 5,4–6,2 Go |
| Plantages | 1 sur 9 lancements (pilote, nvwgf2umx, écriture à 0x80010, au chargement) | 0 sur 11 |

- Performances à égalité (±5 %) : leurs lots de 32 draws compensent l'écriture des sommets en mémoire ; sans les lots, 9 img/s.
- Saccades : chez nous, un pipeline mesh jamais vu est converti par meshemu pendant le jeu (gel de 8 s au chargement et de 3,5 s en tournant, la 1re fois avec les arbres) ; rien de tel chez eux.
- Image : arbres identiques une fois remis ; traînées colorées du natif dans les deux. Téléphone : bug confirmé chez nous (écran gris de jour) ; chez eux la flèche haut ouvre l'appli de scan, non vérifié.
- Leur saut des ombres lointaines : +4 à 7 %, transposable chez nous.

### Hybride : ce qu'on a gardé d'eux (8/12, soir)

Leur patch fusionné au nôtre (dépôt local, branches « gtx10 », « darner », « hybride »), mesuré avec les mêmes 30 s de vue fixe + 20 s de rotation, à 0.4 :

| Variante | Vue fixe | Rotation | VRAM |
|---|---|---|---|
| Eux | 19,3 / 20,9 | 15,6 (pic 1,4 s) / 17,8 | 5,5–5,6 Go |
| Hybride, émulation dans larp (la leur) | 19,4 / 22,2 / 22,0 | 18,1 / 19,3 / 19,1 | 5,3 Go |
| Hybride, meshemu (la nôtre) | 23,3 | 20,6 | 4,9 Go |
| Pack v1.1 | 23,2 | 20,4 | 4,8 Go |
| Hybride, meshemu + ombres lointaines sautées | 24,1 (p99 74 ms) | 21,6 | 4,8 Go |

- **Émulation dans larp** : 5 % sous meshemu et 0,5 Go de VRAM en plus sur une GTX 1080, et une recompilation complète des pipelines. Gardée hors du pack (branche « hybride »). À chaque lancement de leur paquet, 61 programmes compute de `bin\shader-replace` sont refusés (« Paramètre incorrect ») : leurs `.dxil` diffèrent de ceux de notre build, avec lesquels rien n'est refusé.
- **Repli barycentriques** : déjà fait par meshemu-conv (voir Performance) : rien à prendre.
- **Validation** (notre larp + l'option + le nouveau d3d12.dll, cache de shaders du pack recopié : 0 pipeline à refaire, monde à 97 s comme le pack) :

  | Essai | Vue fixe | Rotation | VRAM |
  |---|---|---|---|
  | Pack v1.1 | 22,6 (p99 112 ms) | 20,9 | 4,9 Go |
  | Option coupée | 23,1 (p99 128 ms) | 20,9 | 5,1 Go |
  | `far` (2 essais) | 23,5 / 23,7 (p99 90 ms) | 21,4 / 21,4 | 4,8 Go |

  `far` : ~600 draws mesh d'ombre en moins par image (~930 en tournant), +2 à 5 % en vue fixe, +2 % en rotation, moins de pics. Le 5e lancement a planté au chargement dans le pilote (`nvwgf2umx.dll`, tas corrompu en créant un pipeline, 4 threads de création en même temps, aucune compilation tardive en cours) : même famille que le plantage du pack au chargement.
- **Ombres lointaines** : prises, en option (`GTX10_OMBRES=far` → `LARP_SKIP_SHADOW_MESH=far`), coupée par défaut. Atlas du soleil à 0.4 : 768x3072, 4 cascades de 768² l'une sous l'autre ; la 3e reçoit à elle seule ~70 % des draws mesh d'ombre. `far` garde les 2 premières. Corrigé au passage : leur règle lisait aussi les tranches d'un tableau d'ombres de lampes (256x256) comme des cascades et coupait l'ombre de la 3e lampe ; chez nous seules les cellules de l'atlas comptent. Rien dans la clé du cache de shaders : pas de recompilation.
- **Saccades** : nos gels venaient de meshemu, qui compilait sur le thread de rendu les pipelines dont la conversion (en arrière-plan) arrivait en cours de jeu : 60 à 875 ms chacun, souvent plusieurs dans la même image. Ils sont maintenant compilés par un thread à part (`BuildLater` dans `proxy.cpp`) ; le draw attend sa conversion comme avant. Premier essai : 169 compilations tardives, toutes hors du rendu. `meshemu\sync-build.txt` remet l'ancien comportement (pour comparer).
- Plantages de la soirée (RAM instable, BSOD le même jour) : 3 sur 12 lancements des variantes hybrides (pilote 0xc0000409, carte bloquée au chargement, tas corrompu dans larp à la création des pipelines), 0 sur 2 pour eux, 0 sur 2 pour le pack, 1 sur 5 pour notre build final (ci-dessus). Rien de concluant tant que la RAM n'est pas réglée ; à refaire ensuite (piste si ça reste : moins de compilations du pilote en parallèle, meshemu en ajoute une par pipeline mesh).

## Lossless Scaling (génération d'images sur une 2e carte)

Profil qui marche : LSFG 3, adaptatif 30, flow scale 100, capture DXGI, génération sur la 2e carte. À 15–22 img/s de base, les mouvements rapides de caméra déforment (il faut 30–40 vraies images/s pour bien faire). Essais possibles : Queue target 1, ou X2 fixe.

## Telephone vide de jour (corrigé 9/12)

- Build diag, telephone ouvert (contacts), dump de toutes les cibles : l'interface du telephone est bien dessinee dans sa cible 512x1024 sRGB (f29) : heure, icones, "Rappels". Le dessin de l'UI marche.
- L'ecran du telephone dans le monde reste uniforme (albedo 0c0408, aucune trace d'UI dans la couleur HDR 768x432) : la texture est mal lue ou trop faible a l'ecran.
- Exposition de jour lue dans la cible 1x1 : 0.00036 (log2 -11.45). Piste : l'emissif de l'ecran n'est pas compense par l'exposition (visible la nuit seulement). Relecture CPU de l'exposition saine (copyback : 1 Map/image, copies arrivees).
- Suite : meme dump la nuit (jeu relance 00:09 dans le dossier de test, save a 13h22, nuit dans ~13 min) et comparer ; si l'UI apparait la nuit, chercher d'ou vient le multiplicateur d'emissif.
- Crash titre (larp-image+0x53e16e8, lecture 0xffffffff00000009) 4 min apres le dump, meme famille que les precedents.

### Suite (9/12, nuit puis lever du jour)
- Ce n'est pas un écran noir : l'UI est dessinée mais trop faible de jour, sous le reflet du ciel sur la vitre. Elle s'efface progressivement au lever du jour (vu par le joueur, 7 h en jeu).
- `raymiss=0` change le voile gris (c'est le reflet). `ambient=0` rend l'UI un peu plus lisible. `most`, `evsoft` et `specular` n'y font rien.
- La texture de l'UI (512x1024 f29) n'est lisible que pendant quelques draws G-buffer. Le seul propre au téléphone ouvert vu le 9/12 est le pixel `90487027c0920b4c`, qui ne tourne que ~2 s à l'ouverture. Rien de l'UI dans le G-buffer en fin d'image, jour comme nuit.
- Les essais `skip=` en direct ne prouvent rien (image figée, voir CLAUDE.md).
- Piste « constantes périmées NVIDIA » (USER_ZERO) : compilée, pas testée, **écartée** (la cause était 909d, plus bas). Peu probable vu la baisse progressive avec le jour ; elle force aussi à recompiler tout le cache de pipelines. Le code est gardé comme trace dans la branche `piste-user-zero`, à ne pas fusionner.
- À faire : trouver le programme qui lit l'UI (accès par le tas, absent des tables). Pour ça, enregistrer les draws de la fenêtre où l'UI est lisible (`LARP_RECORD`, F8) et comparer jour et nuit.

### Cause et correctif (9/12)
- Le programme de l'écran est le pixel `909d7b7af414d9e0` (PS_DeferredTextured, mesh `5cbcffe7dfa18da4`), dessiné en « corner » (meshemu, ExecuteIndirect) juste après le corps du téléphone (`68cf7088c42fc83f`, qui n'écrit que l'albédo noir de l'écran). En build diag, les draws corner n'apparaissent ni dans `frame-N-ops.txt` ni dans l'enregistreur : d'où les fausses pistes (68cf, compute matériau).
- Cause : 909d écrit dans le G-buffer (mrt5) un émissif = couleur de l'UI × 1/L. 1/L est le 2e dword du buffer lux de `3fe821a8916a4564` ([L, 1/L, 8, 1/8], L plafonné à 256). L'éclairage remultiplie par L, donc à l'écran l'UI ne vaut plus que sa couleur × l'exposition. À midi l'exposition est 1,97e-4 contre 0,205 le soir : l'UI est ~1000 fois plus sombre et noyée sous le reflet du ciel.
- Correctif dans `by_hash/code.rs` : 3 entrées `Code` pour 909d (len 7040, fnv 0x9d88_3fda_e7bb_eed0). Elles prennent max(1/L, L^1,5/512) au lieu de 1/L dans les deux chemins (0x1638, et 0x172c/0x176c). L^1,5 est calculé sur les bits du flottant : b + b/2 moins 0x24400000. Rien ne change jusqu'à L ≈ 12 (soir, nuit). À L = 256 le facteur vaut 8 au lieu de 1/256 : l'écran doit être environ 2 fois plus lumineux que le soir (l'exposition baisse à peu près en L^-2,2 entre les deux mesures). Les entrées 68cf (plancher 0,1) sont retirées : c'était le mauvais programme.
- Vérifié en jeu avec une première version, max(1/L, L/128), en diag puis en release (dossier de test à part) :
  - midi (save 02:15, 12 h 55) : écran lisible ; émissif mesuré 0,286 contre 0,00056 avant ;
  - matin (8 h) : lisible ;
  - soir (save 01:41, 18 h 49) : inchangé (0,0137).
- Version L^1,5 (celle du dépôt) testée en jeu par le joueur le 9/12 : écran lisible de jour.
- Méthode de mesure fiable : `skip=` en direct, puis lecture chiffrée de l'entrée émissive du composite (`f0c91b4d2578f5bf`, t0+158) avec `LARP_RECORD`. Sauter 909d met l'émissif à 0. Méthode complète : `DIAGNOSTIC.md`.
- À faire :
  - Vérifier d'autres écrans (télé, ordinateur) s'ils utilisent ce programme : ils seraient eux aussi plus lumineux de jour.
  - Faire apparaître les draws corner dans les dumps et l'enregistreur diag. Un patch d'essai existe hors dépôt (draw.rs) ; il n'est pas reporté.
