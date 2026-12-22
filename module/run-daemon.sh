#!/system/bin/sh
# 启动守护进程；异常退出时自动重启，避免覆盖文件生效期间失去过热保护
MODDIR=${0%/*}

while [ -x "$MODDIR/bin/thermalctl" ]; do
    "$MODDIR/bin/thermalctl" daemon && exit 0
    sleep 10
done
