#!/usr/bin/env bash
set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

if [[ "$(rustc -vV | sed -n 's/^host: //p')" != *windows* ]]; then
    echo "Run this check on Windows: larp-gpu links the native D3D12 host." >&2
    exit 2
fi

echo "Checking AMD shader translation policy and profile templates..."
cargo test --locked -p larp-gpu --lib amd_translator::tests
cargo test --locked -p larp-shader --lib amd_lighting_masks_only_fast_math_unless_explicitly_requested
cargo test --locked --manifest-path launcher/src-tauri/Cargo.toml amd_settings_templates_use_supported_choices

echo "Running workspace tests..."
cargo test --locked --workspace

echo "Building the release runtime..."
cargo build --locked --release -p larp
