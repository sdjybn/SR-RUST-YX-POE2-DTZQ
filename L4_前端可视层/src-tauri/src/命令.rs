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
pub fn 设置目标窗口(状态: State<应用状态>, 窗口句柄: isize) -> Result<目标窗口, String> {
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
pub fn 启动覆盖层(状态: State<应用状态>) -> Result<(), String> {
    if 状态.覆盖在跑() {
        return Ok(());
    }
    let 目标 = 状态
        .当前目标()
        .ok_or_else(|| "还没有选择目标程序".to_string())?;
    if !l1_tools::窗口是否有效(目标.hwnd) {
        return Err("目标窗口已关闭，请重新选择".to_string());
    }
    let 服务 = l3_command::覆盖服务::启动(目标.pid, 目标.hwnd, l3_command::默认窗口类名)?;
    服务.设置透明度(状态.透明度.load(std::sync::atomic::Ordering::Relaxed));
    if let Ok(mut 槽) = 状态.服务.lock() {
        *槽 = Some(服务);
    }
    Ok(())
}

/// 调覆盖层整体透明度（0~255）。窗口在跑就立刻生效，没跑就记下来，下次启动用
#[tauri::command]
pub fn 设置透明度(状态: State<应用状态>, 透明度: u8) -> Result<(), String> {
    状态
        .透明度
        .store(透明度, std::sync::atomic::Ordering::Relaxed);
    if let Ok(服务) = 状态.服务.lock() {
        if let Some(服务) = 服务.as_ref() {
            服务.设置透明度(透明度);
        }
    }
    Ok(())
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
        读取覆盖状态
    ]
}