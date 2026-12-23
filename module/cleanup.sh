#!/system/bin/sh
# Kelvin（小米温控调度）：模块被停用、卸载或删除时清理遗留的温控覆盖文件
# 用法：cleanup.sh [force]，force 用于卸载过程（此时模块目录仍然存在）
MOD=/data/adb/modules/mi_thermal_m3
DATA=/data/adb/mi_thermal_m3
CFG=/data/vendor/thermal/config
SCONFIG=/sys/class/thermal/thermal_message/sconfig

[ "$1" != force ] && [ -d $MOD ] && [ ! -f $MOD/disable ] && [ ! -f $MOD/remove ] && exit 0

if [ -s $DATA/installed.list ]; then
    while read -r f; do
        [ -n "$f" ] || continue
        chattr -i "$CFG/$f" 2>/dev/null
        rm -f "$CFG/$f"
        if [ -f "$DATA/backup/$f" ]; then
            cp -f "$DATA/backup/$f" "$CFG/$f" && rm -f "$DATA/backup/$f"
            chown root:system "$CFG/$f"
            chmod 0644 "$CFG/$f"
            chcon u:object_r:thermal_data_file:s0 "$CFG/$f"
        fi
    done < $DATA/installed.list
    : > $DATA/installed.list

    # 切换一次场景，使 mi_thermald 重新加载官方配置
    cur=$(cat $SCONFIG 2>/dev/null)
    if [ -n "$cur" ]; then
        # 开机后系统尚未设置场景时为 -1，mi_thermald 会忽略写回的 -1，改用日常场景 0
        [ "$cur" -lt 0 ] && cur=0
        alt=0
        [ "$cur" = 0 ] && alt=9
        echo $alt > $SCONFIG
        sleep 1
        [ "$(cat $SCONFIG)" = "$alt" ] && echo "$cur" > $SCONFIG
    fi
fi

[ -d $MOD ] || { rm -rf $DATA; rm -f "$0"; }
