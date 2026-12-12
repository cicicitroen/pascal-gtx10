# Réglages en direct : `ambient-live.txt`

larp relit `ambient-live.txt` (dans le dossier Larp) environ toutes les 0,5 s quand il change : on règle la lumière **sans relancer le jeu**. Le fichier est aussi lu au lancement. Une ligne `clé=valeur` par réglage ; le log de larp confirme chaque changement (`updated live`).

Valeurs du pack (`jeu/ambient-live-defaut.txt`), validées sur une GTX 1080 de jour comme de nuit, dedans comme dehors :

```
ambient=6
neutral=2
chroma=1
raymiss=1
specular=0.4
replaced=0
self=0.8
hue=1.6
calm=0.7
knee=0
evsoft=1
most=12
night=0.05
```

## Lumière indirecte de substitution

Sans ray tracing matériel, la lumière indirecte du jeu laisse les intérieurs presque noirs. larp estime la lumière à partir de l'image elle-même et la mêle à celle du jeu.

| Clé | Pack | Effet |
|---|---|---|
| `ambient` | 6 | Niveau de l'estimation. 0 = coupé. **Au-delà de ~8 la boucle s'emballe** (image jaune ou rose qui reste) : mettre `ambient=0` 4 s puis remettre. |
| `self` | 0.8 | Part de sa propre lumière que l'estimation retire à l'image suivante (anti-emballement). Sous 0.5 : emballement jaune sous les lampes. |
| `hue` | 1.6 | Aucun canal au-dessus de 1,6 × la luminance : pas de dérive de couleur. |
| `calm` | 0.7 | Lissage dans le temps de l'estimation (0 = image par image). |
| `chroma` | 1 | Efface les valeurs vert acide / cyan laissées par des sondes non construites. |
| `most` | 12 | Plafond de la lumière du jeu, en multiples de l'estimation. Plus bas : intérieurs plus sombres de jour, mais bas d'écran et vue plongeante noirs dehors (4 était trop bas). |
| `least` | (1) | Plancher, en multiples de l'estimation. 0 ou absent = 1. |
| `knee` | 0 | N'abaisse le plancher que dans les scènes claires. Si l'éclairage dehors varie de jour en roulant : essayer `knee=0.3`. |
| `night` | 0.05 | Plancher absolu, légèrement bleuté (clair de lune), indépendant de l'écran : les coins sans lampe la nuit ne sont plus noirs. 0.01 = rien ; 0.1 = nettement plus clair ; 1 et plus = la nuit devient un jour gris. Sans effet de jour. |
| `neutral` | 2 | Remplacement neutre des sondes (inactif dans cette version ; gardé tel quel). |

## Reflets

| Clé | Pack | Effet |
|---|---|---|
| `specular` | 0.4 | Part de l'estimation de la pièce donnée aux rayons de reflet qui ratent. 1 = sols mouillés / paillettes ; 0 = coupé. |
| `raymiss` | 1 | Garde le programme du jeu pour les rayons de reflet qui ratent. 0 = coupé : plaques orange « braises » après un mouvement de caméra. |
| `replaced` | 0 | Saute ce programme quand l'estimation le remplace (gain mesuré nul). |

## Image

| Clé | Pack | Effet |
|---|---|---|
| `evsoft` | 1 | Exposition (F10 > Image > Exposition) à épaule douce : le sombre prend tout le gain, le blanc ne brûle plus. 0 = ancien EV qui coupe. |

## Ombres lointaines du soleil

En jeu : **F10 > Image > Ombres lointaines**, en direct, choix gardé dans `settings.ini` (`far_shadows`) et prioritaire sur le lanceur ; « défaut » rend la main au lanceur.

