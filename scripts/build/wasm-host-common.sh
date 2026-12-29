#!/usr/bin/env bash
# Shared WebAssembly zero-DOM host core builder for MiniApp, QuickApp, and WASM Wearable targets.
# Sourced by build-miniapp.sh, build-quickapp.sh, and build-wearable.sh.

WASM_HOST_STAGE="${REPO_ROOT}/target/mobile-hosts/euv-host-wasm"
WASM_HOST_BIN="${WASM_HOST_STAGE}/euv_app.wasm"
WASM_HOST_GLUE_CJS="${WASM_HOST_STAGE}/euv_wasm_glue.cjs.js"
WASM_HOST_GLUE_ESM="${WASM_HOST_STAGE}/euv_wasm_glue.esm.js"
HAS_WASM_HOST=0

build_shared_wasm_host() {
  local release_mode="${1:-1}"
  if [ "${HAS_WASM_HOST}" -eq 1 ] && [ -f "${WASM_HOST_BIN}" ] && [ -f "${WASM_HOST_GLUE_CJS}" ]; then
    return 0
  fi
  if [ "${EUV_REUSE_WASM:-0}" = "1" ] && [ -f "${WASM_HOST_BIN}" ] && [ -f "${WASM_HOST_GLUE_CJS}" ] && [ -f "${WASM_HOST_GLUE_ESM}" ]; then
    HAS_WASM_HOST=1
    return 0
  fi
  if ! command -v cargo >/dev/null 2>&1 || ! command -v wasm-bindgen >/dev/null 2>&1; then
    log_warn "cargo or wasm-bindgen missing; skipping WASM core compilation for host bundles"
    return 0
  fi

  mkdir -p "${WASM_HOST_STAGE}"
  local profile_dir="release"
  local cargo_flags=(--release)
  if [ "${release_mode}" -eq 0 ]; then
    profile_dir="debug"
    cargo_flags=()
  fi

  log_info "Building zero-DOM WebAssembly core (${profile_dir}, wasm32-unknown-unknown) for MiniApp/QuickApp/Wearable hosts..."
  (
    cd "${REPO_ROOT}/showcase"
    if [ "${release_mode}" -eq 1 ]; then
      CARGO_PROFILE_RELEASE_PANIC=abort cargo build --release --target wasm32-unknown-unknown --lib
    else
      cargo build --target wasm32-unknown-unknown --lib
    fi
  )

  local target_dir="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}"
  local wasm_input="${target_dir}/wasm32-unknown-unknown/${profile_dir}/euv_showcase.wasm"
  if [ ! -f "${wasm_input}" ]; then
    log_error "Expected compiled WASM artifact missing: ${wasm_input}"
    return 1
  fi

  wasm-bindgen \
    --target no-modules \
    --no-typescript \
    --out-dir "${WASM_HOST_STAGE}" \
    --out-name euv_showcase \
    "${wasm_input}"

  local raw_wasm="${WASM_HOST_STAGE}/euv_showcase_bg.wasm"
  local raw_js="${WASM_HOST_STAGE}/euv_showcase.js"
  if [ ! -f "${raw_wasm}" ] || [ ! -f "${raw_js}" ]; then
    log_error "wasm-bindgen did not emit expected outputs in ${WASM_HOST_STAGE}"
    return 1
  fi

  if [ "${release_mode}" -eq 1 ] && [ "${EUV_SKIP_WASM_OPT:-0}" != "1" ] && command -v wasm-opt >/dev/null 2>&1; then
    if wasm-opt -Oz \
      --enable-bulk-memory \
      --enable-nontrapping-float-to-int \
      --enable-sign-ext \
      --enable-mutable-globals \
      --enable-reference-types \
      --enable-multivalue \
      --strip-debug \
      --strip-producers \
      "${raw_wasm}" -o "${WASM_HOST_BIN}.tmp" 2>/dev/null; then
      mv "${WASM_HOST_BIN}.tmp" "${WASM_HOST_BIN}"
    else
      rm -f "${WASM_HOST_BIN}.tmp"
      cp "${raw_wasm}" "${WASM_HOST_BIN}"
    fi
  else
    cp "${raw_wasm}" "${WASM_HOST_BIN}"
  fi

  if [ "${release_mode}" -eq 1 ]; then
    local wasm_schema
    local devtools_marker_pattern='euv\.ai\.schema\.v1|euv\.ai\.schema\.v2|euv-verify-protocol|euv-display-snapshot|euv-event-trace|euv-runtime-telemetry|__euvAiProtocol|euv_ai_protocol_dispatch'
    wasm_schema="$(strings "${WASM_HOST_BIN}" | grep -Ec "${devtools_marker_pattern}" || true)"
    log_info "Host WASM built ($(du -h "${WASM_HOST_BIN}" | cut -f1)), release devtools=${wasm_schema}"
    if [ "${wasm_schema}" -ne 0 ]; then
      log_error "Release WASM leaked dev AI schema/devtools markers (${wasm_schema})"
      return 1
    fi
  else
    log_info "Host WASM built ($(du -h "${WASM_HOST_BIN}" | cut -f1))"
  fi

  python3 - "${raw_js}" "${WASM_HOST_GLUE_CJS}" "${WASM_HOST_GLUE_ESM}" <<'PY'
import sys

raw_path, cjs_path, esm_path = sys.argv[1], sys.argv[2], sys.argv[3]
src = open(raw_path, "r", encoding="utf-8").read()

prelude = """/* Auto-generated Euv Zero-DOM WASM Host Glue (MiniApp / QuickApp / Wearable) */
(function () {
  var g = typeof globalThis !== 'undefined' ? globalThis : (typeof self !== 'undefined' ? self : this);
  if (!g) return;
  if (typeof g.TextDecoder === 'undefined') {
    g.TextDecoder = function EuvTextDecoder() {};
    g.TextDecoder.prototype.decode = function (bytes) {
      if (!bytes) return '';
      var arr = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes.buffer || bytes, bytes.byteOffset || 0, bytes.byteLength || bytes.length || 0);
      var out = '';
      var i = 0;
      while (i < arr.length) {
        var c = arr[i++];
        if (c < 0x80) {
          out += String.fromCharCode(c);
        } else if ((c & 0xE0) === 0xC0 && i < arr.length) {
          out += String.fromCharCode(((c & 0x1F) << 6) | (arr[i++] & 0x3F));
        } else if ((c & 0xF0) === 0xE0 && i + 1 < arr.length) {
          out += String.fromCharCode(((c & 0x0F) << 12) | ((arr[i++] & 0x3F) << 6) | (arr[i++] & 0x3F));
        } else if ((c & 0xF8) === 0xF0 && i + 2 < arr.length) {
          var cp = ((c & 0x07) << 18) | ((arr[i++] & 0x3F) << 12) | ((arr[i++] & 0x3F) << 6) | (arr[i++] & 0x3F);
          cp -= 0x10000;
          out += String.fromCharCode(0xD800 + (cp >> 10), 0xDC00 + (cp & 0x3FF));
        }
      }
      return out;
    };
  }
  if (typeof g.TextEncoder === 'undefined') {
    g.TextEncoder = function EuvTextEncoder() {};
    g.TextEncoder.prototype.encode = function (str) {
      var s = String(str || '');
      var bytes = [];
      for (var i = 0; i < s.length; i += 1) {
        var cp = s.charCodeAt(i);
        if (cp >= 0xD800 && cp <= 0xDBFF && i + 1 < s.length) {
          var lo = s.charCodeAt(i + 1);
          if (lo >= 0xDC00 && lo <= 0xDFFF) {
            cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
            i += 1;
          }
        }
        if (cp < 0x80) {
          bytes.push(cp);
        } else if (cp < 0x800) {
          bytes.push(0xC0 | (cp >> 6), 0x80 | (cp & 0x3F));
        } else if (cp < 0x10000) {
          bytes.push(0xE0 | (cp >> 12), 0x80 | ((cp >> 6) & 0x3F), 0x80 | (cp & 0x3F));
        } else {
          bytes.push(0xF0 | (cp >> 18), 0x80 | ((cp >> 12) & 0x3F), 0x80 | ((cp >> 6) & 0x3F), 0x80 | (cp & 0x3F));
        }
      }
      return new Uint8Array(bytes);
    };
    g.TextEncoder.prototype.encodeInto = function (str, dst) {
      var encoded = this.encode(str);
      var n = Math.min(encoded.length, dst.length);
      dst.set(encoded.subarray(0, n));
      return { read: str.length, written: n };
    };
  }
})();

function __euvResolveVendorWasm() {
  var g = typeof globalThis !== 'undefined' ? globalThis : (typeof self !== 'undefined' ? self : {});
  if (typeof WXWebAssembly !== 'undefined' && WXWebAssembly && typeof WXWebAssembly.instantiate === 'function') return WXWebAssembly;
  if (typeof MYWebAssembly !== 'undefined' && MYWebAssembly && typeof MYWebAssembly.instantiate === 'function') return MYWebAssembly;
  if (typeof TTWebAssembly !== 'undefined' && TTWebAssembly && typeof TTWebAssembly.instantiate === 'function') return TTWebAssembly;
  if (typeof QQWebAssembly !== 'undefined' && QQWebAssembly && typeof QQWebAssembly.instantiate === 'function') return QQWebAssembly;
  if (g.WXWebAssembly && typeof g.WXWebAssembly.instantiate === 'function') return g.WXWebAssembly;
  if (g.MYWebAssembly && typeof g.MYWebAssembly.instantiate === 'function') return g.MYWebAssembly;
  if (g.TTWebAssembly && typeof g.TTWebAssembly.instantiate === 'function') return g.TTWebAssembly;
  if (g.QQWebAssembly && typeof g.QQWebAssembly.instantiate === 'function') return g.QQWebAssembly;
  return typeof WebAssembly !== 'undefined' ? WebAssembly : null;
}

"""

vendor_init_guard = """if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
            var __euvVendorWasm = __euvResolveVendorWasm();
            if (!(typeof module_or_path === 'string' && __euvVendorWasm && (typeof WebAssembly === 'undefined' || __euvVendorWasm !== WebAssembly))) {
                if (typeof fetch === 'function') {
                    module_or_path = fetch(module_or_path);
                }
            }
        }"""

old_init_fetch = """if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
            module_or_path = fetch(module_or_path);
        }"""

if old_init_fetch in src:
    src = src.replace(old_init_fetch, vendor_init_guard, 1)

if "async function __wbg_load(module, imports) {" in src:
    idx = src.index("async function __wbg_load(module, imports) {")
    end = idx + len("async function __wbg_load(module, imports) {")
    src = src[:end] + """
        if (typeof module === 'string') {
            var vendorWasm = __euvResolveVendorWasm();
            if (vendorWasm && (typeof WebAssembly === 'undefined' || vendorWasm !== WebAssembly) && typeof vendorWasm.instantiate === 'function') {
                return await vendorWasm.instantiate(module, imports);
            }
            if (typeof fetch === 'function') {
                module = await fetch(module);
            } else if (vendorWasm && typeof vendorWasm.instantiate === 'function') {
                return await vendorWasm.instantiate(module, imports);
            }
        }""" + src[end:]

helper_tail = """
wasm_bindgen.__euvInitHost = async function (wasmSource) {
  var g = typeof globalThis !== 'undefined' ? globalThis : (typeof self !== 'undefined' ? self : {});
  if (g && !g.__EUV_HOST_MODE) {
    g.__EUV_HOST_MODE = 'external';
  }
  var exportsObj = await wasm_bindgen({ module_or_path: wasmSource });
  return {
    api: wasm_bindgen,
    exports: exportsObj,
    memory: exportsObj && exportsObj.memory ? exportsObj.memory : null
  };
};
"""

cjs_out = prelude + src + helper_tail + "\nif (typeof module !== 'undefined' && module.exports) {\n  module.exports = wasm_bindgen;\n}\n"
esm_out = prelude + src + helper_tail + "\nexport default wasm_bindgen;\n"

open(cjs_path, "w", encoding="utf-8").write(cjs_out)
open(esm_path, "w", encoding="utf-8").write(esm_out)
PY

  HAS_WASM_HOST=1
  return 0
}
