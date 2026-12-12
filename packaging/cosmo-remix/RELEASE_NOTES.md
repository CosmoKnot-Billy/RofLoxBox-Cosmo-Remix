A fork of [RofLoxBox](https://github.com/roflox/RofLoxBox) by roflox, who made
most of this program. [What this fork adds](https://github.com/CosmoKnot-Billy/RofLoxBox-Cosmo-Remix#what-this-fork-adds):
Auto cues and auto cue rule suggestions.

## What's new in 0.3

- **Set report:** when you save a recording, a text file is written next to
  it. It says which track was playing when, counted from the start of the
  recording, with a "heard at" line every minute and guessed drop times. So
  you can find moments in a long set fast, by hand or with an editing tool.
- **Update and restart:** on Mac and Windows it is still being tested. If it
  doesn't work for you, see "What's new in 0.2" below.

## What's new in 0.2

- **Slim and Super slim decks (the main thing in this release):** View →
  **Deck size**. Slim and Super slim draw the decks and mixer smaller, so the
  library gets more room. Normal is as before, and your saved layouts are
  untouched. Not in the slim decks: the loop, sampler and Pad FX pads (switch
  back to Normal for those).
- **Update and restart (being tested):** one click in the top bar installs the
  next version, on Mac and Windows. It is new and **still being tested**, the
  Windows one on no real PC yet. **If it doesn't work**, the app copies
  `update-log.txt` to your Desktop: please
  [open an issue](https://github.com/CosmoKnot-Billy/RofLoxBox-Cosmo-Remix/issues/new)
  and attach that file. You can always download the new version by hand.

**Back up your rekordbox library first** (rekordbox: File → Library → Backup
Library). The app can change it.

## Updating

From 0.2 on, **Update and restart** in the top bar installs the next version
for you (Mac and Windows; Linux opens the download page), as described above.
Coming from 0.1, download this one by hand once.

## Which file

- **Mac** (Apple Silicon or Intel, macOS 11+): `macos.dmg`
- **Windows** 10/11: `windows-x64-setup.exe`
- **Linux** (64-bit): `linux-x86_64.AppImage`

Windows and Linux builds are **untested**.

## The first time you open it

The app isn't signed with a paid certificate, so your computer warns you.

- **Mac:** open it once, then System Settings → Privacy & Security → **Open Anyway**.
- **Windows:** **More info** → **Run anyway**.
- **Linux:** make the file executable (`chmod +x`), then run it.

It installs next to the official RofLoxBox and shares its library: don't run
both at the same time.
