# RB Cosmo Remix: how to work in this repo

Billy's fork of roflox's RofLoxBox (a Rust DJ app). Billy is a beginner with
git: explain in plain words, one new term at a time.

## Branches
- `main` = roflox's copy (comes from `upstream`). Never work on it.
- `cosmo-remix` = Billy's version, public on GitHub. Work happens here.
- **One line of work** (Dec 12): everything, including Billy's own app, is built
  from `cosmo-remix`. The old private `stream` branch is gone: never recreate
  it or merge into it. Features for other apps are plain files and settings here.
- A feature roflox might take gets its own branch off `main`, with none of
  Billy's stuff in it, and a PR.
- Commit before switching branches. Never push or merge unless Billy says so.
- GitHub (`gh`) always targets Billy's fork, `CosmoKnot-Billy/RofLoxBox-Cosmo-Remix`, never
  roflox's. Pass `--repo CosmoKnot-Billy/RofLoxBox-Cosmo-Remix` if the default ever looks wrong.

## Keep roflox's updates easy to merge
- New features go in NEW files. In roflox's big files (`app.rs`,
  `mix_editor.rs`, `session.rs`, `deck.rs`) change as little as possible, so
  his updates don't clash.
- Shipped defaults stay empty or neutral: Billy's own settings live in his
  settings, not in the code.
- Public repo: nothing private in it (no personal paths, no unreleased
  projects).

## Rust rules (inherited from roflox, keep them)
- No `.unwrap()` outside tests (clippy denies it): handle the error, or
  `.expect("why it can't fail")`.
- Code is GPL-3.0. No accounts, telemetry or ads. No assets copied out of
  rekordbox.
- Run `cargo fmt` and `cargo clippy` before a commit.
- Saving into rekordbox's `master.db` stays off by default.

## Versions
Window title: **RB Cosmo Remix <ours> (RofLoxBox <roflox's>)**. Ours is in
`packaging/cosmo-remix/VERSION` and changes only when Billy says so.
roflox's number comes from `scripts/version.sh` and rises by itself.

## Push vs release (Billy decides when to release)
- **Push** (anytime): code to `cosmo-remix`, a README line tagged
  "(next release)", one line under "Unreleased" in `BILLY-PLAN.md`.
- **Release** (weekly or per big feature): list what was pushed, raise
  `VERSION`, write "What's new" with the WHY in
  `packaging/cosmo-remix/RELEASE_NOTES.md` and the in-app guide
  `crates/app/tours/whats-new.toml` (a test checks its version), drop the "(next release)" tags,
  push, run the "Cosmo Remix release" workflow (makes a DRAFT). Billy checks
  and presses Publish himself.
- **Every feature or fix:** its own commit, and a line in `COSMO-CHANGES.md`
  (what, why, commit, offered to roflox?), so a PR can be made from it.
- Never install over Billy's running app until he says.

## How we work
- New ideas go on the "Later" list in `BILLY-PLAN.md`, not into current work.
- Show how things LOOK (preview image) before building UI; wording can just go in.
- Measure before fixing: find the real cause with numbers first.
- Any terminal or UI update must not flicker: overwrite in place, never
  clear and redraw everything.
- Before building something, check whether an existing tool already does it.
- Short answers. Anything Billy must act on stays on screen.
