# Everything Cosmo Remix changed

One line per feature or fix, newest first. "Commits" are the save points it is
made of, so each can be sent to RofLoxBox as its own pull request (PR).

**PR:** 🟢 sent · ⚪ could be sent · — only makes sense in Cosmo Remix

## 0.3

| What | Why | Commits | PR |
|---|---|---|---|
| Less controller lag | Every jog touch and button press resent 169 lights while the screen waited: about a third of a second on Windows (confirmed fixed on a Windows laptop) | 79567be | ⚪ a good first one: small, and fixes a real problem |
| Grey out what has played | The line showing where you are was hard to find in the whole-track strip | 99e6605 | ⚪ |
| Slim decks: mixer stays in place | It slid left and right as the numbers changed | a93b8be | ⚪ needs Slim decks |
| What's new guide, Updates page | See what changed after an update | 698fcfb | — |
| Stream output | Files with the current track and marker times, for OBS and other apps | 68a99b2 | ⚪ |
| Scroll wheel on the faders | Quicker than dragging | 4c3c3f3, 6e185e8, 72d11b2 | ⚪ |
| Slim decks with 4 decks | Leaves room for the library | 51622f9, 077c29a, aea5b62, e1e272d | ⚪ needs Slim decks |
| Sharper library previews | As fine as the decks' waveforms | 29ffeb8 | ⚪ |
| Set report | A text file next to a recording: which track played when | 68a178a, b7e9c25 | ⚪ |

## 0.2

| What | Why | Commits | PR |
|---|---|---|---|
| Slim and Super slim decks | Smaller decks, more library | 7641294 | ⚪ |
| Update and restart | One click to install the next version, Mac and Windows | cf6e695, ceb4115 | — |

## 0.1

| What | Why | Commits | PR |
|---|---|---|---|
| Auto cues by your own rules | Hot and memory cues set from a track's sections | bb2dfb1, 0fca82c, b4b80ac | 🟢 [roflox/RofLoxBox#1](https://github.com/roflox/RofLoxBox/pull/1), open |
| Suggest rules from my cues | Learns the rules from tracks already cued | c170dd0, 9979726, f76f82e | 🟢 in the same PR |
| Its own app | Own name, icon, version and downloads, next to the official one | 79d6ecc, b9c5df0, 2246b5f, 1c40377 | — |