| F10 | `config-gtx10.cmd` | Effet |
|---|---|---|
| complètes | `GTX10_OMBRES=` (vide) | Les 2 cascades lointaines (sur 4) dessinées à chaque image. |
| optimisées | `GTX10_OMBRES=optimisees` | Redessinées une image sur 3 (`LARP_SHADOW_FAR_EVERY=3`) ; entre deux, l'atlas garde le dessin d'avant et le gel (`LARP_SHADOW_FAR_FREEZE=1`) recale ce que lisent l'éclairage et les autres passes sur ce dessin (sans lui, elles clignotent en mouvement). Aussi rapide que « allégées » hors de la ville, ombres gardées ; les ombres lointaines de ce qui bouge avancent par crans. En ville, quand le gel ne reconnaît pas l'image, les cascades sont redessinées en entier : pas de clignotement, pas de gain. |
| allégées | `GTX10_OMBRES=far` | Sans les objets mesh dans les cascades lointaines (`LARP_SKIP_SHADOW_MESH`) : le plus rapide, ombres absentes de 5 à 25 m devant. |

Pour un essai : `GTX10_OMBRES_RYTHME=2` (ou `3,keep=1`, à partir de la 2e cascade). Journal : lignes `shadows: far cascades drawn one frame in N` et `far cascades frozen with the atlas (8th)` (vues non reconnues, octets notés pour une version suivante).

## Réglages repris d'autres forks (coupés par défaut)

Repris de VODKA, d'opex et de pull requests de larp, chacun derrière son interrupteur, **coupés par défaut**. `GTX10_REPRISES=1` dans `config-gtx10.cmd` les allume tous ; un réglage posé à part dans `config-gtx10.cmd` passe avant (ex. `LARP_DEFER_LISTS=0`). Sur une GTX 1080 Ti, la carte est le plafond : aucun gain d'img/s prouvé, aucun plantage vu avec ; une charge du processeur plus haute reste à expliquer (suspects : `LARP_WAIT_SPIN_US`, `LARP_DEFER_LISTS`).

En direct (une clé retirée du fichier garde sa dernière valeur : la remettre à 0 plutôt que l'effacer) :

| Clé | Variable | Effet |
|---|---|---|
| `tilesbarrier` | `LARP_TILES_BARRIER` | Barrières UAV autour des listes de tuiles de l'éclairage (larp #4576) : contre des tuiles noires qui clignotent. |
| `mipsonce` | `LARP_MIPS_TRIM_ONCE` | Mémoire de la carte regardée une fois par image pour les mips, pas à chaque envoi (larp #3035). |
| `scratchreuse` | `LARP_SCRATCH_REUSE` | Tampons des vues d'un dessin gardés d'un dessin à l'autre (larp #2606). |
| `onelockbind` | `LARP_ONE_LOCK_BIND` | Pipeline et signature d'un dessin gardés sous un seul verrou (larp #2416, en partie). |

Au lancement seulement : `LARP_DEFER_LISTS` (`1` ou `auto` : listes traduites par des fils de larp, larp #3863), `LARP_KEEP_EMPTY_HEAPS` (tas de textures vides gardés, contre la perte de la carte, larp #595 par opex), `LARP_OPT_FEED_UNLOCKED` (tas alimenté en 8 morceaux, hors verrou, larp #3859). Et quatre réglages déjà dans larp, que `GTX10_REPRISES=1` allume aussi : `LARP_DESCRIPTOR_STRIPES`, `LARP_TEXTURE_AT_CACHE`, `LARP_COPY_MEMO` (à 1), `LARP_WAIT_SPIN_US` (à 50 : attente active avant de dormir).

## Diagnostic

| Clé | Effet |
|---|---|
| `skip=<hash>,<hash>` | Saute des programmes du jeu (hash de `logs\shader-names.txt`). ⚠ En direct, le tampon du programme sauté **garde sa dernière image** : un effet vu ou non vu ne prouve rien. Pour un vrai test, mettre la ligne **avant** de lancer le jeu (le fichier est lu au démarrage). |
| `keep=1` | Garde engagée la mémoire rendue (gain mesuré nul). |
