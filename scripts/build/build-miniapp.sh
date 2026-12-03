#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

VENDOR="${EUV_MINIAPP_VENDOR:-all}"
RELEASE_MODE=1
EXTRA_ARGS=()

while [ "$#" -gt 0 ]; do
  case "$1" in
    --vendor)
      VENDOR="${2:-all}"
      shift 2
      ;;
    --release)
      RELEASE_MODE=1
      shift
      ;;
    --debug)
      RELEASE_MODE=0
      shift
      ;;
    --out-dir)
      EXTRA_ARGS+=("--out-dir" "$2")
      shift 2
      ;;
    --shell-only)
      shift
      ;;
    *)
      EXTRA_ARGS+=("$1")
      shift
      ;;
  esac
done

case "${VENDOR}" in
  all|miniapps) TARGET="miniapps" ;;
  wx|wechat) TARGET="wechat" ;;
  my|alipay) TARGET="alipay" ;;
  tt|douyin) TARGET="douyin" ;;
  swan|baidu) TARGET="baidu" ;;
  qq) TARGET="qq" ;;
  ks|kuaishou) TARGET="kuaishou" ;;
  jd|jingdong) TARGET="jd" ;;
  xhs|xiaohongshu) TARGET="xhs" ;;
  dd|dingtalk) TARGET="dingtalk" ;;
  feishu|lark) TARGET="feishu" ;;
  tb|taobao) TARGET="taobao" ;;
  mt|meituan) TARGET="meituan" ;;
  atomic|harmony-atomic) TARGET="harmony-atomic" ;;
  *) TARGET="${VENDOR}" ;;
esac

CMD_ARGS=("build" "--target" "${TARGET}")
if [ "${RELEASE_MODE}" = "1" ]; then
  CMD_ARGS+=("--release")
fi
if [ "${#EXTRA_ARGS[@]}" -gt 0 ]; then
  CMD_ARGS+=("${EXTRA_ARGS[@]}")
fi

EUV_BIN="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}/cli-fast/euv"
cd "${REPO_ROOT}"
cargo build --profile cli-fast -p euv-cli
exec "${EUV_BIN}" "${CMD_ARGS[@]}"
