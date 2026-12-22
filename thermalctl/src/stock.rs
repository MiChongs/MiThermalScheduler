//! 读取并解密系统自带的场景配置与场景映射表

use crate::{conf, crypto};
use anyhow::{Result, bail};
use std::collections::BTreeMap;
use std::fs;

const DIRS: &[&str] = &["/odm/etc", "/vendor/etc"];

pub struct Stock {
    /// sconfig 数值 -> 场景文件名
    pub map: BTreeMap<i32, String>,
    /// 场景文件名 -> 解密后的官方配置
    pub scenes: BTreeMap<String, String>,
    /// 日常场景文件名，作为其他场景的参照
    pub normal: String,
    prefixes: Vec<String>,
}

const NORMAL: &str = "thermal-normal.conf";

pub fn is_scene_file(name: &str) -> bool {
    name.starts_with("thermal-")
        && name.ends_with(".conf")
        && !name.ends_with("map.conf")
        && name != "thermal-engine.conf"
        && !["demo-ind", "chg-only", "boost"].iter().any(|x| name.contains(x))
}

pub fn scene_id(file: &str) -> &str {
    file.trim_start_matches("thermal-").trim_end_matches(".conf")
}

pub fn scene_label(file: &str) -> String {
    let mut id = scene_id(file);
    let mut tags = Vec::new();
    for (pre, tag) in [("iec-", "IEC"), ("l18a-", "L18A"), ("per-", "性能模式"), ("hp-", "高性能")] {
        if let Some(rest) = id.strip_prefix(pre) {
            id = rest;
            tags.push(tag);
        }
    }
    if let Some(rest) = id.strip_suffix("-unfold") {
        id = rest;
        tags.push("展开");
    }
    let base = match id {
        "normal" => "日常",
        "huanji" => "换机",
        "abnormal" => "异常",
        "nightvideo" => "夜景视频",
        "dolbyvision" => "杜比视界",
        "phone" => "通话",
        "nolimits" => "无限制",
        "class0" => "重载应用",
        "youtube" => "YouTube",
        "arvr" => "AR / VR",
        "navigation" => "导航",
        "video" => "视频播放",
        "demo" => "演示",
        "videochat" => "视频通话",
        "camera" => "相机",
        "4k" => "4K 录像",
        "tgame" => "游戏（T）",
        "mgame" => "游戏（M）",
        "cgame" => "游戏（C）",
        "sphone" => "通话（S）",
        "yuanshen" => "原神",
        "xingtie" => "星穹铁道",
        "highfps" => "高帧率",
        "cclassvideo" => "视频（C）",
        "cmgame" => "游戏（CM）",
        "cyuanshen" => "原神（C）",
        "8k" => "8K 录像",
        "sptm" => "SPTM",
        "charge" => "充电",
        "recharge" => "充电（Recharge）",
        "speedometer" => "Speedometer",
        other => other,
    };
    if tags.is_empty() { base.to_string() } else { format!("{base}（{}）", tags.join("，")) }
}

fn read_encrypted(name: &str) -> Option<String> {
    for dir in DIRS {
        if let Ok(bytes) = fs::read(format!("{dir}/{name}")) {
            return crypto::decrypt_text(&bytes).ok();
        }
    }
    None
}

/// 场景映射表：mi_thermald 按硬件版本（ro.boot.hwversion）在 region-map 中查找专用映射表，
/// 未匹配时依次使用 thermal-odm-map.conf 与 thermal-map.conf
fn read_map() -> String {
    let region = read_encrypted("thermal-region-map.conf").and_then(|t| region_map(&t, &crate::system::getprop("ro.boot.hwversion")));
    region
        .and_then(|f| read_encrypted(&f))
        .or_else(|| read_encrypted("thermal-odm-map.conf"))
        .or_else(|| read_encrypted("thermal-map.conf"))
        .unwrap_or_default()
}

fn region_map(text: &str, hwversion: &str) -> Option<String> {
    text.lines().filter_map(|l| l.trim().split_once(':')).find(|(v, _)| !hwversion.is_empty() && v.trim() == hwversion).map(|(_, f)| f.trim().to_string())
}

fn parse_map(text: &str) -> BTreeMap<i32, String> {
    text.lines()
        .filter_map(|line| {
            let (n, f) = line.trim().trim_start_matches('[').trim_end_matches(']').split_once(':')?;
            Some((n.trim().parse().ok()?, f.trim().to_string()))
        })
        .collect()
}

impl Stock {
    pub fn load() -> Result<Stock> {
        let mut names: Vec<String> = Vec::new();
        for dir in DIRS {
            if let Ok(rd) = fs::read_dir(dir) {
                for e in rd.flatten() {
                    let n = e.file_name().to_string_lossy().into_owned();
                    if is_scene_file(&n) && !names.contains(&n) {
                        names.push(n);
                    }
                }
            }
        }
        let mut scenes = BTreeMap::new();
        for n in names {
            if let Some(text) = read_encrypted(&n) {
                if text.trim_start().starts_with('[') {
                    scenes.insert(n, text);
                }
            }
        }
        let stock = Stock::from_parts(parse_map(&read_map()), scenes);
        if !stock.scenes.contains_key(&stock.normal) {
            bail!("未找到可解密的 {}，设备不受支持", stock.normal);
        }
        Ok(stock)
    }

