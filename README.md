# Omnitrix-style watch app for the CMF Watch Pro 2

A crown-controlled transformation app for a real smartwatch, written in Rust. Turn the crown to pick a creature, slam the watch to transform, and lend it to a friend at your own risk.

*Fan project. Not affiliated with Ben 10, Cartoon Network, Nothing or CMF. This repository has no artwork, voices or sounds from the show. You add your own pictures and sounds in the Studio.*

## What it does

- **Picker:** the crown moves one creature per turn, forwards or back
- **Slam to transform:** needs a jolt from the motion sensor and a palm on the screen at the same moment, so moving your hand does nothing
- **Animations and voices** for each creature, from your own files
- **Cooldown:** blinking red, 20 seconds of rest, then back to normal (switch on **Red ending** in the Studio)
- **Self-destruct prank:** arm it secretly with the crown, and the next person who picks a creature gets a 10-second countdown
- **Watch face:** time, date, battery, steps and an always-on screen
- **Studio:** a local web page for adding pictures and sounds, with a simulator

The whole app fits in 128 KB, which is the limit for one app. Longer sounds are kept in the watch's storage.

## What you need

- A **CMF Watch Pro 2** with the FMC patched firmware and App Loader, from [fmc.tools](https://fmc.tools)
- A **Mac**, with Google Chrome for installing over Bluetooth. The scripts are only tested on macOS
- [Rust](https://rustup.rs) (with `rustup`), [Node.js](https://nodejs.org) and Python 3
- `ffmpeg`, only for taking sounds from YouTube links

> **Warning:** installing patched firmware can permanently break the watch and may affect the warranty. Read [the risks](GUIDE.md#3-before-you-start-the-risks) first. The simulator needs no watch at all.

## Try it without a watch

```bash
git clone https://github.com/Nishantvidhuri/Omnitrix-rust.git
cd Omnitrix-rust
./simulate.sh
```

The first start takes a few minutes. Click to tap, and use the **UP**, **DOWN** and **PRESS** buttons for the crown.

## Make it your own

```bash
./studio.sh
```

This opens the Studio, a web page that runs only on your computer, at <http://localhost:4173>:

![The Studio: sounds, slam strength, effects and the red ending](docs/studio.png)

| You can change | How |
|---|---|
| **Creatures** | Add up to 10 with your own pictures and names |
| **Default face** | Your picture, with time, date, battery and steps |
| **Sounds** | One for each action, and a voice for each creature |
| **Animations** | An opening animation from a GIF or a set of pictures, and the color after a tap |
| **Behavior** | How long a creature stays, slam strength, the always-on screen, the prank and the red ending |

When you're done, click **Build watch file**. The files to install land in `dist/`, and [GUIDE.md](GUIDE.md) explains how to put them on the watch.

To build without the Studio:

```bash
./build.sh
```

**Your uploads stay private.** Git ignores the files the Studio writes them into, so they aren't committed by accident. Only add content you have the right to use.

### Your own GIF animations

The effects in `app/src/alive.rs` (ice, split, slime, flying and so on) are written for one particular GIF each. The scripts in `studio/*.py` pack such a GIF, but the positions and sizes in them match the original pictures. For other GIFs, you need to change the numbers in the script and in the matching Rust file. Without a GIF, the creature is simply shown.

## How it works

| Part | What is in it |
|---|---|
| `app/` | The watch app: `no_std` Rust that draws a few rows at a time |
| `studio/` | The Studio page, its local server and the code that compresses pictures and sounds |
| `soundpack/` | A helper app that copies long sounds into the watch's storage |
| `sdk/` | A copy of the FMC watch app kit, with small changes |

[GUIDE.md](GUIDE.md) goes deeper: the firmware layers, the `.wp2app` file format, and how pictures, animation and sound work.

## Credits

- [cmf-watch-sdk](https://github.com/fmctools/cmf-watch-sdk) by Egor Kolesnikov and the FMC community, MIT licence. The changes are listed in [sdk/CHANGES.md](sdk/CHANGES.md)
- Lettering made from the Aileron typeface (CC0)
- The app kit includes Inter and other fonts under the SIL Open Font License. Their licence texts are next to them
- Emoji in the app kit: Twemoji, copyright Twitter, Inc and other contributors, [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/)

The code in this repository is under the [MIT licence](LICENSE). It does not cover any names, characters or artwork from Ben 10.
