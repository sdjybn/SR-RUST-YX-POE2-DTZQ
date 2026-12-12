#![allow(non_snake_case)]

use serde::Serialize;
use tauri::State;

use crate::状态::{应用状态, 目标窗口};

#[derive(Serialize, Clone)]
pub struct 覆盖状态 {
    pub 运行中: bool,
    pub 已连接: bool,
    pub 说明: String,
    pub 格宽: i64,
    pub 格高: i64,
    pub 玩家格: Option<(i64, i64)>,
    pub 目标标题: String,
    pub 目标进程号: u32,
    pub 目标有效: bool,
    pub 透明度: u8,
}

/// 给界面的窗口条目（L1 不引 serde，这里做一次转换）
#[derive(Serialize, Clone)]
pub struct 窗口选项 {
    pub 标题: String,
    pub pid: u32,
    pub hwnd: isize,
}

#[tauri::command]
pub fn 列举窗口() -> Vec<窗口选项> {
    l1_tools::列举窗口()
        .into_iter()
        .map(|条目| 窗口选项 {
            标题: 条目.标题,
            pid: 条目.pid,
            hwnd: 条目.hwnd,
        })
        .collect()
}

#[tauri::command]
pub fn 读取目标窗口(状态: State<应用状态>) -> Option<目标窗口> {
    状态.当前目标()
}

#[tauri::command]
pub fn 设置目标窗口(
    状态: State<应用状态>, 窗口句柄: isize
) -> Result<目标窗口, String> {
    let 条目 = l1_tools::列举窗口()
        .into_iter()
        .find(|条目| 条目.hwnd == 窗口句柄)
        .ok_or_else(|| "目标窗口已失效，请重新选择".to_string())?;
    let 新目标 = 目标窗口 {
        标题: 条目.标题,
        进程名: "PathOfExile.exe".to_string(),
        pid: 条目.pid,
        hwnd: 条目.hwnd,
    };
    状态.绑定目标(新目标.clone())?;
    Ok(新目标)
}

#[tauri::command]
pub fn 启动覆盖层(
    状态: State<应用状态>, 窗口: tauri::WebviewWindow
) -> Result<(), String> {
    if 状态.覆盖在跑() {
        return Ok(());
    }
    let 目标 = 状态
        .当前目标()
        .ok_or_else(|| "还没有选择目标程序".to_string())?;
    if !l1_tools::窗口是否有效(目标.hwnd) {
        return Err("目标窗口已关闭，请重新选择".to_string());
    }
    let 透明度 = 状态.透明度.load(std::sync::atomic::Ordering::Relaxed);
    let 软件窗口 = 窗口.hwnd().map(|h| h.0 as isize).unwrap_or(0);
    let 服务 = l3_command::覆盖服务::启动(
        目标.pid,
        目标.hwnd,
        l3_command::默认窗口类名,
        透明度,
        软件窗口,
    )?;
    if let Ok(配色) = 状态.配色.lock() {
        服务.设置配色(*配色);
    }
    if let Ok(图层) = 状态.图层.lock() {
        服务.设置图层(*图层);
    }
    if let Ok(百分比) = 状态.百分比.lock() {
        服务.设置百分比(*百分比);
    }
    if let Ok(表) = 状态.透明度表.lock() {
        服务.设置透明度表(*表);
    }
    if let Ok(mut 槽) = 状态.服务.lock() {
        *槽 = Some(服务);
    }
    Ok(())
}

/// 界面传上来的每层透明度
#[derive(serde::Deserialize, Clone)]
pub struct 透明度组 {
    pub 道路: u8,
    pub 墙体: u8,
    pub 玩家: u8,
    pub 怪物: u8,
    pub 稀有: u8,
    pub 传奇: u8,
    pub 尸体: u8,
    pub 宝箱: u8,
    pub 其他实体: u8,
}

#[tauri::command]
pub fn 设置透明度表(状态: State<应用状态>, 表: 透明度组) -> Result<(), String> {
    let 新 = l3_command::图层透明度 {
        道路: 表.道路,
        墙体: 表.墙体,
        玩家: 表.玩家,
        怪物: 表.怪物,
        稀有: 表.稀有,
        传奇: 表.传奇,
        尸体: 表.尸体,
        宝箱: 表.宝箱,
        其他实体: 表.其他实体,
    };
    if let Ok(mut 存) = 状态.透明度表.lock() {
        *存 = 新;
    }
    if let Ok(服务) = 状态.服务.lock() {
        if let Some(服务) = 服务.as_ref() {
            服务.设置透明度表(新);
        }
    }
    Ok(())
}

/// 界面传上来的图层开关
#[derive(serde::Deserialize, Clone)]
pub struct 图层组 {
    pub 道路: bool,
    pub 墙体: bool,
    pub 玩家: bool,
    pub 怪物: bool,
    pub 稀有: bool,
    pub 传奇: bool,
    pub 尸体: bool,
    pub 宝箱: bool,
    pub 其他实体: bool,
}

