# Billy's version of RofLoxBox

My own features on top of roflox's RofLoxBox. His updates come in from
`upstream/main`; my version lives on the `cosmo-remix` branch. Features I'd like
him to take each get their own branch off `main` and a pull request.

## Version numbers

The window says **RB Cosmo Remix 0.1 (RofLoxBox 0.43.0)**:

- **0.1 = my version.** Only changes when I say so: 0.2, 0.3, … It stays
  below 1.0 until RofLoxBox is 1.0. It's in `packaging/cosmo-remix/VERSION`.
- **0.43.0 = roflox's version** my copy is built on (his latest release I
  have). It goes up by itself when his updates are pulled in.
- Only Cosmo Remix builds show this (`scripts/build-cosmo-remix.sh`, and
  the downloads). Its update check looks at my releases, not roflox's.
- **Every time something goes to GitHub** (decided Dec 12): raise the
  version, write "What's new" in `packaging/cosmo-remix/RELEASE_NOTES.md`, add
  it to "What this fork adds" in the README, push, run the release workflow,
  check the draft, publish.
- **New download release:** raise `packaging/cosmo-remix/VERSION`, push, then
  GitHub → Actions → Cosmo Remix release → Run workflow. It makes a draft;
  check it, then press Publish.

## Version 1

- [ ] **Auto cue rules** (branch `auto-cue-rules`). Rules that set hot cues
      and memory cues from a track's sections. Built and working in the test
      app; **PR open: roflox/RofLoxBox#1 (one commit, with Suggest rules
      in it).**
      - My rules = **Example rules**: B/C 16 bars before the 1st/2nd drop,
        D on the 1st drop; memory cues on every drop, every 16 bars around
        it (32 inside), and 16 bars before the last drop ends.
      - Re-cue (hot / memory / both), "Also memory cues set by hand" for my
        old unnamed cues, Undo after Set auto cues / Re-cue.
      - Memory rule modelled on my library (Dec 10): 78% of gaps 16 bars;
        my end cue is usually 16 bars before the last drop ends; long songs
        hit the 10-cue limit two-thirds of the way in.
      - Shipped defaults are empty: my rules stay in my settings.

- [x] **Slim decks** (branch `slim-decks`, Dec 11). View → **Deck size**: Normal
      (as before), **Slim**, **Super slim**. Only changes how the decks and
      mixer are drawn; saved layouts are untouched. Made for more library room.
      - Deck: overview, one line of title + numbers, hot cues (Slim: a
        rekordbox-style A-H list; Super slim: chips), CUE/play, a small BPM
        ring by the mixer (right-click: range, -/+, RESET), toggles on one line.
      - Mixer: one thin column of 4 labelled knobs + fader per channel, the
        FILT knob under the fader next to CUE, small master/phones knobs
        (no master meters). Normal mixer unchanged.
      - No scrollbar on a slim deck. Not in slim: loop/sampler/Pad FX pads
        (switch back to Normal for them).
      - Open: right deck can clip on a narrow window; Super slim mixer is
        taller than its decks; dead space elsewhere (see Later).
      - Test the speed with a release build; a debug build feels laggy.

- [x] **Stream output** (branch `stream-hooks`, Dec 12, not pushed). Preferences →
      Streaming: one output folder (off until chosen) with now-playing .txt/.json,
      Marker times (flags.json), a per-deck Hide button ("ID – ID"), and a mappable
      Marker action. Plain files any app can read. (0.3)

## Later (ideas, not started)

