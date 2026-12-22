//! 把生成的配置加密写入 /data/vendor/thermal/config，并让 mi_thermald 重新加载

use crate::stock::Stock;
use crate::{crypto, logln, paths, system};
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::ffi::CString;
use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::io::AsRawFd;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::sleep;
use std::time::{Duration, SystemTime};

const SELINUX_LABEL: &[u8] = b"u:object_r:thermal_data_file:s0\0";
const SYSTEM_GID: u32 = 1000;

/// 进程间互斥：守护进程与命令行不会同时写入
pub struct Lock(#[allow(dead_code)] File);

pub fn lock() -> Result<Lock> {
    fs::create_dir_all(paths::DATA)?;
    let f = File::options().create(true).truncate(false).write(true).open(paths::LOCK)?;
    if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX) } != 0 {
        bail!("无法获取文件锁");
    }
    Ok(Lock(f))
}

pub fn installed() -> Vec<String> {
    system::read(paths::INSTALLED).lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
}

fn chattr(path: &str, flag: &str) {
    let _ = Command::new("chattr").arg(flag).arg(path).stderr(Stdio::null()).status();
}

fn label(path: &str) {
    if let Ok(p) = CString::new(path) {
        unsafe {
            libc::lsetxattr(p.as_ptr(), c"security.selinux".as_ptr(), SELINUX_LABEL.as_ptr().cast(), SELINUX_LABEL.len(), 0);
        }
    }
}

fn chown_system(path: &str) {
    if let Ok(p) = CString::new(path) {
        unsafe {
            libc::chown(p.as_ptr(), 0, SYSTEM_GID);
        }
    }
}

fn remove_one(name: &str) {
    let dst = format!("{}/{name}", paths::CFG_DIR);
    chattr(&dst, "-i");
    let _ = fs::remove_file(&dst);
    let bak = format!("{}/{name}", paths::BACKUP);
    if fs::copy(&bak, &dst).is_ok() {
        chown_system(&dst);
        let _ = fs::set_permissions(&dst, fs::Permissions::from_mode(0o644));
        label(&dst);
        let _ = fs::remove_file(&bak);
    }
}

fn write_one(name: &str, bytes: &[u8], ours: bool, immutable: bool) -> Result<()> {
    let dst = format!("{}/{name}", paths::CFG_DIR);
    chattr(&dst, "-i");
    if !ours && fs::metadata(&dst).is_ok() {
        fs::create_dir_all(paths::BACKUP)?;
        let bak = format!("{}/{name}", paths::BACKUP);
        if fs::metadata(&bak).is_err() {
            fs::copy(&dst, &bak)?;
        }
    }
    fs::write(&dst, bytes).with_context(|| format!("写入 {dst} 失败"))?;
    chown_system(&dst);
    fs::set_permissions(&dst, fs::Permissions::from_mode(0o644))?;
    label(&dst);
    if immutable {
        chattr(&dst, "+i");
    }
    Ok(())
}

/// 上次重载未生效：mi_thermald 仍在使用旧配置，下次同步时需重新加载
static STALE: AtomicBool = AtomicBool::new(false);

fn decrypt_mtime() -> Option<SystemTime> {
    fs::metadata(paths::DECRYPT_TXT).and_then(|m| m.modified()).ok()
}

/// 切换一次 sconfig 再切回，使 mi_thermald 重新读取当前场景，并校验其加载的配置
///
/// 返回 mi_thermald 是否已加载当前场景的配置；读不到 sconfig 时无法校验，视为通过
fn reload(plain: &BTreeMap<String, String>, stock: &Stock) -> bool {
    let mut parsed = false;
    for _ in 0..2 {
        let Ok(cur) = system::read(paths::SCONFIG).parse::<i32>() else { return true };
        let target = Stock::settle(cur);
        let alt = stock.alternate(target).to_string();
        let _ = fs::write(paths::SCONFIG, &alt);
        sleep(Duration::from_millis(800));
        let before = decrypt_mtime();
        // 期间系统已切换到其他场景时不再写回，避免覆盖系统的选择
        if system::read(paths::SCONFIG) == alt {
            let _ = fs::write(paths::SCONFIG, target.to_string());
        }
        for _ in 0..20 {
            sleep(Duration::from_millis(100));
            let scene = stock.scene_for(system::sconfig());
            let expect = plain.get(&scene).or_else(|| stock.scenes.get(&scene));
            if expect.is_some_and(|t| t.trim() == system::read(paths::DECRYPT_TXT)) {
                return true;
            }
        }
        // 内容不完全一致（例如厂商格式差异）时，确已重新加载且能够解析也视为有效；
        // 文件未更新说明 mi_thermald 没有响应场景切换，仍在使用旧配置
        parsed = decrypt_mtime() != before && system::read(paths::DECRYPT_TXT).starts_with('[');
    }
    parsed
}

#[derive(Default)]
pub struct Outcome {
    pub count: usize,
}

/// 使 /data/vendor/thermal/config 与给定的明文集合一致；空集合即恢复官方
pub fn sync(plain: &BTreeMap<String, String>, stock: &Stock, immutable: bool) -> Result<Outcome> {
    let old = installed();
    let mut changed = STALE.load(Ordering::SeqCst);
    for name in old.iter().filter(|n| !plain.contains_key(*n)) {
        remove_one(name);
        changed = true;
    }
    fs::create_dir_all(paths::CFG_DIR)?;
    for (name, text) in plain {
        let bytes = crypto::encrypt(text.as_bytes());
        let dst = format!("{}/{name}", paths::CFG_DIR);
        let ours = old.contains(name);
        if ours && fs::read(&dst).map(|b| b == bytes).unwrap_or(false) {
            chattr(&dst, if immutable { "+i" } else { "-i" });
            continue;
        }
        write_one(name, &bytes, ours, immutable)?;
        changed = true;
    }
    let list: String = plain.keys().map(|k| format!("{k}\n")).collect();
    fs::write(paths::INSTALLED, list)?;
    if changed {
        let ok = reload(plain, stock);
        STALE.store(!ok, Ordering::SeqCst);
        if !ok && plain.is_empty() {
            bail!("mi_thermald 未重新加载官方温控，稍后重试");
        }
        if !ok {
            logln!("mi_thermald 未加载新配置，回滚为官方温控");
            for name in plain.keys() {
                remove_one(name);
            }
            fs::write(paths::INSTALLED, "")?;
            let restored = reload(&BTreeMap::new(), stock);
            STALE.store(!restored, Ordering::SeqCst);
            bail!("mi_thermald 未能加载生成的配置，{}", if restored { "已自动恢复官方温控" } else { "且官方温控尚未恢复，请重启设备" });
        }
    }
    Ok(Outcome { count: plain.len() })
}

/// 检查已安装文件是否被外部修改或删除
pub fn intact(plain: &BTreeMap<String, String>) -> bool {
    plain.iter().all(|(name, text)| fs::read(format!("{}/{name}", paths::CFG_DIR)).map(|b| b == crypto::encrypt(text.as_bytes())).unwrap_or(false))
}
