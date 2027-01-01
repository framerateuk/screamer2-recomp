# Screamer 2 Enhanced

**The 3dfx version of Screamer 2 on the screens of today: high res, widescreen and 60 frames a second.**

<p align="center">
  <img src="assets/screenshots/screamer2-ultrawide.jpg" width="100%" alt="Screamer 2 Enhanced on Windows in 21:9 ultrawide: racing through the woods">
</p>
<p align="center"><em>On Windows in 21:9 ultrawide, with the Modern Renderer.</em></p>

<p align="center">
  <img src="assets/screenshots/screamer2-title.jpg" width="49%" alt="Screamer 2 Enhanced on the Steam Deck: the title screen's attract mode on the streets of the city track">
  <img src="assets/screenshots/screamer2-race-deck.jpg" width="49%" alt="Screamer 2 Enhanced on the Steam Deck: a wet race, chasing the pack">
</p>
<p align="center"><em>On the Steam Deck (1280 x 800), with the Modern Renderer.</em></p>

**Screamer 2** (Milestone / Virgin Interactive, 1996) running natively on Windows 10 / 11 and on the Steam Deck: no
DOSBox, no emulator. The game's own code runs directly on your processor, with a modern renderer, widescreen, high frame
rates and controller support around it.

> [!IMPORTANT]
> No game files are included. You need your own copy of Screamer 2: the GOG release, or the original CD.

## What this project is (and what it isn't)

This project is about keeping an old game going: getting it to work on modern systems, in a way that suits modern screens and modern
controllers and does what players expect today, so that people can keep playing the games they own.

It **isn't** a remaster. There are no new car models, no hi-res textures and no attempt to make everything HD or 4K. The cars, the
tracks and the music are the ones from 1996. They are drawn sharply, smoothly and at the shape of your screen, and the game
underneath is still the original.

There is no official remake or remaster of this game that I know of. If one ever comes, please buy it, and support the people keeping
these games alive. Milestone brought the series back in 2026 with a new *Screamer*, which is a game of its own.

## What's new

### The picture

- **The Modern Renderer**: the track, scenery and cars are drawn from the game's own data by a new renderer (Direct3D 11)
  at your display's resolution, with the original's transparency, bilinear filtering and render scaling.
- **Widescreen**, at any aspect ratio up to ultrawide: you see more at the sides (Hor+), nothing is stretched. The 3D scenes
  of the menus are widescreen too.
- **A longer view**: the track is drawn up to three times as far as in 1996, with everything at its full detail.
- **60 frames a second, or your display's refresh rate**: the driving still runs at its original 33 steps a second, so the
  cars handle as they always did, with extra frames drawn in between for smooth motion.

### CRT emulation

Miss the old monitor? The CRT tab in the settings turns the picture into that of a cathode-ray tube, scanlines, curved
glass and all:

