# Custom apps on the CMF Watch Pro 2: the full guide

How the watch was opened up for custom apps, how Xenoshift is built and installed, and what is inside the files.

Written in December 2026. Every build gets the next version number, written as `N` here.

**Contents**

1. [The idea in one minute](#1-the-idea-in-one-minute)
2. [Is this really "rooting"?](#2-is-this-really-rooting)
3. [Before you start: the risks](#3-before-you-start-the-risks)
4. [Step 1: install the patched firmware](#4-step-1-install-the-patched-firmware)
5. [Step 2: install App Loader](#5-step-2-install-app-loader)
6. [Step 3: install Xenoshift and its sounds](#6-step-3-install-xenoshift-and-its-sounds)
7. [Using Xenoshift](#7-using-xenoshift)
8. [Making your own version in the Studio](#8-making-your-own-version-in-the-studio)
9. [What happens when you press Build](#9-what-happens-when-you-press-build)
10. [Inside a .wp2app file](#10-inside-a-wp2app-file)
11. [What the watch does with the file](#11-what-the-watch-does-with-the-file)
12. [Why there are several sound files](#12-why-there-are-several-sound-files)
13. [How pictures, animation and sound work](#13-how-pictures-animation-and-sound-work)
14. [Updating, removing and going back to normal](#14-updating-removing-and-going-back-to-normal)
15. [When something goes wrong](#15-when-something-goes-wrong)
16. [Folder map](#16-folder-map)
17. [Word list and links](#17-word-list-and-links)

---

## 1. The idea in one minute

The watch normally runs only what CMF put on it. Three layers change that:

```text
┌──────────────────────────────────────────────┐
│  3. Xenoshift          your app and sounds   │  changes often, safe to replace
├──────────────────────────────────────────────┤
│  2. App Loader         starts custom apps    │  installed once, updated rarely
├──────────────────────────────────────────────┤
│  1. Patched firmware   the normal CMF system │  installed once, the risky step
│     + a small addition called the "stub"     │
└──────────────────────────────────────────────┘
```

- **The patched firmware** is CMF's own system, version `1.0.0.73`, with a small extra piece of code. The normal features stay.
- **App Loader** is the program that shows **Custom Apps** and runs them.
- **Xenoshift** is one of those apps. It can also take the place of the watch face.

Only layer 1 changes the system. Installing or removing an app never touches the firmware again.

## 2. Is this really "rooting"?

People call it that, but it isn't the same as rooting an Android phone or a Fire TV.

| | Android device | CMF Watch Pro 2 |
|---|---|---|
| **System** | Android | Zephyr, a small system for simple devices |
| **What you change** | You gain "root", the administrator account | There is no such account, so you install changed firmware |
| **Installing apps** | APK files, for example over ADB | `.wp2app` files, over Bluetooth |
| **USB cable** | Carries data | On this watch, the Mac saw no data over it, only charging |

So the correct name is **installing patched firmware**.

## 3. Before you start: the risks

**Installing firmware can permanently break ("brick") the watch.** Only do it if you can accept losing the watch.

- It's unofficial, so it may affect your warranty.
- FMC marks each firmware as tested on hardware or only in an emulator. Read that label first.
- FMC also offers the stock firmware for going back, but that only helps if the watch still starts and connects.

**Checklist**

- [ ] The watch is a **CMF Watch Pro 2**, not a Watch 3 Pro.
- [ ] **Settings > About** on the watch shows `1.0.0.73`. This patched firmware is built on exactly that version.
- [ ] The battery is at least 50%, and the watch is on its charger.
- [ ] Bluetooth is **off on your phone**. The watch accepts one connection at a time, and the phone would interrupt.
- [ ] You have a Mac with **Google Chrome**, because the site talks to the watch over Chrome's Bluetooth.
- [ ] The Mac won't go to sleep during the install.

## 4. Step 1: install the patched firmware

You only do this once.

1. Open <https://fmc.tools/firmware> in Chrome.
2. Connect the watch and choose it in Chrome's Bluetooth window.
3. Choose **Patched firmware** for the **Watch Pro 2**.
4. Read and accept the warning, then start the install.
5. Keep the tab open and in front. Don't refresh it, and leave the watch on the charger next to the Mac.
6. The watch restarts by itself. The screen can stay dark for a while. Don't press anything.

**How to check it worked:** **Settings > About** shows a version ending in **`-fmc`**, and FMC says **patched firmware (stub …)**. Ours got stub 32.

**What happens during this step**

1. The site sends a firmware update over Bluetooth, in the same way as a normal CMF update.
2. In a test by the kit's developers, the watch fetched only the parts that differed: about 1.6 MB of a 57 MB image.
3. The watch checks the update, installs it and restarts.
4. The system now includes the **stub**: a small program that can receive app files over Bluetooth and start the App Loader.

The watch still reports `1.0.0.73` to other programs. The `-fmc` ending on the About page is there so that you can tell.

## 5. Step 2: install App Loader

1. Reconnect the watch on the same FMC page.
2. Install **App Loader** for the **Watch Pro 2**, and wait until it reaches 100%.

**How to check it worked:** press the crown to open the app list. **Custom Apps** is now in it.

The loader is a file in the watch's storage, not a part of the firmware. That's why it can be updated without the risky step.

## 6. Step 3: install Xenoshift and its sounds

Build your own files first ([section 8](#8-making-your-own-version-in-the-studio)). They land in `dist/`. **The order matters.**

| Order | File | Then open **Custom Apps > xenoshift** and wait for |
|---|---|---|
| 1 | `sounds-vN.wp2app` | **SOUNDS SAVED** |
| 2 | `aliens-vN.wp2app` | **ALIENS 1 SAVED** |
| 3 | `aliens2-vN.wp2app` | **ALIENS 2 SAVED** |
| 4 | `aliens3-vN.wp2app` | **ALIENS 3 SAVED** |
| 5 | `shapes-vN.wp2app` | **SHAPES SAVED** |
| 6 | `omnitrix-vN.wp2app` | The default screen |

Files 1 to 4 only exist if you added sounds that need them. With the sample content you install only `shapes` and `omnitrix`.

**For each file**

1. Turn off your phone's Bluetooth and connect the watch on <https://fmc.tools>.
2. In the panel of the connected watch, click **Developer**, then **Pick a file**.
3. Choose the file in the `dist` folder.
4. Click **Install** and wait until it finishes.
5. Open **Custom Apps > xenoshift** on the watch before you install the next file.

All the files show up as "xenoshift", and each replaces the one before it. That's intended: [section 12](#12-why-there-are-several-sound-files) explains why.

**Optional: use it as the watch face.** In **Custom Apps**, long-press **xenoshift** and turn on **Watch face**.

## 7. Using Xenoshift

| Where you are | Do this | What happens |
|---|---|---|
| Default screen | Tap, or press the crown | The aliens open, starting with the first |
| Default screen | Turn the crown | Nothing |
| Default screen | Hold a finger on it for a moment | The menu, a dial of icons with VOLUME on top. While the phone plays something, Music opens first; close it for the menu |
| Aliens | Turn the crown | One alien per turn: up for the next, down for the one before |
| Aliens | Run a finger along the ridges of the metal ring for about half a second | The next alien, always forward. RING RUB in the settings sets how sensitive it is: OFF, LOW, MID or HIGH |
| Aliens | Slide a finger around the edge of the glass (off until you switch on GLASS SLIDE) | Clockwise for the next alien, anticlockwise for the one before, about seven steps for a full circle. A touch on the edge never selects an alien; tap in the middle for that |
| Aliens | Swipe left or right across the middle (off until you switch on GLASS SWIPE) | Left for the next alien, right for the one before |
| Any | Nothing: every 90 minutes a DRINK WATER picture comes by itself, buzzing for a minute and with a sound, also while the app is closed | Tap or press the crown to close it. None between 22:00 and 8:00. WATER in the settings: OFF, 30, 60, 90 or 120 minutes. After a restart of the watch, open the app once |
| Any | Nothing: at 10:00 and 22:00 the MEDS picture comes by itself and buzzes for a minute | Tap it, then TAKEN, or snooze for 10 M, 30 M or 1 H. The crown snoozes for 10 minutes. Without an answer it comes back every 10 minutes for an hour. MEDS in the settings switches it off |
| The menu | Turn the crown, then press it or tap | Turn the crown to choose, press it or tap to open: volume, calls, maps, pulse, steps, stopwatch, timer, light, music (for the phone; the crown changes its volume) and, as the last tool, settings. The X closes it. A running timer goes on when the screen is off or the app is closed |
| Tools menu | Open settings | The settings, another dial of icons: brightness, cooldown, how long an alien stays, water, meds, slam, ring rub, night eyes, vibration, glass slide, glass swipe and exit app. Turn the crown to choose, press it or tap to open, turn it to change the value, press or tap to go back. The X goes back to the tools; 20 seconds without a touch close it. Everything is kept |
| Aliens | Tap | The alien transforms, then its own voice plays |
| Aliens | Press the crown | Back to the default screen |
| Transformed alien | Tap, or press the crown | The cooldown sound plays and the screen blinks red |
| Alien picker | Hit the screen with your palm | Transforms into the alien, like a tap. The palm has to land on the screen, so moving your hand does nothing. Needs an App Loader that shares the motion sensor (the sample motion app in `sdk/sdk/examples/motion-probe` shows whether yours does) |
| Default screen or a transformed alien | Turn the crown one way, back, and one way again, without a long pause | Secretly arms the self-destruct prank (two short buzzes) or switches it off (one long buzz). The screen does not change. When anyone then chooses an alien, it starts at once, without the transformation: a 10-second countdown with a voice and a shrinking red ring, then **JUST KIDDING**. Only a crown press stops it early |
| Transformed alien | Just watch | Every alien has its own buzz. If you add your own GIF animations, they play here and stay inside the ring. From 8 in the evening to 6 in the morning, only the eyes stay after 5 seconds |
| Red screen | Tap, or press the crown | The green ring spreads, back to normal |

**Maps** shows the next turn and a route map from the Vela app on an Android phone. Get it from [its releases page](https://github.com/arunk140/esp32-vela/releases/latest); the normal Vela app can't talk to the watch. On the phone, allow **Nearby devices**, then open **Settings > Nav device**, pick the watch and turn on **Show navigation on the watch**. Turn the crown to zoom, drag to look around, press the crown to leave. iPhones are not supported. The way the phone and the watch talk comes from Vela Nav by arunk140 (MIT licence); see `app/src/maps.rs`.

Without a tap, a transformed alien stays for the time set in the Studio, 10 seconds by default. The red screen lasts 20 seconds and then turns green by itself.

**Opened as an app or used as the watch face?**

| | Opened from Custom Apps | Used as the watch face |
|---|---|---|
| **Crown press** | Goes to Xenoshift | Opens the watch's app list, so tap to open the aliens |
| **Leaving** | Only with **Settings > EXIT APP**. The back swipe and two quick crown presses do nothing. Leave it this way before installing an update | Not available |
| **Swipe down for the watch's menu** | No | Yes, according to the firmware notes |
| **Xenoshift's always-on screen** | No | Yes, if always-on display is turned on in the watch's settings |

### The screen stays on

While Xenoshift is open, the screen never turns off, so the always-on screen does not appear. After 20 seconds without a touch the clock dims to half; a touch, the crown or a message brings it back. The first tap or press only lights it up; the next one opens the aliens. This uses much more battery. Switch it off under **Settings > SCREEN ON**.

### Calls

The menu's CALLS opens CONTACTS, RECENT and DIALER. All three are Xenoshift's own screens and use the watch's own lists (up to 30 contacts and the last 20 calls). Turn the crown to choose a name and tap the green one. The dialer is round: the digits are around the edge, CALL is in the center and the X at the bottom deletes a digit; hold 0 for a +. Nothing is called before you tap CALL on the next screen. Nothing else is needed: Xenoshift then shows the call.

- **During a call:** the name or number, CALLING until the other person answers, then the running time. The left button mutes the microphone (red: muted), the right one makes the call louder and starts again at quiet after the loudest, and the large red one hangs up. The crown changes the volume too, and the ring shows it. The watch's own call screen may flash for a moment before.
- **An incoming call:** it still rings on the watch's own screen, where you answer or reject it. Once you have answered, Xenoshift's call screen takes over.
- **The watch's own call screen:** a crown press brings it back for the rest of that call, without ending the call. It also comes back by itself when a second person calls.
- **After the call:** Xenoshift is back on the clock. Reminders and messages that came during the call show then.

### The charging screen

On the charger, the watch's own charging pop-up is closed and an Omnitrix one opens on the clock screen: the percent, the time and a ring that keeps filling up. Glowing energy stands in the diamond as high as the battery is full, with waves, bubbles and lightning around it. It is red at 15 percent or less and says FULL at the end. A tap or a crown press goes to the clock; after 20 seconds without a touch the charging screen comes back. It dims like the clock, and closes when the watch leaves the charger. The original may flash for a moment.

### Phone messages and song names

- **Messages:** when the phone sends one while Xenoshift is open, the watch's plain pop-up is closed and an Omnitrix-style one opens on the clock screen with the app, sender and text. Tap for the next page or to close it; a crown press closes it too. It goes away after 15 seconds. In do not disturb it opens without a buzz. The original may flash for a moment, because an app cannot stop it from opening. If another screen of the watch is in front, the original comes back after about a second.
- **While you are busy:** in an alien, a tool, the menu, Settings or the volume screen, a message waits and shows when you are back on the clock. If several came, only the newest shows.
- **Switch them off:** **Settings > MESSAGES**. Then no message shows while Xenoshift is open, neither ours nor the original; read them on the phone.
- **Music on a hold:** while the phone plays something, holding the clock opens Music first. Press the crown or tap the X for the menu, or keep holding for 2 seconds.
- **Song names:** the Music tool shows the title and artist of what plays on the phone. Long names slide.
- Only English letters, numbers and common punctuation can be drawn. A name or message mostly in another script shows as **PLAYING** or **NEW MESSAGE**.
- Messages are only shown, never saved or sent anywhere by Xenoshift. The memory addresses used belong to watch firmware 1.0.0.73.

## 8. Making your own version in the Studio

The Studio is a page that runs only on your Mac. Start it with:

```bash
./studio.sh
```

Then open <http://localhost:4173>.

| Section | What you add |
|---|---|
| **Slate** | The empty background the aliens slide over |
| **Faces** | The default screen and up to 10 aliens. Pictures with a see-through background work best |
| **Opening animation** | A GIF or a set of pictures |
| **When you select an alien** | The color and the picture after a tap |
| **Sounds** | Changing alien, transformation, cooldown and ready |
| **Alien sounds from YouTube** | One link, plus a start and end time for each alien |
| **How long an alien stays**, **Always-on screen**, **Red ending** | Behavior |

**Alien voices from YouTube**

1. Paste the video link.
2. Type the start and end time next to each alien, such as `1:44` and `1:47`.
3. Click **Get all sounds**, then **Play** to check.

Each voice can be up to 10 seconds, and all of them together up to 42 seconds. Only use videos whose sound you're allowed to use, especially if you share the result.

**Then**

1. **Try in simulator** opens a watch on your Mac, with crown buttons and sound.
2. **Build watch file** makes the install files.
3. The numbered download buttons at the bottom give you the files in the right order.

## 9. What happens when you press Build

```text
your pictures, sounds and times
        │  1. shrink and compress           studio/index.html, studio/codec.mjs
        ▼
studio/project.json
        │  2. check, and turn into code     studio/emit.mjs
        ▼
app/src/sprites.rs + app/src/clips.rs       soundpack/*.bin (long sounds)
        │  3. run the tests                        │
        │  4. compile for the watch's chip         │  compile a small "saver" app
        ▼                                          ▼
   machine code                               machine code + sounds
        │  5. pack                                 │  pack
        ▼                                          ▼
dist/omnitrix-vN.wp2app        dist/sounds-vN, aliens-vN, aliens2-vN .wp2app
```

1. **Shrink.** The Studio picks picture sizes that fit. If a build is still too big, it shrinks the pictures and tries again.
2. **Turn into code.** Pictures and short sounds become lists of numbers inside Rust source files.
3. **Test.** If one of the app's automatic tests fails, no file is made.
4. **Compile.** The Rust compiler translates the code for the watch's ARM Cortex-M chip (`thumbv7em-none-eabi`).
5. **Pack.** A tool adds a header, checksums and a table of addresses. The result is a `.wp2app` file.

A sounds file is rebuilt only when its sounds changed. That's why its version can be lower than the app's.

## 10. Inside a .wp2app file

It's one file with three parts. For `omnitrix-v113.wp2app`:

```text
┌───────────────────────────┐ byte 0
│ Header, 64 bytes          │ who I am and how big I am
├───────────────────────────┤ byte 64
│ Image, 130,464 bytes      │ icon, code, pictures, short sounds, working memory
├───────────────────────────┤ byte 130,528
│ Relocation table          │ 270 entries of 4 bytes = 1,080 bytes
└───────────────────────────┘ byte 131,608
```

**The header**

| Offset | Size | Content | In v113 |
|---|---|---|---|
| `0x00` | 4 | The letters `WP2A`: "I am a watch app" | `WP2A` |
| `0x04` | 2 | Version of the app interface (ABI) | 1 |
| `0x06` | 1 | Kind: 0 = app, 1 = loader | 0 |
| `0x07` | 1 | Smaller version step of the interface | 3 |
| `0x08` | 24 | Name | `xenoshift` |
| `0x20` | 4 | Version | 113 |
| `0x24` | 4 | Size of the image | 130,464 |
| `0x28` | 4 | Where the program starts in the image | 27,672 |
| `0x2C` | 4 | Number of relocations | 270 |
| `0x30` | 4 | Checksum of the image and the table | |
| `0x34` | 4 | Checksum of the header | |
| `0x38` | 8 | Reserved, zero for apps | 0 |

Numbers are stored with the lowest byte first (little-endian).

**The image**

- **The icon** comes first: 96 × 96 pixels, 27,664 bytes with its small header.
- **A short record** says the app may be used as a watch face.
- **The code and the data** follow: pictures, animation and short sounds.
- **Working memory** is included too, filled with zeros.

**The limit is 128 KB (131,072 bytes) for the image.** App Loader and the packing tool both use that limit, so it can't be raised from inside the app.

**What is the relocation table for?** The app is built as if it started at address 0, but the watch puts it wherever there's free memory. The table lists every place that holds an address, so the loader can correct them all.

**What are the checksums for?** They're CRC32 values, calculated from the bytes. If anything was damaged on the way, the value no longer matches and the file is refused. They detect damage. They don't prove who made the file, so install only files you trust.

## 11. What the watch does with the file

**Installing**

```text
Chrome on the Mac  ──Bluetooth──►  stub in the watch  ──►  storage
  BEGIN  size and checksum           opens a temporary file
  DATA   small pieces, up to 128 B   writes each piece
  END    finished                    checks it, then makes it the real file
```

- Apps are kept in **slots**, as files in `/NAND:/wp2apps/`. With this firmware, the Watch Pro 2 has 24 slots.
- An app with **the same name** goes into the same slot. It's an update, and its saved data stays.
- An app with **another name** gets a free slot.

**Starting**

1. You tap the app in **Custom Apps**.
2. The loader reads the header and checks it.
3. It takes a block of memory of the right size and copies the image into it.
4. It checks the checksum and corrects the addresses from the relocation table.
5. It starts the program in its own low-priority thread, so Bluetooth and the normal system go first.

**While it runs**

The app can't reach the hardware directly through the kit. It uses a list of functions the loader provides, called the **API**:

| The app asks for | Used for |
|---|---|
| Pixels on the screen | All pictures and animation |
| Events | Touch, crown turn, crown press, pause and resume |
| Speaker | Sound, a little at a time |
| Motor | Vibration |
| Time, battery, steps | The default screen |
| Save, and files | Volume, brightness and the long sounds |

If an app crashes, the loader normally ends it, shows **Crashed**, and the watch carries on.

## 12. Why there are several sound files

One app can only hold 128 KB, and Xenoshift alone fills that. But the watch's storage is much bigger, and an app may keep its own files there.

So a sounds file is really a **small helper app**:

1. It carries the name "xenoshift", so the watch treats it as the same app.
2. It has the sounds inside it. When you open it, it copies them to storage in small pieces.
3. It reads everything back and compares it. Only then does it write a small ID file and show **SAVED**.
4. You install the next file over it. The name is the same, so the watch **keeps the stored sounds**.

| Install file | Creates in the watch's storage |
|---|---|
| `sounds` | `sounds.bin` and `sounds.id` |
| `aliens` | `aliens.bin` and `aliens.id` |
| `aliens2` | `aliens2.bin` and `aliens2.id` |
| `aliens3` (alien voices that did not fit, and the self-destruct voices) | `aliens3.bin` and `aliens3.id` |
| `shapes` (the transformation sound, the aliens' black shapes, the menu's icons and the reminders' pictures) | `extra.bin` and `extra.id` |

**How do the right files find each other?** Each ID is calculated from the sounds. Xenoshift knows the IDs it was built with. If one is missing or different, it shows **NO SOUNDS** and names the file.

**While playing,** Xenoshift reads 1 KB at a time, which is 0.128 seconds of sound. It never needs the whole sound in memory.

Measured on this watch:

| Test | Time |
|---|---|
| Write 192 KB | 2.3 seconds |
| Read 192 KB | 1.6 seconds |
| Draw the full screen | 21 milliseconds |

**Deleting xenoshift from the watch also deletes these stored sounds.**

## 13. How pictures, animation and sound work

**Pictures**

- The screen is 466 × 466 pixels. A full picture would need 434,312 bytes, more than three times the size of a whole app.
- So a picture is reduced to at most 16 colors and stored as runs, such as "12 black, 5 green". This is called run-length encoding.
- It's stored smaller and enlarged while drawing.
- Simple shapes, such as the default screen, are stored as **outlines**. These take little space and stay sharp.

**Animation**

- The app draws a few rows at a time in memory and sends them to the screen, about 30 times a second at most.
- Where possible, only the rows that change are drawn, because that's faster.
- Animations follow the clock. If the watch is slow, it skips a frame instead of slowing down.

**Sound**

- Sounds are 16,000 samples a second, in mono.
- They're compressed with **IMA ADPCM**: 4 bits for each sample instead of 16, so a quarter of the size.
- One second takes 8,000 bytes. One alien file holds 112,000 bytes, which is 14 seconds.
- A few sounds are stored at half the sample rate to save space, so they sound a little duller.
- The watch's speaker can hardly play deep bass, so everything sounds thinner than on a Mac.

**Saved settings**

Your volume and brightness are kept in a small save file. They survive updates.

## 14. Updating, removing and going back to normal

| You want to | Do this |
|---|---|
| **Update Xenoshift** | Install the new `omnitrix` file over the old one. The firmware isn't touched |
| **Change alien voices** | Build, install the changed `aliens` files, open each one until it says **SAVED**, then install `omnitrix` |
| **Use an older version** | Older files are in `dist/old`. An older app may also need its older sounds files |
| **Get the normal watch face back** | In **Custom Apps**, long-press **xenoshift** and turn **Watch face** off |
| **Remove Xenoshift** | Remove it on the FMC site. Its stored sounds go too |
| **Go back to the stock firmware** | FMC offers the stock `1.0.0.73`. This is another firmware install with the same risks, and we haven't tried it. Turn off Xenoshift as the watch face and switch to a built-in one first |

**Be careful with official updates.** A CMF update would replace the patched firmware, and custom apps would probably stop working. This project hasn't tested one.

## 15. When something goes wrong

| Problem | Try this |
|---|---|
| **Chrome can't find the watch** | Turn off your phone's Bluetooth. Turn the Mac's Bluetooth off and on |
| **It still can't find it** | Forget the watch in the Mac's Bluetooth settings, quit Chrome completely and restart the watch |
| **NO SOUNDS** | Install the file it names, open it until it says **SAVED**, then install `omnitrix` again |
| **NOT SAVED** | Tap to try again. If it keeps failing, storage may be full, so remove apps you don't use |
| **NO ALIENS** | Install the shapes file, wait for **SHAPES SAVED**, then install `omnitrix` again |
| **MAPS stays on WAITING FOR YOUR PHONE** | Allow **Nearby devices** for the Vela app, turn on **Show navigation on the watch** in it, and close the FMC page in Chrome |
| **An old sound still plays** | Check the version FMC showed. The newest `omnitrix` file must be installed last |
| **Too big for the watch** | Remove an alien or use shorter sounds |
| **A YouTube sound won't load** | Check that the video is public and not live. If all videos fail, update the tool with the command below |
| **The app shows Crashed or Error** | Open it again. If it repeats, install the previous version |
| **The watch asks you to connect and upgrade again** | It's probably in recovery mode. Keep it on the charger, and get help before you try anything else |
| **The screen stays black for over 10 minutes after a firmware install** | Leave it on the charger and ask the FMC community |

Update the YouTube tool:

```bash
studio/.venv/bin/pip install -U yt-dlp yt-dlp-ejs
```

## 16. Folder map

| Path | What it is |
|---|---|
| `setup.sh` | Prepares a fresh copy. The other scripts run it by themselves |
| `studio.sh`, `studio/` | The Studio page and its small server |
| `studio/project.json` | Your pictures, sounds and settings, made by the Studio. Git ignores it. **Back it up yourself** |
| `studio/*.py` | Turn GIFs into the small animations the watch can play |
| `app/src/main.rs` | The main loop: events, drawing and sound |
| `app/src/logic.rs` | The rules: what a tap, turn or press does |
| `app/src/view.rs` | Drawing the face and the picker |
| `app/src/alive.rs`, `chill.rs`, `echo.rs`, `jet.rs`, `storm.rs` | The aliens' animations |
| `app/src/slam.rs`, `boom.rs` | The slam and the self-destruct prank |
| `app/src/dial.rs`, `disk.rs`, `tools.rs`, `settings.rs` | The menu, its tools and the settings |
| `app/src/maps.rs`, `pin.rs` | The maps |
| `app/src/phone.rs`, `calls.rs` | Messages, song names and calls |
| `app/src/water.rs`, `power.rs` | The reminders and the charging screen |
| `app/src/sound.rs` | Sound decoding and the built-in sounds |
| `app/src/sprites.rs`, `clips.rs` | Made by the Studio. Git ignores them |
| `studio/sample.json` | The sample creatures a fresh copy starts with |
| `studio/reminders.py` | Draws the pictures of the two reminders |
| `tools/` | A pretend phone, so the maps work in the simulator |
| `soundpack/` | The helper app that saves sounds on the watch |
| `sdk/` | The watch app kit, with its simulator and documents |
| `dist/` | Your builds. Git ignores them |
| `build.sh`, `build-sounds.sh` | Build without the Studio page |
| `simulate.sh` | Opens the simulator |

## 17. Word list and links

| Word | Meaning |
|---|---|
| **Firmware** | The system software of the watch |
| **Patched** | Changed by someone other than the maker |
| **Stub** | The small addition in the firmware that receives and starts things |
| **Loader** | The program that runs custom apps |
| **Slot** | A place for one app |
| **API / ABI** | The list of functions an app may call, and its exact technical form |
| **Relocation** | Correcting addresses after the app has been put in memory |
| **CRC32** | A checksum that detects damaged data |
| **NAND** | The watch's storage |
| **Brick** | A device that no longer starts |

- FMC site: <https://fmc.tools>
- FMC firmware page: <https://fmc.tools/firmware>
- The watch app kit: <https://github.com/fmctools/cmf-watch-sdk>
- Writing apps, in this folder: [sdk/docs/app-guide.md](sdk/docs/app-guide.md)
- How the firmware is built: [sdk/docs/ota.md](sdk/docs/ota.md)
- About the watch's speaker: [sdk/docs/speaker-tuning.md](sdk/docs/speaker-tuning.md)
