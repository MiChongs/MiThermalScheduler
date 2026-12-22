#!/system/bin/sh
MODDIR=${0%/*}
P=$(cat /data/adb/mi_thermal_m3/daemon.pid 2>/dev/null)
[ -n "$P" ] && grep -q thermalctl "/proc/$P/cmdline" 2>/dev/null && kill "$P" 2>/dev/null
# 先停止守护进程再还原 Joyose，避免被重新注入
"$MODDIR/bin/thermalctl" joyose restore > /dev/null 2>&1
# 模块目录此时仍存在，需强制清理，否则覆盖文件会残留
sh "$MODDIR/cleanup.sh" force 2>/dev/null
rm -rf /data/adb/mi_thermal_m3
rm -f /data/adb/service.d/mi_thermal_m3_cleanup.sh
