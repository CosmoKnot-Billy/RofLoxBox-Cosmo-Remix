A fork of [RofLoxBox](https://github.com/roflox/RofLoxBox) by roflox, who made
most of this program. [What this fork adds](https://github.com/CosmoKnot-Billy/RofLoxBox-Cosmo-Remix#what-this-fork-adds):
Auto cues and auto cue rule suggestions.

## What's new in 0.3

- **Less controller lag:** touching the jog wheel or pressing a button could
  freeze the app for a third of a second on Windows, because it waited while
  every light on the controller was updated. The lights now update on the side. Checked on a Windows laptop.
- **See where you are in the track:** in the strip that shows the whole track,
  what has played turns grey, its sections too, with a thicker line where you
  are. Turn it off in Preferences → Waveforms.
- **What's new guide:** after an update the app shows what changed, once. See
  it again under **Tours**.
- **Updates page:** Preferences → Updates checks for and installs new versions.
- **Set report:** when you save a recording, a text file is written next to
  it. It says which track was playing when, counted from the start of the
  recording, with a "heard at" line every minute and guessed drop times. So
  you can find moments in a long set fast, by hand or with an editing tool.
- **Stream output:** Preferences → Streaming. Pick a folder and the app keeps
  `now-playing.txt` and `now-playing.json` (what the audience hears) and
  `flags.json` (Marker times while recording) up to date there, for OBS or any
  other app. Off until you choose a folder. Why: so any stream tool can read
  what you're playing, with no plug-in. A **Hide** button per deck (turn it on
  in the same tab) shows "ID – ID" for tracks you don't want named, and
  **Marker** can be mapped to a controller pad.
- **Slim decks in 4-deck mode:** the stacked decks are about half as tall and
  the mixer grows to fill the height, so the library gets the room. The mixer
  also stays in place now: it slid sideways as a deck's numbers changed.
- **Scroll wheel on the faders:** hover a channel fader or the crossfader and
  scroll (sensitivity in Preferences → Mixer).
- **Sharper library previews:** as fine as the decks' waveforms.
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
