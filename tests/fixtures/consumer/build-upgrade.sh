#!/bin/sh
# Run from this directory with a pre-provider kit checkout and an empty output directory.
set -eu
base=$(cd "${1:?previous kit}" && pwd)
out=$(cd "${2:?output directory}" && pwd)
mkdir "$out/previous"
cp -R src database Cargo.toml "$out/previous/"
cp "$base/Cargo.lock" "$out/previous/"
# Only the previous kit requires the standalone entry point for registration.
python3 - "$out/previous" "$base" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
manifest = root / "Cargo.toml"
manifest.write_text(manifest.read_text().replace('"../../.."', json.dumps(sys.argv[2])))
lib = root / "src/lib.rs"
source = lib.read_text().replace("laravel::Application::configure()", "saas_kit::configure()")
lib.write_text("".join(line for line in source.splitlines(True)
                       if "providers.add(saas_kit::" not in line and ".with_auth(" not in line))
PY
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$out/target}"
(cd "$out/previous" && cargo build)
cp "$CARGO_TARGET_DIR/debug/kit-host" "$out/before"
cp ../../../Cargo.lock Cargo.lock
cargo build
cp "$CARGO_TARGET_DIR/debug/kit-host" "$out/after"