#[tauri::command]
pub fn 设置图层(状态: State<应用状态>, 图层: 图层组) -> Result<(), String> {
    let 新 = l3_command::图层开关 {
        道路: 图层.道路,
        墙体: 图层.墙体,
        玩家: 图层.玩家,
        怪物: 图层.怪物,
        稀有: 图层.稀有,
        传奇: 图层.传奇,
        尸体: 图层.尸体,
        宝箱: 图层.宝箱,
        其他实体: 图层.其他实体,
    };
    if let Ok(mut 存) = 状态.图层.lock() {
        *存 = 新;
    }
    if let Ok(服务) = 状态.服务.lock() {
        if let Some(服务) = 服务.as_ref() {
            服务.设置图层(新);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn 设置百分比(状态: State<应用状态>, percent: f64) -> Result<(), String> {
    let 值 = percent.clamp(20.0, 400.0);
    if let Ok(mut 存) = 状态.百分比.lock() {
        *存 = 值;
    }
    if let Ok(服务) = 状态.服务.lock() {
        if let Some(服务) = 服务.as_ref() {
            服务.设置百分比(值);
        }
    }
    Ok(())
}

/// 界面传上来的配色（"#RRGGBB"）
#[derive(serde::Deserialize, Clone)]
pub struct 颜色组 {
    pub 道路: String,
    pub 墙体: String,
    pub 玩家: String,
    pub 怪物: String,
    pub 稀有: String,
    pub 传奇: String,
    pub 尸体: String,
    pub 宝箱: String,
    pub 其他实体: String,
}

#[tauri::command]
pub fn 设置配色(状态: State<应用状态>, 颜色: 颜色组) -> Result<(), String> {
    let 默认 = l3_command::配色::默认();
    let 新配色 = l3_command::配色 {
        道路: l3_command::配色::从十六进制(&颜色.道路, 默认.道路),
        墙体: l3_command::配色::从十六进制(&颜色.墙体, 默认.墙体),
        玩家: l3_command::配色::从十六进制(&颜色.玩家, 默认.玩家),
        怪物: l3_command::配色::从十六进制(&颜色.怪物, 默认.怪物),
        稀有: l3_command::配色::从十六进制(&颜色.稀有, 默认.稀有),
        传奇: l3_command::配色::从十六进制(&颜色.传奇, 默认.传奇),
        尸体: l3_command::配色::从十六进制(&颜色.尸体, 默认.尸体),
        宝箱: l3_command::配色::从十六进制(&颜色.宝箱, 默认.宝箱),
        其他实体: l3_command::配色::从十六进制(&颜色.其他实体, 默认.其他实体),
    };
    if let Ok(mut 存) = 状态.配色.lock() {
        *存 = 新配色;
    }
    if let Ok(服务) = 状态.服务.lock() {
        if let Some(服务) = 服务.as_ref() {
            服务.设置配色(新配色);
        }
    }
    Ok(())
}

/// 调缩放（屏幕像素/格），跑着立即生效
#[tauri::command]
pub fn 设置缩放(状态: State<应用状态>, level: f64) -> Result<(), String> {
    设置百分比(状态, level)
}

/// 调覆盖层整体透明度（0~255）。窗口在跑就立刻生效，没跑就记下来，下次启动用
#[tauri::command]
pub fn 设置透明度(状态: State<应用状态>, alpha: u8) -> Result<(), String> {
    状态
        .透明度
        .store(alpha, std::sync::atomic::Ordering::Relaxed);
    let mut 已应用 = false;
    if let Ok(服务) = 状态.服务.lock() {
        if let Some(服务) = 服务.as_ref() {
            服务.设置透明度(alpha);
            已应用 = true;
        }
    }
    记一行(format!("设置透明度 alpha={alpha} 已应用={已应用}"));
    Ok(())
}

/// 简单落地日志（排查 IPC/生效问题用）
fn 记一行(文本: String) {
    use std::io::Write;
    let Some(基) = std::env::var("APPDATA").ok() else {
        return;
    };
    let 路径 = format!("{基}\\dtzq\\界面命令.log");
    let _ = std::fs::create_dir_all(format!("{基}\\dtzq"));
    if let Ok(mut 文件) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(路径)
    {
        let _ = writeln!(文件, "{文本}");
    }
}

#[tauri::command]
pub fn 停止覆盖层(状态: State<应用状态>) -> Result<(), String> {
    状态.停止覆盖();
    Ok(())
}

#[tauri::command]
pub fn 读取覆盖状态(状态: State<应用状态>) -> 覆盖状态 {
    let 目标 = 状态.当前目标();
    let 目标有效 = 目标
        .as_ref()
        .map(|t| l1_tools::窗口是否有效(t.hwnd))
        .unwrap_or(false);
    let 快照 = 状态
        .服务
        .lock()
        .ok()
        .and_then(|服务| 服务.as_ref().map(|s| s.快照()));
    match 快照 {
        Some(快照) => 覆盖状态 {
            运行中: 快照.运行中,
            已连接: 快照.已连接,
            说明: 快照.说明,
            格宽: 快照.格宽,
            格高: 快照.格高,
            玩家格: 快照.玩家格,
            目标标题: 目标.as_ref().map(|t| t.标题.clone()).unwrap_or_default(),
            目标进程号: 目标.as_ref().map(|t| t.pid).unwrap_or(0),
            目标有效,
            透明度: 状态.透明度.load(std::sync::atomic::Ordering::Relaxed),
        },
        None => 覆盖状态 {
            运行中: false,
            已连接: false,
            说明: "未启动".to_string(),
            格宽: 0,
            格高: 0,
            玩家格: None,
            目标标题: 目标.as_ref().map(|t| t.标题.clone()).unwrap_or_default(),
            目标进程号: target_pid(&目标),
            目标有效,
            透明度: 状态.透明度.load(std::sync::atomic::Ordering::Relaxed),
        },
    }
}

fn target_pid(目标: &Option<目标窗口>) -> u32 {
    目标.as_ref().map(|t| t.pid).unwrap_or(0)
}

pub fn 构建处理器() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        列举窗口,
        读取目标窗口,
        设置目标窗口,
        启动覆盖层,
        停止覆盖层,
        设置透明度,
        设置配色,
        设置缩放,
        设置百分比,
        设置图层,
        设置透明度表,
        读取覆盖状态
    ]
}