    pub fn from_parts(map: BTreeMap<i32, String>, scenes: BTreeMap<String, String>) -> Stock {
        let normal = map.get(&0).filter(|f| scenes.contains_key(*f)).cloned().unwrap_or_else(|| NORMAL.to_string());
        // 部分机型（如 12S）的日常场景规则同样带有 NORMAL- 前缀
        let mut prefixes: Vec<String> = scenes.keys().map(|f| scene_id(f).to_uppercase()).collect();
        prefixes.push("NORMAL".into());
        prefixes.sort_by_key(|p| std::cmp::Reverse(p.len()));
        prefixes.dedup();
        Stock { map, scenes, normal, prefixes }
    }

    /// 去掉段名中的场景前缀，例如 TGAME-SS-CPU7 -> SS-CPU7、NORMAL-SS-CPU7 -> SS-CPU7
    pub fn base_name(&self, name: &str) -> String {
        let upper = name.to_uppercase();
        for p in &self.prefixes {
            if upper.len() > p.len() + 1 && upper.starts_with(p.as_str()) && upper.as_bytes()[p.len()] == b'-' {
                return name[p.len() + 1..].to_string();
            }
        }
        name.to_string()
    }

    pub fn scene_for(&self, sconfig: i32) -> String {
        self.map
            .get(&sconfig)
            .filter(|f| self.scenes.contains_key(*f))
            .cloned()
            .unwrap_or_else(|| self.normal.clone())
    }

    pub fn sections(&self, file: &str) -> Vec<conf::Section> {
        self.scenes.get(file).map(|t| conf::parse(t)).unwrap_or_default()
    }

    /// 重载后应写回的场景号。开机后系统尚未设置场景时 sconfig 为 -1，mi_thermald 会忽略写入的 -1，
    /// 写回后将停留在切换用的场景，因此改为写入日常场景 0
    pub fn settle(sconfig: i32) -> i32 {
        sconfig.max(0)
    }

    /// 与指定 sconfig 加载不同场景的另一个 sconfig，用于触发 mi_thermald 重新加载
    pub fn alternate(&self, sconfig: i32) -> i32 {
        let cur = self.scene_for(sconfig);
        let other = |n: &i32| *n != sconfig && self.scene_for(*n) != cur;
        [0, 7].into_iter().find(other).or_else(|| self.map.keys().copied().find(other)).unwrap_or(if sconfig == 0 { 7 } else { 0 })
    }

    /// 日常场景中控制指定设备的规则
    pub fn normal_rule(&self, device: &str) -> Option<conf::Section> {
        self.sections(&self.normal).into_iter().find(|s| conf::is_policy(s) && s.devices().contains(&device))
    }

    /// 整机温控传感器：日常场景中被引用最多的虚拟传感器（多数机型为 VIRTUAL-SENSOR0，
    /// 部分新机型为 VIRTUAL-SENSOR-FORMULA）
    pub fn main_sensor(&self) -> Option<String> {
        let mut count: BTreeMap<String, usize> = BTreeMap::new();
        for s in self.sections(&self.normal) {
            if let Some(n) = s.first("sensor").filter(|n| n.starts_with("VIRTUAL")) {
                *count.entry(n.to_string()).or_default() += 1;
            }
        }
        count.into_iter().max_by_key(|(_, n)| *n).map(|(s, _)| s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stock(map: &str, scenes: &[(&str, &str)]) -> Stock {
        Stock::from_parts(parse_map(map), scenes.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect())
    }

    #[test]
    fn base_names() {
        let s = stock("[0:thermal-normal.conf]", &[("thermal-normal.conf", ""), ("thermal-per-normal.conf", ""), ("thermal-tgame.conf", "")]);
        for n in ["NORMAL-SS-CPU4", "PER-NORMAL-SS-CPU4", "TGAME-SS-CPU4", "SS-CPU4"] {
            assert_eq!(s.base_name(n), "SS-CPU4", "{n}");
        }
    }

    #[test]
    fn region_and_alternate() {
        let region = "5.9.9:thermal-l18a-map.conf\n4.22.0:thermal-odm-in-map.conf";
        assert_eq!(region_map(region, "5.9.9").as_deref(), Some("thermal-l18a-map.conf"));
        assert_eq!(region_map(region, "11.9.0"), None);
        assert_eq!(region_map(region, ""), None);
        // 7 未映射到独立场景时改用其他场景
        let s = stock("[0:thermal-normal.conf]\n[9:thermal-tgame.conf]", &[("thermal-normal.conf", ""), ("thermal-tgame.conf", "")]);
        assert_eq!(s.alternate(0), 9);
        assert_eq!(s.alternate(9), 0);
        // 开机后的 -1 改为写回日常场景，且切换用的场景与其不同
        assert_eq!((Stock::settle(0), Stock::settle(9), Stock::settle(-1)), (0, 9, 0));
        assert_eq!(s.alternate(Stock::settle(-1)), 9);
    }
}