- **108 RetroArch CRT shaders** (crt-royale, crt-geom, crt-guest-advanced, crt-lottes, newpixie and many more), through a
  built-in port of [ShaderGlass](https://github.com/mausimus/ShaderGlass).
- Works with the new renderer and with the original picture.
- Every shader's own settings can be changed, with search, favourites and saved profiles.

### The controls

- **Controllers as they should be**: analogue steering and pedals, gears on the bumpers, the next view on Y, and the menus
  on the D-pad. Set up from the first start.
- **Vibration** in races: crashes, landings and the road under the wheels. Off, low, medium or high.
- **A settings menu** in the game (F12, or View), which stops the race while it is open.

### The rest

- **No DOS and no setup program**: put the program next to your game, or next to an image of its CD, and run it.
- **The CD music**, played from your disc image, and the original sound effects.
- **The original look** is still there: set the renderer to *Original (Glide)* for the picture of a 3dfx Voodoo card.

## Setting up

Download `Screamer2Enhanced-<version>.zip` from the [Releases](../../releases) page. The same download works on Windows and
on the Steam Deck.

**If you have Screamer 2 from GOG:**

1. Unzip the download into your Screamer 2 game folder (the one with `GAME.GOG` in it).
2. Run `Screamer2Enhanced.exe`.

**If you have the Screamer 2 CD:**

1. Make a new folder and unzip the download into it.
2. Put your Screamer 2 CD in the same folder, as a CD image (`.cue` and `.bin`, `.iso` or `.mds`).
3. Put an image of your **Screamer Rally** CD there as well. The game needs the 3dfx version of Screamer 2, `S2_3DFX.EXE`,
   from Virgin's "Screamer 2 Patch for 3D Cards", which came on the Screamer Rally CD. The program takes it from there by
   itself. If you already have the file `S2_3DFX.EXE`, you can put that in the folder instead.
4. Run `Screamer2Enhanced.exe`.

```
Screamer2Enhanced.exe
SCREAM2.cue
SCREAM2.bin
SRALLY.cue
SRALLY.bin
```

The names of the images don't matter: the first run finds everything by itself. If something is missing, a message says
what. After that the Screamer Rally image is no longer needed.

**Keep the Screamer 2 CD image:** the game and its music are read from it. An `.iso` works too, but has no music. The music
tracks have to be raw (`.bin`) or `.wav`: from a copy with MP3, OGG or FLAC tracks there is no music.

To update, put the new `Screamer2Enhanced.exe` in place of the old one (up to version 0.2.1 it was called `Screamer2Recomp.exe`:
delete that, and point your Steam shortcut at the new name). Your settings, saves and replays stay.

### Steam Deck

1. Set up the folder as above, anywhere on the Deck. For the GOG release, install the game with
   [Heroic](https://heroicgameslauncher.com/) or copy its folder from a PC.
2. In Desktop Mode, open Steam: *Games > Add a Non-Steam Game to My Library*, browse to `Screamer2Enhanced.exe` and add it.
3. In the shortcut's *Properties*:
   - *Compatibility*: force **Proton 11**.
   - *Launch options*: `PROTON_USE_WOW64=1 SR_COOPERATIVE_TIMER=1 %command%`
4. Back in Gaming Mode, play.

## Controls

| Action | Controller | Keyboard |
|---|---|---|
| Steer | Left stick | Left / Right |
| Accelerate | Right trigger | Up |
| Brake / reverse | Left trigger | Down |
| Gear up / down | RB / LB | Right Shift / Ctrl |
| Next view | Y or right stick click | C |
| Pick a view | | F1 / F2 / F3 / F4 |
| Mirror on / off | X | M |
| Pause menu | Menu or B | Esc |
| **In the menus** | | |
| Move | D-pad | Arrow keys |
| Confirm | A | Enter |
| Back | B or Menu | Esc |
| **Settings** | | |
| Open / close the settings | View | F12 |
| Previous / next tab | LB / RB | Page Up / Page Down |
| **Any time** | | |
| Window / fullscreen | | Alt+Enter |
| The picture without its CRT shader, while held | | F11 |

Plug the controller in before you start the program.

**Entering your name without a keyboard** (Steam Deck or controller): on the name screen, **Up** and **Down** on the D-pad
move the cursor left and right. **A** is Enter.

**Controllers: XInput only** (Xbox controllers and pads that act as one). A PlayStation controller (DS4 / DualSense) or
other DirectInput pad is not seen as it is: add the game to Steam as a non-Steam game with Steam Input on, or use
DS4Windows, so that it appears as an Xbox controller. On the Steam Deck the built-in controls work as they are.

## Settings

**F12** (controller: View) opens the settings: display and aspect ratio, render scale, texture filtering, frame rate,
VSync, the renderer, volumes, controller dead zones and response, and CRT shaders. The race stops while they are open.
They are kept in `data\settings.ini` beside the program, your saves and replays in `data\C\SR`. If the game does not
start, `logs\runtime.log` says why.

- **Renderer** (Graphics): *Modern Renderer* by default. *Original (Glide)* is the picture the game itself draws for a 3dfx
  card. A change applies from the next race.
- **World drawn** (Graphics): *Extended* by default, all that the game shows from the track in view. *Original (game's
  lists)* keeps to the game's own lists, and things pop up as in 1996.
- **Camera collision** (Graphics): on by default. The chase cameras stay in front of walls instead of cutting through them.
- **Input** (Controls): *Automatic* uses the controller if one is connected at the start. A change applies after a restart.
- **Vibration** (Controls): *Medium* by default. There is none while you play with the keyboard.

## Known limits

- Now and then a far building or a stretch of road ahead appears late.
- The flat pictures of the menus are 4:3: black bars at their sides on a wide screen.
- Only the 3dfx program (`S2_3DFX.EXE`, the one on the Screamer Rally CD and in GOG's release) is supported. The later
  `S23DFX.EXE` is a different build.

If something looks wrong, see [Issues and Pull Requests](#issues-and-pull-requests).

## Issues and Pull Requests

**Found a bug? Please report it.** Real problems get looked at, and a good report is what gets them fixed. I need to be able to make it
happen here, so please include:

- what you did, step by step, from starting the game to the moment it went wrong,
- what happened, and what you expected instead,
- where in the game it was (which track and where on it, which car, which view, which weather, or which menu), and whether it happens every time,
- your version of Screamer2Enhanced, your system (Windows version or Steam Deck, graphics card, screen resolution) and your controller,
- screenshots or a short video, if it is something you can see,
- the file `logs\runtime.log` from straight after it happened.

It also helps to know whether the original picture (Graphics, Renderer: *Original (Glide)*) has the same problem.

**Issues made without effort will just be closed.** "It doesn't work" on its own gives me nothing to go on.

**Issues are for bugs, not for feature requests** outside the scope of the original game or the spirit of this enhancement (see
[What this project is](#what-this-project-is-and-what-it-isnt)). Requests for things like new models, new content or new game modes will be closed.

**Want to do something new? Send a pull request**, and I can have a look. Fixes for real bugs are very welcome that way too. Please say
what it changes and how you tested it, and don't include any game files.

And feel free to fork: the code is GPL v3, so you can take it in your own direction.

## How it works

The game's original 32-bit DOS program is loaded unchanged and its code runs directly on your processor. What it expects
around it is written anew in Rust: DOS and its memory, the PC's timers, the 3dfx Glide card, the sound library, the CD drive
and the joystick. Nothing of the game itself is in this repository.

This is a fork of [ScreamerRally-Recomp](https://github.com/Rick-Barber/ScreamerRally-Recomp)
([its own description](docs/README-ScreamerRally-Recomp.md)), which does the same for Screamer Rally (1997). The two games share
most of their engine, so Screamer 2 runs on the same runtime through a map of where each part of the engine is in its own
program. The main parts for Screamer 2:

- **The address map** (`crates/sr-runtime/src/profile/s2_3dfx_map.rs`) turns every address the runtime knows in Screamer
  Rally's `STRT3FX.EXE` into Screamer 2's `S2_3DFX.EXE`. It is made by `tools/screamer2/addrmap.py`, which compares the two
  programs with their relocations masked out (so code that only moved compares equal), plus a few ranges checked by hand.
  Hooks whose bytes are not found in Screamer 2 are skipped with a warning.
- **A second polygon clipper** that Rally never runs but Screamer 2's 3D menu does: its 40 segment-register accesses are
  patched like the first clipper's.
- **Colour keys per texture**: Screamer 2's animated materials use a different transparent colour in each frame.
- **Finding the game** (`apps/screamer2/src/main.rs`): GOG's folder (its `GAME.DAT` is a cue sheet), or the CD image alone,
  which the game runs from as after a full installation. The 3dfx program is read from the Screamer Rally CD image and
  checked by its SHA-256.

## Building from source

With Rust (stable) and [cargo-xwin](https://github.com/rust-cross/cargo-xwin) (or Visual Studio 2022's C++ build tools on
Windows):

```
rustup target add i686-pc-windows-msvc
cargo build --release          # on Windows
cargo xwin build --release     # on Linux or a Mac
```

The program is `target/i686-pc-windows-msvc/release/Screamer2Enhanced.exe`. The CRT shader library (`crt-shaders.pak`) is
in the release zip: put it next to the program for the CRT tab.

## Legal

This project contains **no part of the original game**: no game data and no executables. It runs the copy you provide.

*Screamer 2* and *Screamer Rally* are © Milestone / Virgin Interactive. This project is not affiliated with or endorsed by
them.

The code is released under the **GNU General Public License v3.0** ([LICENSE](LICENSE)).

## Credits

- **Milestone**, for the original game, and Virgin Interactive for the 3D card patch.
- **Rick-Barber**, for [ScreamerRally-Recomp](https://github.com/Rick-Barber/ScreamerRally-Recomp), the runtime this
  project is a fork of, and **Cyberbonzo** for its [Proton fixes](https://github.com/Cyberbonzo/ScreamerRally-Recomp).
- **mausimus**, for ShaderGlass, and the libretro shader authors (CRT emulation).
- Developed with [Claude Code](https://claude.com/claude-code).
