#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

ASSET_BASE="./"
OUT_DIR="${REPO_ROOT}/dist/web"
SKIP_WASM_OPT="${EUV_SKIP_WASM_OPT:-0}"

usage() {
  cat <<'EOF'
Usage: build-web.sh [--base <prefix>] [--out-dir <dir>] [--skip-wasm-opt]

Build the zero-JS release WebAssembly bundle for euv-example (dist/web),
including official euv.png icons, 404.html SPA fallback, .nojekyll, and
the deterministic euv-release.json SHA-256 manifest.

Options:
  --base <prefix>   Asset URL prefix (default: ./ for portable relative paths;
                    e.g. ./ or /euv/).
  --out-dir <dir>   Output directory (default: <repo>/dist/web).
  --skip-wasm-opt   Skip optional binaryen wasm-opt size optimization.
  -h, --help        Show this help text.
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --base)
      if [ "$#" -lt 2 ]; then
        log_error "Missing value for --base"
        exit 2
      fi
      ASSET_BASE="$2"
      shift 2
      ;;
    --base=*)
      ASSET_BASE="${1#*=}"
      shift
      ;;
    --out-dir)
      if [ "$#" -lt 2 ]; then
        log_error "Missing value for --out-dir"
        exit 2
      fi
      OUT_DIR="$2"
      shift 2
      ;;
    --out-dir=*)
      OUT_DIR="${1#*=}"
      shift
      ;;
    --skip-wasm-opt)
      SKIP_WASM_OPT="1"
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      log_error "Unknown argument: $1"
      usage >&2
      exit 2
      ;;
  esac
done

