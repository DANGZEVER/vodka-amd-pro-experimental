# VODKA AMD Pro — Experimental Windows Release

This Windows x64 release focuses on AMD Radeon graphics. It includes the
runtime and launcher, AMD translator diagnostics, and starter settings for the
RX 6800, RX 6800 XT, RX 7800 XT, and RX 7900 XTX.

## Release files

- `vodka-win64.zip` — portable Windows package
- `VODKA-Setup.exe` — Windows installer
- `SHA256SUMS.txt` — SHA-256 checksums for both packages

GitHub provides a source-code archive for the release tag.

## RX 6800 starter profile

Import `rx6800-i5-9400f.json` in the launcher's Profiles screen for the
included RX 6800 settings template. The profile selects 1920x1080, FSR
Balanced, frame generation off, a 30 FPS cap, 80% draw scale, 75% crowd, 65%
traffic, low shadows, and ray tracing off.

The profile is a starting point, not automatic hardware detection or a
performance guarantee. It does not modify saves. Resolution and ray-tracing
mode are launcher options; frame generation requires FSR upscaling and does
not increase the game's simulation rate.

The runtime log records the selected AMD translator configuration, including
RDNA generation, device ID, wave settings, shader optimization mask, and
settings hash. Treat performance as unverified until tested on the target
hardware with the same route and settings.

This experimental build retains the VODKA project's GPL-3.0-or-later license
and third-party notices. See [LICENSE](LICENSE).
