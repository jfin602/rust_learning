# Meteor Dodge assets

Original minimalist neon arcade artwork and sounds for the 960×540 Meteor Dodge benchmark. These files are assets only; they contain no gameplay logic.

| File | Format and dimensions | Intended use |
| --- | --- | --- |
| `sprites/player.png` | 64×64 RGBA PNG | Upward-facing cyan player ship with transparent margins |
| `sprites/meteor_small.png` | 48×48 RGBA PNG | Small red-orange hazard |
| `sprites/meteor_medium.png` | 64×64 RGBA PNG | Medium red-orange hazard with distinct facets and craters |
| `sprites/meteor_large.png` | 96×96 RGBA PNG | Large red-orange hazard with distinct silhouette and details |
| `sprites/background.png` | 960×540 opaque RGB PNG | Dark navy, sparse-star playfield backdrop |
| `audio/collision.wav` | Mono 16-bit PCM WAV, 44,100 Hz, 0.34 s | Low impact cue |
| `audio/restart.wav` | Mono 16-bit PCM WAV, 44,100 Hz, 0.26 s | Ascending restart cue |

Sprites are sized for native display at 960×540; use nearest or linear filtering according to the desired in-game treatment. The WAV files are mastered below full scale to leave mixing headroom.
