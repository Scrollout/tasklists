#!/usr/bin/env bash
# Installs the pinned Verus release and Rust toolchain (constitution: tooling parity).
# Usage: scripts/verus-tools.sh <verus_version> <zip_sha256> <rust_toolchain>
# Env: VERUS_URL        release asset URL (default: the GitHub release of <verus_version>)
#      VERUS_CACHE_DIR  cache folder (default: .cache/verus/<verus_version>)
set -euo pipefail

version=${1:?usage: verus-tools.sh <verus_version> <zip_sha256> <rust_toolchain>}
sha256=${2:?missing zip SHA-256}
toolchain=${3:?missing Rust toolchain}

url=${VERUS_URL:-https://github.com/verus-lang/verus/releases/download/release/$version/verus-$version-x86-linux.zip}
cache=${VERUS_CACHE_DIR:-.cache/verus/$version}
zip=$cache/verus.zip

mkdir -p "$cache"
if [[ ! -f "$zip" ]]; then
    if ! curl -fsSL --connect-timeout 10 --max-time 300 -o "$zip.part" "$url"; then
        rm -f "$zip.part"
        echo "verus-tools: download failed: $url" >&2
        exit 1
    fi
    mv "$zip.part" "$zip"
fi

# The hash of the cached zip is checked on every run.
if ! echo "$sha256  $zip" | sha256sum -c --quiet >/dev/null 2>&1; then
    echo "verus-tools: checksum mismatch for $zip (expected $sha256); delete it and retry" >&2
    exit 1
fi

if [[ ! -x "$cache/verus-x86-linux/verus" ]]; then
    rm -rf "$cache/verus-x86-linux"
    unzip -q "$zip" -d "$cache"
fi

# Offline after the first run: skip rustup when the toolchain is installed.
installed=$(rustup toolchain list)
if ! grep -q "^$toolchain-" <<<"$installed"; then
    rustup toolchain install "$toolchain" --profile minimal --no-self-update
fi