normalize_base() {
  local raw="$1"
  if [ -z "${raw}" ] || [ "${raw}" = "." ] || [ "${raw}" = "./" ]; then
    printf './'
    return 0
  fi
  if [ "${raw}" = "/" ]; then
    printf '/'
    return 0
  fi
  while [ "${raw%/}" != "${raw}" ]; do
    raw="${raw%/}"
  done
  case "${raw}" in
    /*|./*)
      printf '%s/' "${raw}"
      ;;
    *)
      printf './%s/' "${raw}"
      ;;
  esac
}

ASSET_BASE="$(normalize_base "${ASSET_BASE}")"

for required_cmd in cargo wasm-bindgen python3; do
  if ! command -v "${required_cmd}" >/dev/null 2>&1; then
    log_error "Required command not found: ${required_cmd}"
    if [ "${required_cmd}" = "wasm-bindgen" ]; then
      log_error "Run scripts/env/setup-rust.sh or install wasm-bindgen-cli matching Cargo.lock."
    fi
    exit 1
  fi
done

if [ -L "${OUT_DIR}" ]; then
  log_error "Refusing to write Web bundle through symlink: ${OUT_DIR}"
  exit 1
fi

rm -rf "${OUT_DIR}"
mkdir -p "${OUT_DIR}"

cd "${REPO_ROOT}/example"
case " ${RUSTFLAGS:-} " in
  *"target-feature=+simd128"*) ;;
  *) RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=+simd128" ;;
esac
export RUSTFLAGS
log_info "Building Release WebAssembly binary (euv-example, wasm32-unknown-unknown, panic=abort, simd128)..."
CARGO_PROFILE_RELEASE_PANIC=abort cargo build --release --target wasm32-unknown-unknown --lib

cd "${REPO_ROOT}"
EXPECTED_WB="$(cargo metadata --format-version 1 --manifest-path "${REPO_ROOT}/example/Cargo.toml" --filter-platform wasm32-unknown-unknown | python3 -c '
import json
import sys
meta = json.load(sys.stdin)
pkgs = {p["id"]: p for p in meta["packages"]}
example_id = next(p["id"] for p in meta["packages"] if p["name"] == "euv-example")
node = next(n for n in meta["resolve"]["nodes"] if n["id"] == example_id)
print(next(pkgs[d]["version"] for d in node["dependencies"] if pkgs[d]["name"] == "wasm-bindgen"))
')"
ACTUAL_WB="$(wasm-bindgen --version | awk '{print $2}')"
if [ "${ACTUAL_WB}" != "${EXPECTED_WB}" ]; then
  log_error "wasm-bindgen CLI version mismatch: installed ${ACTUAL_WB}, Cargo.lock requires ${EXPECTED_WB}."
  log_error "Install matching CLI: cargo install --locked wasm-bindgen-cli --version ${EXPECTED_WB}"
  exit 1
fi

TARGET_DIR="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}"
WASM_INPUT="${TARGET_DIR}/wasm32-unknown-unknown/release/euv_example.wasm"
if [ ! -f "${WASM_INPUT}" ]; then
  log_error "Expected compiled WebAssembly artifact not found: ${WASM_INPUT}"
  exit 1
fi

log_info "Generating WebAssembly JS glue via wasm-bindgen ${ACTUAL_WB}..."
wasm-bindgen --target web --no-typescript --out-dir "${OUT_DIR}" --out-name euv_example "${WASM_INPUT}"

if [ "${SKIP_WASM_OPT}" != "1" ] && command -v wasm-opt >/dev/null 2>&1; then
  log_info "Optimizing WebAssembly binary with $(wasm-opt --version 2>/dev/null || echo wasm-opt)..."
  if wasm-opt -Oz \
    --enable-simd \
    --enable-bulk-memory \
    --enable-nontrapping-float-to-int \
    --enable-sign-ext \
    --enable-mutable-globals \
    --enable-reference-types \
    --enable-multivalue \
    "${OUT_DIR}/euv_example_bg.wasm" \
    -o "${OUT_DIR}/euv_example_bg.opt.wasm"; then
    mv "${OUT_DIR}/euv_example_bg.opt.wasm" "${OUT_DIR}/euv_example_bg.wasm"
  else
    rm -f "${OUT_DIR}/euv_example_bg.opt.wasm"
    log_warn "wasm-opt optimization failed; keeping unoptimized wasm-bindgen output."
  fi
else
  log_info "wasm-opt skipped or unavailable; using direct wasm-bindgen output."
fi

python3 "${REPO_ROOT}/scripts/env/generate-icon.py" "${OUT_DIR}/favicon.png" 64 "${EUV_APP_ICON:-}"
python3 "${REPO_ROOT}/scripts/env/generate-icon.py" "${OUT_DIR}/apple-touch-icon.png" 180 "${EUV_APP_ICON:-}"
python3 "${REPO_ROOT}/scripts/env/generate-icon.py" "${OUT_DIR}/euv-studio-logo-64.png" 64 "${EUV_APP_ICON:-}"

python3 - "${OUT_DIR}" "${ASSET_BASE}" <<'PY'
from pathlib import Path
import sys

out_dir = Path(sys.argv[1])
asset_base = sys.argv[2]
wasm_file = "euv_example_bg.wasm"
wasm_href = f"{asset_base}{wasm_file}"
js_file = out_dir / "euv_example.js"
canonical_logo_url = "https://devhub.vip/pages/docs/img/euv.png"
favicon_href = f"{asset_base}favicon.png" if (out_dir / "favicon.png").is_file() else canonical_logo_url
apple_touch_href = (
    f"{asset_base}apple-touch-icon.png"
    if (out_dir / "apple-touch-icon.png").is_file()
    else canonical_logo_url
)
favicon_tag = (
    f'<link rel="icon" type="image/png" sizes="64x64" href="{favicon_href}"/>\n'
    f'<link rel="apple-touch-icon" sizes="180x180" href="{apple_touch_href}"/>'
)

inline_runtime = js_file.read_text(encoding="utf-8")
inline_runtime = inline_runtime.replace(
    f"new URL('{wasm_file}', import.meta.url)", f"'{wasm_href}'"
).replace(
    f'new URL("{wasm_file}", import.meta.url)', f"'{wasm_href}'"
)

cleaned = []
for line in inline_runtime.splitlines():
    stripped = line.lstrip()
    if stripped.startswith("export {") or stripped.startswith("export default "):
        continue
    if line.startswith("export "):
        line = line[len("export ") :]
    cleaned.append(line)
cleaned_loader = "\n".join(cleaned)

preload_tag = f'<link rel="preload" href="{wasm_href}" as="fetch" type="application/wasm" crossorigin/>'

html = (
    '<!DOCTYPE html>\n<html lang="en">\n<head>\n<meta charset="utf-8"/>\n'
    '<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover"/>\n'
    f'{preload_tag}\n'
    f'{favicon_tag}\n'
    '<title>Euv Studio</title>\n'
    '<style>:root{--euv-safe-top:env(safe-area-inset-top,0px);--euv-safe-right:env(safe-area-inset-right,0px);--euv-safe-bottom:env(safe-area-inset-bottom,0px);--euv-safe-left:env(safe-area-inset-left,0px);}html,body{margin:0;padding:0;width:100vw;height:100vh;height:100dvh;overflow:hidden;background:#09090b;touch-action:none;}html,body,canvas{-webkit-tap-highlight-color:transparent;-webkit-touch-callout:none;user-select:none;-webkit-user-select:none;outline:none;}canvas:focus,canvas:focus-visible{outline:none;}</style>\n'
    '</head>\n<body>\n<script type="module">\n'
    f'{cleaned_loader}\n__wbg_init({{ module_or_path: \'{wasm_href}\' }});\n'
    '</script>\n</body>\n</html>\n'
)

(out_dir / "index.html").write_text(html, encoding="utf-8")
(out_dir / "404.html").write_text(html, encoding="utf-8")
(out_dir / ".nojekyll").write_text("", encoding="utf-8")

for path in out_dir.iterdir():
    if path.is_file() and (
        path.suffix == ".js"
        or path.name.endswith(".d.ts")
        or path.name in ("package.json", ".gitignore")
    ):
        path.unlink()
PY

python3 "${REPO_ROOT}/scripts/build/write-release-manifest.py" --dist "${OUT_DIR}"

python3 - "${OUT_DIR}" "${ASSET_BASE}" <<'PY'
import hashlib
import json
from pathlib import Path
import sys

out_dir = Path(sys.argv[1])
asset_base = sys.argv[2]

js_files = [p.name for p in out_dir.iterdir() if p.is_file() and p.suffix == ".js"]
assert not js_files, f"Unexpected external JS files in zero-JS bundle: {js_files}"

wasm_bytes = (out_dir / "euv_example_bg.wasm").read_bytes()
ai_schema_hits = wasm_bytes.count(b"euv.ai.schema.v1") + wasm_bytes.count(b"euv.ai.schema.v2")
assert ai_schema_hits == 0, f"Dev-only AI schema leaked into release WASM ({ai_schema_hits} hits)"

index_bytes = (out_dir / "index.html").read_bytes()
fallback_bytes = (out_dir / "404.html").read_bytes()
assert index_bytes == fallback_bytes, "404.html SPA fallback does not match index.html"
assert (out_dir / ".nojekyll").is_file(), "Missing .nojekyll marker"

html = index_bytes.decode("utf-8")
expected_wasm_href = f"{asset_base}euv_example_bg.wasm"
assert f"'{expected_wasm_href}'" in html, f"index.html missing expected WASM path {expected_wasm_href}"
assert f'<link rel="preload" href="{expected_wasm_href}" as="fetch" type="application/wasm" crossorigin/>' in html, (
    "index.html missing <link rel=\"preload\"> hint for WASM binary"
)
if asset_base == "./":
    assert "'/euv_example_bg.wasm'" not in html and '"/euv_example_bg.wasm"' not in html, (
        "index.html contains forbidden root-absolute /euv_example_bg.wasm path"
    )

manifest = json.loads((out_dir / "euv-release.json").read_text(encoding="utf-8"))
files = {item["path"]: item for item in manifest["files"]}
for required in ("index.html", "404.html", "euv_example_bg.wasm", "favicon.png", "apple-touch-icon.png"):
    assert required in files, f"Missing {required} in euv-release.json"
    raw = (out_dir / required).read_bytes()
    assert raw, f"Empty asset: {required}"
    assert hashlib.sha256(raw).hexdigest() == files[required]["sha256"], f"SHA-256 mismatch for {required}"

print(
    f"Zero-JS Web bundle verified in {out_dir} "
    f"(version={manifest['version']}, base={asset_base}, files={len(files)}, "
    f"wasm={len(wasm_bytes)}B, .js=0, ai-schema=0)"
)
PY
