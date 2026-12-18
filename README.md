# VODKA AMD Pro — Windows (Experimental)

VODKA AMD Pro is an experimental Windows x64 community build focused on AMD
Radeon graphics. It adds AMD translator diagnostics and starter settings for
the Radeon RX 6800, RX 6800 XT, RX 7800 XT, and RX 7900 XTX.

The runtime produces portable DirectX Intermediate Language (DXIL), which the
Windows graphics driver compiles for the selected GPU. This project does not
claim to generate native GPU machine code or guarantee a particular frame
rate.

## Download and install

Download either `vodka-win64.zip` for a portable copy or `VODKA-Setup.exe` for
the Windows installer from the latest GitHub release. Verify the downloaded
files with `SHA256SUMS.txt`. Releases are experimental; back up personal data
and keep game files and saves outside the application folder.

## AMD starter settings

The files in `profiles/amd/` are user-imported templates, not automatic
hardware detection. For an RX 6800, import `rx6800-i5-9400f.json` in the
launcher's Profiles screen. It selects Series S,
1920x1080, FSR Balanced, frame generation off, a 30 FPS cap, 80% draw scale,
75% crowd, 65% traffic, low shadows, and ray tracing off.

Resolution and ray-tracing mode are launcher options. FSR frame generation
requires FSR upscaling and adds generated frames; it does not increase the
game's simulation rate. The profile does not modify saves or automatically
change hardware settings.

## AMD diagnostics

After selecting an AMD adapter, runtime logs include an
`AMD translator: effective configuration` record with RDNA generation, device
ID, wave settings, shader optimization mask, and settings hash. The F9
performance overlay reports frame timing, CPU, GPU, and memory information.

For a separate diagnostic run, `LARP_THIN_TRACE_MS` enables the detailed
list-wait trace documented in `docs/cpu-replay.md`. Leave tracing off during
performance runs. Include the translator record, runtime logs, GPU model and
driver, resolution, settings, cache state, and route details when reporting a
test. Do not send saves, game assets, crash dumps, or personal files.

These settings report the active translator configuration; they do not force
Wave64, fast floating-point math, or experimental lowering rules. Changes to
optimization defaults require visual and performance evidence from real
hardware.

## Build on Windows

Use the pinned Rust toolchain, Windows SDK, DXC, Node.js, pnpm, and NSIS. From a
clean checkout, build and package the runtime and launcher:

```powershell
.\scripts\build-release.ps1
```

The command creates `dist\vodka-win64.zip`, `dist\VODKA-Setup.exe`, and
`dist\SHA256SUMS.txt`. Run the full project checks with:

```powershell
.\scripts\check.ps1 -Scope Full
```

A successful build does not establish performance targets. Test on the target
AMD hardware with the same route and settings before drawing performance
conclusions.

## Project and license

This community build retains the VODKA project's GPL-3.0-or-later license and
third-party notices. See [LICENSE](LICENSE) and the source-code archive GitHub
provides for each release tag.
