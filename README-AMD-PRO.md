# VODKA AMD Pro — EXPERIMENTAL

This experimental community branch adds an AMD translator settings report and
starter game-setting templates for RX 6800, RX 6800 XT, RX 7800 XT and RX 7900
XTX. It builds on VODKA's existing RDNA-aware shader translation; it does not
introduce a new Xbox-to-RDNA machine-code backend. VODKA emits portable host
DXIL, which the selected D3D12 driver compiles for the GPU. It is not AMD-only:
upstream NVIDIA integrations remain in the code.

## Build and package on Windows

Use the pinned Rust toolchain on Windows with the Windows SDK, DXC, Node.js and
pnpm build prerequisites. From a clean checkout, build and package the runtime
and launcher together:

```powershell
.\scripts\build-release.ps1 -SkipInstaller
```

This creates `dist\vodka-win64.zip` and `dist\SHA256SUMS.txt`. The archive
contains the full upstream README and this experimental README, the importable
RX 6800 profile, and all four starter `.ini` templates. Run
`.\scripts\check.ps1 -Scope Full` on Windows for the project tests. A successful
build does not establish FPS, hitch, GPU-utilization, RAM, or VRAM targets;
test actual performance on the target machine with the same route and settings.

## Starter settings

The `profiles/amd/*.ini` files contain game settings recognized by the current
launcher. They are templates, not automatic hardware detection profiles.
Resolution and ray-tracing mode are launcher options rather than `settings.ini`
keys. FSR frame generation requires FSR upscaling and adds generated frames; it
does not increase the game's simulation rate.

For an i5-9400F and RX 6800, import
`profiles/amd/rx6800-i5-9400f.json` from the launcher's Profiles screen. It
selects Series S, 1920x1080, FSR Balanced, frame generation off, a 30 FPS cap,
80% draw scale, 75% crowd, 65% traffic, low shadows, and RT off. The launcher
now preserves this explicit RT selection through profile loading and process
startup; the runtime keeps DXR bindings valid using an empty TLAS when RT is
disabled. The profile does not alter saves or make unsupported hardware claims.

## AMD ecosystem references

The profile follows the existing runtime's per-device FSR selection: it uses
FSR 3.1 on devices that do not support the newer FSR 4 path. The RX 6800 is
RDNA 2, so the profile avoids assuming FSR 4 ML support and leaves frame
generation off for a stable baseline.

- [AMD FidelityFX SDK](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK):
  upstream implementations and API guidance for FidelityFX features.
- [OptiScaler](https://github.com/optiscaler/OptiScaler): a community
  upscaler/frame-generation integration layer; useful as an integration
  reference, not a backend to copy into this D3D12 runtime.
- [VKD3D-Proton](https://github.com/HansKristian-Work/vkd3d-proton): D3D12
  over Vulkan, principally for Linux/Proton; its driver and API path differs
  from native Windows D3D12.
- [DXVK](https://github.com/doitsujin/dxvk): D3D9/10/11 over Vulkan, so its
  translation architecture does not directly apply to this D3D12 project.

These projects are references, not evidence that their settings or performance
results transfer to VODKA. The profile is a conservative starting point; use
same-route measurements and the supplied runtime logs to tune it on the target
machine.

The existing F9 performance overlay reports frame timing, CPU, GPU and memory
information. After selecting an AMD adapter, logs also include an
`AMD translator: effective configuration` record with RDNA generation, device
ID, wave settings, shader optimization mask and a settings hash. Include that
record, the matching runtime logs, GPU model/driver, resolution, settings,
cache state and a description of the route when reporting a test. For a
separate diagnostic run, `LARP_THIN_TRACE_MS` enables the detailed list-wait
trace documented in `docs/cpu-replay.md`; leave tracing off during scored
performance runs. Do not send saves, game assets, crash dumps or personal
files.

## Translation behavior

The report records the active translator configuration; it does not force
Wave64, fast floating-point math, or experimental lowering rules. The existing
translator and driver determine which settings are supported. Changes to
optimization defaults require visual and performance evidence from real
hardware.

This is experimental software, not a completed purge of NVIDIA-specific code
or a performance-certified release. The upstream launcher and runtime remain
in place so existing configuration and save handling are preserved.