- ✅ Built Dec 12 (on; can be unticked). **Grey out what has played**
  in the whole-track strip and its sections, with a thicker line where you are
  (a tester's idea): Preferences → Waveforms.

- **Songs redline that don't in rekordbox** (a tester, Dec 12): the channel
  meter goes from 2-3 bars to red with one small step up of a knob. Compare the
  same song at the same knob positions in both apps before changing anything.

- **Fine-tune the jog nudging** (Billy, Dec 12): how strongly the jog bends the
  tempo, and how fast it starts and stops. Tune by feel on a real controller,
  now that the jog lag is found (the lights, fixed and confirmed on a Windows laptop Dec 12: 340 ms
  down to under 0.5; the branch `jog-timing-test` can be deleted). Already there: Preferences →
  Jog → Pitch bend sensitivity.

- ✅ Done Dec 12 (not pushed yet). **Scroll wheel on the faders** (Billy): hover a channel fader (and
  maybe the crossfader) and use the mouse scroll wheel to move it.

- **Bigger slim mixer** (Billy, Dec 12, after trying the test copy): in 4-deck
  slim the mixer leaves dead space under the crossfader. Let it grow to fill
  the height (taller faders, bigger knobs) instead of fixed small sizes.

- ✅ Done Dec 12. **One branch only**: all work and builds come from
  `cosmo-remix`; private things live in the other app and read plain files from
  this one. The old side branches are deleted.
- **More stream hooks** (ideas): a webhook or OSC message on track change; a
  now-playing HTML page for browser sources. Only if a plain file isn't enough.

- ✅ Done Dec 12 (not pushed yet). **Slim decks in 4-deck mode need tightening** (Billy, screenshot).
  Now: stacked decks are about half as tall (smaller overview and tempo ring,
  one row of cue chips), the library leaves room for all four. Not yet tried on a real controller.
  Each slim deck keeps its full width and a tall empty strip above the title;
  hot cues A-H sit in two far-apart columns; the jog ring and CUE/play float
  far from the rest; the mixer in the middle is wide with gaps. Make 4-deck
  slim use the space: shorter rows, cues closer to the jog, narrower decks.

- **One-click update on Linux** (Mac and Windows have it from 0.2; the
  Windows one is untested on a real PC). Linux still opens the download page.
- **Dead space in the UI** (Billy, Dec 11): his main problem with the UI. Next focus after the slim modes: go through every panel and remove or fill empty areas.
- **UI choice: "RB-style" or "Cosmo Remix" layout** (idea Dec 11). A setting to
  pick the original rekordbox-like UI or a new Cosmo Remix UI. Mockups A/B/C
  are in `docs/mockups/ui-options.html` (library 55%+ of the window).
  Plus a better zoomed waveform (3 smooth layers low/mid/high, beat ticks,
  bar numbers). Next step: pick a layout, test the waveform on my real tracks.

- ✅ Done Dec 11 (… menu, or right-click a playlist). **"Suggest rules from my cues"** (idea Dec 11): a button in Auto cues that
  looks at how my library is already cued (hot cues per pad, memory cue
  spacing) against each track's sections, and offers the best-matching rules
  with how often each fits ("B: 16 bars before the 1st drop, 62% of your
  songs"). One click to use them. Same as what we did by hand on Dec 10,
  built in. Good second PR for roflox.
- **Toggle: name auto memory cues or not** (idea Dec 10). Names like
  "Drop", "Drop +16" are how re-cue tells auto cues from hand-set ones, so
  with names off it would need another marker (or always use "Also memory
  cues set by hand"). Could go in the auto cue PR or a follow-up.
- ✅ Done Dec 11, as "RB Cosmo Remix". **Rename my version** (window title, app name).
  Only on `cosmo-remix`, never in the feature branches sent to roflox.

- **Fold in dj-library-tool** (the pruning app in
  `../dj-library-tool`)? Keep them separate apps for now; maybe merge
  down the line once both settle.
- **Streaming mixes from the app** with minimal setup. Check first whether
  it's needed: OBS (or Twitch's own tools) already streams any app's audio,
  and RofLoxBox already records mixes. Only build it if that setup is a
  real pain.

## Lessons

- **Dec 10: auto cues ran over my whole library.** The "by itself" switch
  hooked into the analysis step, and roflox's update uses that same step to
  sweep every track for sections once a session. 12,517 cues landed on
  1,626 tracks (only in RofLoxBox's cache; rekordbox untouched) and were
  removed again by their names. Since then: by itself only on new, uncued
  tracks; a cue backup before any change to several tracks.
  **Rule: anything that changes cues on its own must be tried on a copy of
  my real library first, and check every path that can trigger it.**
