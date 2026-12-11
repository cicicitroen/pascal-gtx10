GTX10 pack for larp - NVIDIA GTX 10 cards (Pascal)
=================================================
(Francais : LISEZ-MOI-GTX10.txt)

Cards
- Only tested on a GTX 1080 8 GB: 15-22 fps.
- GTX 1080 Ti, 1070 Ti, 1070: should work in theory, no guarantee.
- GTX 1060 6 GB: unlikely. GTX 1060 3 GB, 1050 Ti, 1050: will not work
  (the game uses about 5 GB of video memory).

Install (step-by-step guide: GUIDE.en.md on the pack's page)
1. Download the larp-v...-windows-FULL.zip of the larp version named in the pack release (link inside)
   and extract it to C:\ (it already holds a Larp folder -> C:\Larp). An SSD preferably (tests were done
   on an SSD); another drive works too (D:\Larp...: use its letter instead of C: from then on).
2. Extract this zip INTO C:\Larp (replace files: bin\larp.exe and bin\shader-replace are replaced).
3. Run Jouer-GTX10.cmd ("Jouer" means "Play"). The first run asks for:
   - the language: F = French (default), E = English;
   - the game folder (the one with game_scarlett_master.exe): open it in File Explorer and drag it
     into the black window, then press Enter. The game must be original, not modified by AMRIATO
     (its launcher changes the exe and leaves the original as .stock): otherwise larp refuses it;
   - the keyboard: A = AZERTY, Q = QWERTY;
   - the controls: K = keyboard and mouse, G = gamepad (its buttons on screen).
   Answers are kept in config-gtx10.cmd (delete it to be asked again).

First launch
- larp compiles about 60,000 pipelines for the card (counter at the top of the screen): 30 min to 2.5 hours,
  only once (and again after a driver update). Then the profile screen: Enter.
- During that wait 6 threads compile, in game 2. If the first launch crashes: set
  GTX10_THREADS_MENU=2 in config-gtx10.cmd and run again (what is compiled is kept).
- Hitches of a few seconds in game go away once the scenery has been seen once.
- No game files are shipped or modified.
- Gamepad: GTX10_MANETTE=1 in config-gtx10.cmd (add the line if missing) = the pad's buttons on
  screen. PlayStation pad: add SDL3.dll (SDL 3) to bin\. Xbox pad: nothing else to do.

In game
- F10: larp menu (graphics, render scale, language, controls). After F10, press F6 to give the mouse
  back to the game.
- F9: performance panel.
- ambient-live.txt: lighting settings, applied without restarting (see docs\REGLAGES.md in the repository).
- To quit: close the game window.

Expected on a GTX 1080: 15-22 fps at render scale 0.4 (768x432 upscaled to 1920x1080 with FSR 3.1).
Option: the line set "GTX10_OMBRES=far" in config-gtx10.cmd gives ~3 % more fps (distant sun shadows lose
the mesh objects).
Requirements: Windows 10/11 64-bit, recent NVIDIA driver (tested: 581.80), CPU with AVX2 (d3d12.dll),
tested with 32 GB of RAM, about 8 GB free on the drive (the pipelines grow as you play).

Sources, build scripts and test method: https://github.com/cicicitroen/pascal-gtx10
Licenses: larp and meshemu are GPL-3.0 (LICENSE-larp.txt, bin\meshemu\LICENSE);
FSR 3.1: AMD license (bin\fsr\license.md); DXC: bin\meshemu\tools\dxc-licenses.
