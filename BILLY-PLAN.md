# Billy's version of RofLoxBox

My own features on top of roflox's RofLoxBox. His updates come in from
`upstream/main`; my version lives on the `billy` branch. Features I'd like
him to take each get their own branch off `main` and a pull request.

## Version 1

- [ ] **Auto cue rules** (branch `auto-cue-rules`). Rules that set hot cues
      and memory cues from a track's sections. Built and working in the test
      app; **PR drafted in `PR-DRAFT.md`, not pushed: push only when I'm
      fully happy with it.**
      - My rules = **Example rules**: B/C 16 bars before the 1st/2nd drop,
        D on the 1st drop; memory cues on every drop, every 16 bars around
        it (32 inside), and 16 bars before the last drop ends.
      - Re-cue (hot / memory / both), "Also memory cues set by hand" for my
        old unnamed cues, Undo after Set auto cues / Re-cue.
      - Memory rule modelled on my library (Dec 10): 78% of gaps 16 bars;
        my end cue is usually 16 bars before the last drop ends; long songs
        hit the 10-cue limit two-thirds of the way in.
      - Shipped defaults are empty: my rules stay in my settings.

## Later (ideas, not started)

- **Toggle: name auto memory cues or not** (idea Dec 10). Names like
  "Drop", "Drop +16" are how re-cue tells auto cues from hand-set ones, so
  with names off it would need another marker (or always use "Also memory
  cues set by hand"). Could go in the auto cue PR or a follow-up.
- **Rename my version "RofLoxBox Cosmo Remix"** (window title, app name).
  Only on `billy`, never in the feature branches sent to roflox.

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
