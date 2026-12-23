//! 把生成的配置加密写入 /data/vendor/thermal/config，并让 mi_thermald 重新加载

use crate::stock::Stock;
use crate::{crypto, logln, paths, system};
use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::CString;
use std::fs::{self, File};
use std::io::ErrorKind;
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

/// 写入临时文件后替换目标，始终生成新文件而不改写原文件
///
/// 新版内核（如 17 Pro Max 的 6.12）的 f2fs 会对带有 i 属性的文件启用只读缓存，清除该属性后
/// 仍拒绝以写方式打开原文件（EOPNOTSUPP），直到缓存被回收
fn replace(dst: &str, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = format!("{}/.mts_tmp", dst.rsplit_once('/').map_or(".", |p| p.0));
    let _ = fs::remove_file(&tmp);
    let done = fs::write(&tmp, bytes)
        .and_then(|_| {
            chown_system(&tmp);
            fs::set_permissions(&tmp, fs::Permissions::from_mode(0o644))
        })
        .and_then(|_| {
            label(&tmp);
            fs::rename(&tmp, dst)
        });
    if done.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    done
}

/// 移除覆盖文件，存在备份时还原备份
fn remove_one(name: &str) -> Result<()> {
    let dst = format!("{}/{name}", paths::CFG_DIR);
    chattr(&dst, "-i");
    let bak = format!("{}/{name}", paths::BACKUP);
    if let Ok(bytes) = fs::read(&bak) {
        replace(&dst, &bytes).with_context(|| format!("还原 {dst} 失败"))?;
        let _ = fs::remove_file(&bak);
        return Ok(());
    }
    match fs::remove_file(&dst) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e).with_context(|| format!("移除 {dst} 失败")),
        _ => Ok(()),
    }
}

fn write_one(name: &str, bytes: &[u8], ours: bool, immutable: bool) -> Result<()> {
    let dst = format!("{}/{name}", paths::CFG_DIR);
    chattr(&dst, "-i");
    if !ours && fs::metadata(&dst).is_ok() {
        fs::create_dir_all(paths::BACKUP)?;
        let bak = format!("{}/{name}", paths::BACKUP);
        if fs::metadata(&bak).is_err() {
            fs::copy(&dst, &bak).with_context(|| format!("备份 {dst} 失败"))?;
        }
    }
    replace(&dst, bytes).with_context(|| format!("写入 {dst} 失败"))?;
    if immutable {
        chattr(&dst, "+i");
    }
    Ok(())
}

fn save_installed<'a>(names: impl IntoIterator<Item = &'a String>) -> Result<()> {
    let list: String = names.into_iter().map(|k| format!("{k}\n")).collect();
    fs::write(paths::INSTALLED, list)?;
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

/// 当前是否确为官方温控：没有遗留的覆盖文件，且 mi_thermald 已重新加载
pub fn is_stock() -> bool {
    installed().is_empty() && !STALE.load(Ordering::SeqCst)
}

/// 移除全部覆盖文件并恢复官方温控，返回后缀说明；未能移除的文件保留在清单中，供下次重试
fn rollback(names: &BTreeSet<String>, stock: &Stock) -> &'static str {
    let left: Vec<&String> = names.iter().filter(|n| remove_one(n).is_err()).collect();
    let saved = save_installed(left.iter().copied()).is_ok();
    let restored = reload(&BTreeMap::new(), stock) && left.is_empty() && saved;
    STALE.store(!restored, Ordering::SeqCst);
    if restored { "已自动恢复官方温控" } else { "且官方温控尚未恢复，稍后重试" }
}

/// 使 /data/vendor/thermal/config 与给定的明文集合一致；空集合即恢复官方
pub fn sync(plain: &BTreeMap<String, String>, stock: &Stock, immutable: bool) -> Result<Outcome> {
    let old: BTreeSet<String> = installed().into_iter().collect();
    let mut changed = STALE.load(Ordering::SeqCst);
    // 由本模块写入、失败时需要移除的文件
    let mut ours = old.clone();
    let mut failed = None;
    for name in old.iter().filter(|n| !plain.contains_key(*n)) {
        changed = true;
        match remove_one(name) {
            Ok(()) => {
                ours.remove(name);
            }
            Err(e) => failed = Some(e),
        }
    }
    fs::create_dir_all(paths::CFG_DIR)?;
    for (name, text) in plain {
        if failed.is_some() {
            break;
        }
        let bytes = crypto::encrypt(text.as_bytes());
        let dst = format!("{}/{name}", paths::CFG_DIR);
        let own = old.contains(name);
        if own && fs::read(&dst).map(|b| b == bytes).unwrap_or(false) {
            chattr(&dst, if immutable { "+i" } else { "-i" });
            continue;
        }
        changed = true;
        match write_one(name, &bytes, own, immutable) {
            Ok(()) => {
                ours.insert(name.clone());
            }
            Err(e) => failed = Some(e),
        }
    }
    // 中途失败时不保留新旧混合的配置，全部恢复为官方
    if let Some(e) = failed {
        bail!("{e:#}，{}", rollback(&ours, stock));
    }
    save_installed(&ours)?;
    if changed {
        let ok = reload(plain, stock);
        STALE.store(!ok, Ordering::SeqCst);
        if !ok && plain.is_empty() {
            bail!("mi_thermald 未重新加载官方温控，稍后重试");
        }
        if !ok {
            logln!("mi_thermald 未加载新配置，回滚为官方温控");
            bail!("mi_thermald 未能加载生成的配置，{}", rollback(&ours, stock));
        }
    }
    Ok(Outcome { count: plain.len() })
}

/// 检查已安装文件是否被外部修改或删除
pub fn intact(plain: &BTreeMap<String, String>) -> bool {
    plain.iter().all(|(name, text)| fs::read(format!("{}/{name}", paths::CFG_DIR)).map(|b| b == crypto::encrypt(text.as_bytes())).unwrap_or(false))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    #[test]
    fn replace_creates_new_file() {
        let dir = std::env::temp_dir().join(format!("mts_replace_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let dst = dir.join("a.conf").to_string_lossy().into_owned();
        replace(&dst, b"one").unwrap();
        // 保持原文件打开，确认替换后原内容不变，即没有改写原文件
        let old = File::open(&dst).unwrap();
        replace(&dst, b"two").unwrap();
        assert_ne!(old.metadata().unwrap().ino(), fs::metadata(&dst).unwrap().ino());
        assert_eq!(std::io::read_to_string(old).unwrap(), "one");
        assert_eq!(fs::read(&dst).unwrap(), b"two");
        // 失败时不遗留临时文件
        let busy = dir.join("d");
        fs::create_dir_all(busy.join("x")).unwrap();
        assert!(replace(&busy.to_string_lossy(), b"three").is_err());
        assert!(!dir.join(".mts_tmp").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
