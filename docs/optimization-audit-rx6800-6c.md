# Audit des optimisations AMD RX 6800 + CPU 6C/6T

Genere le 2026-12-18 20:15:21

| Hook / Fonction | Role | Statut dans le code |
| :--- | :--- | :--- |
| `LARP_AMD_GLASS_PREPASS` | Desactivation shader vitre voiture RX 6000 | Present |
| `LARP_ALIAS_DIRECT` | Copie directe GPU des textures aliasees | Present |
| `LARP_ASYNC_COMPUTE` | Async compute optionnel | Present |
| `LARP_AUDIO_CORES` | Affinite threads audio sur coeurs physiques | Present |
| `LARP_AUDIO_MMCSS` | Priorite MMCSS audio (opt-in) | Present |
| `LARP_HDR_REFRESH` | Rafraichissement noir HDR | Present |
| `Pool::Dsp` | Dimensionnement DSP par coeurs physiques | Present |
| `amd_translator` | Module de diagnostic RDNA | Present |
| `fast_fp` | Option fast-math shader AMD | Present |
| `libdeflate` | Decompression zlib rapide (libdeflate) | Present |
| `Low RAM` | Mode basse consommation RAM (type LMB) | Present |