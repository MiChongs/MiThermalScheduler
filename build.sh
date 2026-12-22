#!/usr/bin/env bash
# 构建 thermalctl 与 WebUI，并打包为可刷入的模块 zip（输出到 dist/）
set -euo pipefail
cd "$(dirname "$0")"

API=29
NDK="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}"
if [ -z "$NDK" ]; then
    NDK=$(ls -d "${ANDROID_HOME:-$HOME/Android/Sdk}"/ndk/* 2>/dev/null | sort -V | tail -n 1 || true)
fi
[ -d "$NDK" ] || { echo "未找到 Android NDK，请设置 ANDROID_NDK_HOME" >&2; exit 1; }
TOOLCHAIN=$(ls -d "$NDK"/toolchains/llvm/prebuilt/* | head -n 1)
# Windows（Git Bash）：NDK 工具为 .cmd / .exe，且 cargo 需要 Windows 形式的路径
WINDOWS="" CMD="" EXE=""
case "$(uname -s)" in MINGW* | MSYS*) WINDOWS=1 CMD=.cmd EXE=.exe TOOLCHAIN=$(cygpath -m "$TOOLCHAIN") ;; esac
CLANG="$TOOLCHAIN/bin/aarch64-linux-android${API}-clang$CMD"
AR="$TOOLCHAIN/bin/llvm-ar$EXE"

VERSION=$(sed -n 's/^version=//p' module/module.prop)

rustup target add aarch64-linux-android > /dev/null
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CLANG"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_AR="$AR"
# rusqlite 内置的 SQLite 需要用 NDK 编译 C 代码
export CC_aarch64_linux_android="$CLANG"
export AR_aarch64_linux_android="$AR"

echo "==> 单元测试"
if [ -z "$WINDOWS" ]; then
    (cd thermalctl && cargo test --release --quiet)
elif [ -n "${TEST_SERIAL:-}" ]; then
    # 后端依赖 Unix 接口，Windows 上改为交叉编译后在指定的 Android 设备上运行
    BIN=thermalctl/$(cd thermalctl && cargo test --no-run --target aarch64-linux-android 2>&1 | sed -n 's/.*Executable.*(\(.*\)).*/\1/p')
    adb -s "$TEST_SERIAL" push "$BIN" //data/local/tmp/thermalctl_test > /dev/null
    adb -s "$TEST_SERIAL" shell 'cd /data/local/tmp && chmod 755 thermalctl_test && ./thermalctl_test; r=$?; rm -f thermalctl_test; exit $r'
else
    echo "已跳过：Windows 上需设置 TEST_SERIAL=<adb 序列号>，在 Android 设备上运行测试" >&2
fi

echo "==> 编译 thermalctl (aarch64-linux-android)"
(cd thermalctl && cargo build --release --target aarch64-linux-android)
mkdir -p module/bin
cp thermalctl/target/aarch64-linux-android/release/thermalctl module/bin/thermalctl

echo "==> 构建 WebUI"
(cd webui && { [ -d node_modules ] || npm ci; } && npm run build)

echo "==> 打包"
mkdir -p dist
OUT="dist/MiThermalScheduler-${VERSION}.zip"
rm -f "$OUT"
if command -v zip > /dev/null; then
    (cd module && zip -qr "../$OUT" .)
else
    (cd module && python -m zipfile -c "../$OUT" ./*)
fi
echo "完成：$OUT"
