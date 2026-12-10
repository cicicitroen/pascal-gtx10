# Step-by-step guide

*[Français](GUIDE.md)*

This guide installs the GTX10 pack with no computer knowledge needed. Allow 10 minutes to install, then a long wait on the first launch.

## What you need

- Windows 10 or 11.
- An NVIDIA **GTX 1080** card: the only one tested. A 1070 or 1080 Ti should work, with no guarantee. A 1050 or a 1060 3 GB will not work (see the table in the [README](README.en.md#cards)).
- An up-to-date NVIDIA driver.
- Your game, already installed: a folder that contains the file `game_scarlett_master.exe`, **unmodified**. AMRIATO's launcher modifies this file (there is then a `game_scarlett_master.exe.stock` next to it): larp will refuse that folder. If you use AMRIATO, keep a separate copy of the game that AMRIATO never ran.
- **10 GB free** on drive C:.

## 1. Download the two files

1. Open the pack's page: https://github.com/cicicitroen/pascal-gtx10/releases
   Take the latest version (at the very top). Under its **Assets**, click the pack zip, **`GTX10-pack-v….zip`**.
2. In the text of that same version, click the link to **larp**: it opens the larp version that goes with this pack (another version will not work).
   Under its **Assets**, click the zip ending in **`-windows-FULL.zip`** (`larp-v…-windows-FULL.zip`).

Both files land in your **Downloads** folder.

## 2. Unblock the two files

Windows sometimes blocks files that come from the Internet. For each of the two zips:

1. Right-click the zip → **Properties**.
2. At the bottom, if there is an **Unblock** box, tick it.
3. **OK**.

## 3. Extract larp

1. Right-click the larp zip, **`larp-v…-windows-FULL.zip`** → **Extract All...**
2. In the folder box, erase everything and type: `C:\`
3. **Extract**.

Check: the folder **`C:\Larp`** exists and contains a `bin` folder.

> Put it on an **SSD** if you can (the tests were done on one). It can be `C:\` or another drive (`D:\`, `E:\`...): just type that drive's letter instead, and read `D:\Larp` (for example) wherever this guide says `C:\Larp`.

## 4. Extract the pack into Larp

1. Right-click the pack zip, **`GTX10-pack-v….zip`** → **Extract All...**
2. In the folder box, erase everything and type: `C:\Larp`
3. **Extract**. If Windows asks what to do with files that already exist: **Replace the files in the destination**.

Check: `C:\Larp` now contains **`Jouer-GTX10.cmd`**.

## 5. First launch

1. Open `C:\Larp` and double-click **`Jouer-GTX10.cmd`** ("Jouer" means "Play").
   If a blue window says "Windows protected your PC": click **More info**, then **Run anyway**. The pack is not signed, hence the warning.
2. A black window asks four questions:
   - **Language**: press `E` (English) or `F` (French).
   - **Game folder**: open your game's folder in File Explorer, **drag it into the black window**, then press `Enter`. You can also type its path.
   - **Keyboard**: `Q` for an English keyboard (QWERTY), `A` for a French one (AZERTY).
   - **Controls**: `K` to play with keyboard and mouse, `G` to play with a gamepad (its buttons are then shown on screen).
3. The game opens. At the top of the screen a counter shows the pipelines being compiled, up to about **60,000**.
   **Let it run**: from 30 minutes to 2.5 hours, only once. Don't close anything. You can use the PC for light things, but don't start another game.
4. When the counter is gone, press `Enter` on the **profile** screen. The game starts.

In the first minutes of play the picture may freeze for a moment when you reach a new place. That is normal and goes away afterwards.

## 6. Next times

Double-click **`Jouer-GTX10.cmd`**, that's all. Start-up is quick.

To quit: close the game window. If the black window stays open, close it too.

## Useful keys

| Key | Does |
|---|---|
| `F10` | larp menu (picture, controls, language) |
| `F6` | after `F10`: gives the mouse back to the game |
| `F9` | shows or hides the frames-per-second counter |

The game keys (move, aim...) are in the [README](README.en.md#keys-keyboard--mouse-profile).

## If it does not work

- **"Game not found"**: delete the file `C:\Larp\config-gtx10.cmd`, run `Jouer-GTX10.cmd` again and give the right folder.
- **"not the version larp knows"**: the game's exe was modified by another tool, most often AMRIATO. Give a game folder whose exe is the original (delete `config-gtx10.cmd`, then run again).
- **The game closes by itself during the counter**:
  1. right-click `C:\Larp\config-gtx10.cmd` → **Edit** (or **Open with** → **Notepad**);
  2. replace `GTX10_THREADS_MENU=6` with `GTX10_THREADS_MENU=2`;
  3. save and run again. The counter picks up where it stopped, but it takes longer.
- **Wrong keyboard or language**: delete `C:\Larp\config-gtx10.cmd` and run again to be asked again.
- **The picture is too slow**: `F10` → **Image** → lower the render scale. Another gain (~3 %): add the line `set "GTX10_OMBRES=far"` at the end of `C:\Larp\config-gtx10.cmd` (distant sun shadows lose the mesh objects; remove it to go back).
- **Your antivirus blocks `larp.exe` or `d3d12.dll`**: larp hooks into the game, which some antivirus programs dislike. If you took the files from the two pages in step 1, allow the `C:\Larp` folder in your antivirus.
- **The game crashes after a few minutes (`DEVICE_HUNG`, `0x887A0006`)**: start it again. If it comes back, open a command window in `C:\Larp`, run `Jouer-GTX10.cmd dred` (slower, but the log names what crashed) and attach that log to an *Issue*.
- **You updated the NVIDIA driver**: the counter comes back on the next launch. That is normal.
- **You play with a gamepad but the screen shows keyboard keys**:
  1. right-click `C:\Larp\config-gtx10.cmd` → **Edit**;
  2. replace `GTX10_MANETTE=0` with `GTX10_MANETTE=1`. If the line is missing (pack installed before), add at the end: `set "GTX10_MANETTE=1"`;
  3. save and run again. The pad's buttons are shown; the keyboard still works.
- **PlayStation pad**: add `SDL3.dll` ([SDL 3](https://github.com/libsdl-org/SDL/releases)) to `C:\Larp\bin`. An Xbox pad works as is.

To report a problem: open an *Issue* on the pack's page, with your graphics card and what you see. You can attach the latest file from the `C:\Larp\logs` folder (it contains your PC's paths).
