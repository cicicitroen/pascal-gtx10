# GTX10 pack — larp on NVIDIA GTX 10 cards (Pascal)

*[Français](README.md)*

A pack for [larp](https://github.com/larpcity/larp) that makes the game playable on a **GTX 1080**, a card with neither mesh shaders nor hardware ray tracing: mesh shader emulation, clean ray misses, a live-tunable indirect light stand-in, soft exposure, tuned graphics settings, and a launcher with AZERTY/QWERTY and French/English.

**Follow the [step-by-step guide](GUIDE.en.md).**

> [!CAUTION]
> **Security: download the pack only from this repository's [Releases](https://github.com/cicicitroen/pascal-gtx10/releases)**, and larp only from the link given in those releases. Check the SHA-256 listed in the release.
>
> **Do not run anything that comes from someone else** unless you know exactly what it does: scripts (`.ps1`, `.cmd`, `.bat`), `.exe`, `.dll` or zips offered in a *Pull Request*, an *Issue*, a comment, a fork, Discord or anywhere else, even if they claim to "fix" the pack or to come "from me". I never ask anyone to run a script sent in a comment or a PR.

## Cards

Tested here on a **GTX 1080 8 GB**: **15–22 fps** at render scale 0.4 (768x432 upscaled to 1920x1080 with FSR 3.1).

| Card | Status |
|---|---|
| GTX 1080 8 GB | tested |
| GTX 1080 Ti | works for players (issue #3: 22-30 fps) |
| GTX 1070 Ti | renders correctly at 15-23 fps, but a driver crash (`DEVICE_HUNG`) after 9-20 min for one player (issue #4), being looked at |
| GTX 1070, Quadro P3000/P4000 and other Pascal cards with 6 GB or more | not tested: should work in theory, no guarantee |
| GTX 1060 6 GB | not tested: unlikely (video memory too tight, very slow) |
| GTX 1060 3 GB, 1050 Ti, 1050 | will not work: the game uses about 5 GB of video memory |

If you try another card, please report it in the repository's *Issues* (works or not, fps).

**Settings measured on a GTX 1080 Ti** (1920x1080 output, `balanced` scale 0.58, same save and same view, references redone every 4 to 5 runs, more than 110 launches; measured with larp 1.3.0, the three settings already exist in pack v1.2): add to `config-gtx10.cmd`

```
set "GTX10_OMBRES=far"
set "LARP_REFLEX=off"
set "LARP_ONE_QUEUE=1"
```

- far shadows `far`: +6 to +8 %; Reflex off: +5 %; single queue: +4 to +5 %; **all three together: +10 %** (19.6 → 21.6 fps), with no crash and nothing visible;
- no effect on this card: the game's "untested" settings, textures one level down, processor thread settings; 1280x720 output gains 12 % but the picture gets much blurrier.

Measurement details (in French): [vp-fraps/pascal-gtx1080ti](https://github.com/vp-fraps/pascal-gtx1080ti/blob/main/docs/NOTES.md).

> No game files are shipped or modified. Pipeline caches (compiled shaders) are not shared: they are derived from the game and specific to each card and driver. larp builds them on first launch.

## Requirements

- Windows 10 or 11, 64-bit (tested on Windows 11).
- A GTX 10 card (see the table), with a recent NVIDIA driver (tested: 581.80).
- A CPU with **AVX2** (required by the mesh patch, `d3d12.dll`).
- RAM: tested with 32 GB.
- About **8 GB free** on the drive holding `C:\Larp`: larp and the pack (~0.5 GB), plus the compiled pipelines, which grow as you play (5 GB after several days of play).
- The game, **original** (the exe larp knows, see below).
- Nothing else to install: the Visual C++ DLLs are in larp's zip.

## Play

1. Open the latest pack version in this repository's [**Releases**](https://github.com/cicicitroen/pascal-gtx10/releases): it names the larp version to use, with its link. Download that larp zip (`larp-v…-windows-FULL.zip`) and extract it to `C:\` (the zip already holds a `Larp` folder → `C:\Larp`). An SSD preferably (tests were done on an SSD); a drive other than `C:` works too (`D:\Larp`...).
2. Download the pack zip (`GTX10-pack-v….zip`, same release) and extract it **into `C:\Larp`** (replace files: `bin\larp.exe` is replaced). Each pack only goes with the larp version named in its release.
3. Run **`Jouer-GTX10.cmd`**. First run asks for:
   - language: **F**rench (default) or **E**nglish;
   - the game folder (the one with `game_scarlett_master.exe`): **open it in File Explorer and drag it into the black window**, then press Enter;
   - this game must be **original**, not modified by AMRIATO: its launcher changes `game_scarlett_master.exe` (it leaves the original as `.stock` next to it) and larp then refuses to run it. If you use AMRIATO, keep a separate copy of the game for larp;
   - keyboard: **A**ZERTY (default in French) or **Q**WERTY (default in English).

   Answers are kept in `config-gtx10.cmd` (delete it to be asked again).
4. First launch: larp compiles about 60,000 pipelines for your card (counter at the top of the screen; **30 min to 2.5 hours**, once, and again after a driver update); then press Enter on the profile screen. In-game hitches go away once the scenery has been seen.
   During that wait 6 threads compile; in game only 2 (more crashed the driver). If the first launch crashes, set `GTX10_THREADS_MENU=2` in `config-gtx10.cmd` and run again: what is already compiled is kept.

**Updating from an earlier pack version**: rename the old folder (`C:\Larp` → `C:\Larp-old`), do steps 1 and 2 again with the new zips, then copy `data\` (saves and settings), `config-gtx10.cmd` and `ambient-live.txt` from the old folder. If the larp version changed, the pipelines are compiled once more. On **Windows 10**, v1.0 did not start or crashed when entering the game (“a host command list did not close”): fixed since v1.1 (tested with larp’s Agility SDK, not yet confirmed by a player on Windows 10). If you set `LARP_D3D12_DEBUG=1` as a workaround, remove it: it costs fps.

PlayStation pads (DualShock 4 / DualSense): add `SDL3.dll` ([SDL 3](https://github.com/libsdl-org/SDL/releases), zlib license) to `bin\`. Xbox pads and keyboard/mouse: nothing to do.

**In game**: `F10` larp menu (then `F6` to give the mouse back to the game), `F9` performance panel. Lighting is tuned live in `ambient-live.txt` (see [docs/REGLAGES.md](docs/REGLAGES.md), French).

### Keys (keyboard + mouse profile)

| Action | QWERTY | AZERTY |
|---|---|---|
| Move | W A S D | Z Q S D |
| Aim / shoot | right click (or Z) / left click | right click (or W) / left click |
| Jump / climb | Shift | Shift |
| Sprint | Ctrl | Ctrl |
| Melee | Space | Space |
| Crouch | R | R |
| Cover | Q | A |
| Enter / open | F | F |
| Horn / lights | G / H | G / H |

Change them in `controls-qwerty.ini` / `controls-azerty.ini` or in game (F10 > Controls).

## Build

See [docs/COMPILER.md](docs/COMPILER.md) (French): Rust + VS Build Tools + Windows SDK, then `outils\compiler-larp.ps1` and `outils\compiler-meshemu.ps1`.

## Improving the pack with Claude

[CLAUDE.md](CLAUDE.md) (French) describes the method (live tuning, A/B benches on a fixed view, captures, safety rules). With Claude Code: clone, open the folder, and describe what looks wrong in the game.

## Licenses

larp and meshemu: GPL-3.0 ([larp/LICENSE](larp/LICENSE), [meshemu/LICENSE](meshemu/LICENSE)). The pack (launcher, scripts, docs): GPL-3.0 too. FSR 3.1: AMD license. Projects we took ideas or code from: larp, VIctory-Hydra (light stand-in), AMRIATO (list of left-out mesh programs), meshemu (JamieTheAnything), darner-nomesh-patch (far shadows option, GPL-3.0).
