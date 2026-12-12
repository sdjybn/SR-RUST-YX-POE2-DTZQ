#![allow(non_snake_case)]

use serde::Serialize;
use tauri::State;

use crate::状态::{取锁, 应用状态, 目标窗口};

/// 给界面看的运行状态。配色/图层/透明度不再回传：它们是「界面下发」的单向配置，
/// 唯一真源在 L3（`l3_command::配色` 等），界面不要另存一份。
#[derive(Serialize, Clone)]
pub struct 覆盖状态 {
    pub 运行中: bool,
    pub 已连接: bool,
    /// 连接/读取失败的原因（界面可展示）
    pub 说明: String,
    pub 格宽: i64,
    pub 格高: i64,
    pub 玩家格: Option<(i64, i64)>,
    pub 目标标题: String,
    pub 目标进程号: u32,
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
pub fn 设置目标窗口(
    状态: State<应用状态>, 窗口句柄: isize
) -> Result<目标窗口, String> {
    // 覆盖层把 pid/hwnd 固化在启动那一刻；运行中换目标只会让画面跟旧进程，
    // 而状态区显示新目标 —— 所以直接拒绝，而不是假装切换成功。
    if 状态.覆盖在跑() {
        return Err("覆盖层正在运行，请先停止再切换目标程序".to_string());
    }
    let 条目 = l1_tools::列举窗口()
        .into_iter()
        .find(|条目| 条目.hwnd == 窗口句柄)
        .ok_or_else(|| "目标窗口已失效，请重新选择".to_string())?;
    let 新目标 = 目标窗口 {
        标题: 条目.标题,
        pid: 条目.pid,
        hwnd: 条目.hwnd,
    };
    状态.绑定目标(新目标.clone())?;
    Ok(新目标)
}

/// 把界面已下发的配置应用到刚起来的服务上（顺序无关，各自只碰自己的字段）
fn 下发配置(状态: &应用状态, 服务: &l3_command::覆盖服务) {
    服务.设置配色(*取锁(&状态.配色));
    服务.设置图层(*取锁(&状态.图层));
    服务.设置百分比(*取锁(&状态.百分比));
    服务.设置透明度表(*取锁(&状态.透明度表));
    服务.设置纵向压缩(*取锁(&状态.纵向压缩));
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
    下发配置(&状态, &服务);
    *取锁(&状态.服务) = Some(服务);
    Ok(())
}

#[tauri::command]
pub fn 停止覆盖层(状态: State<应用状态>) -> Result<(), String> {
    状态.停止覆盖();
    Ok(())
}

#[tauri::command]
pub fn 设置透明度表(
    状态: State<应用状态>, 表: l3_command::图层透明度
) -> Result<(), String> {
    *取锁(&状态.透明度表) = 表;
    if let Some(服务) = 取锁(&状态.服务).as_ref() {
        服务.设置透明度表(表);
    }
    Ok(())
}

#[tauri::command]
pub fn 设置图层(
    状态: State<应用状态>, 图层: l3_command::图层开关
) -> Result<(), String> {
    *取锁(&状态.图层) = 图层;
    if let Some(服务) = 取锁(&状态.服务).as_ref() {
        服务.设置图层(图层);
    }
    Ok(())
}

/// 缩放百分比：区间与默认值都取 L3 的常量，界面滑杆区间不再另写一套
/// 纵向压缩比：1.0 = 不压缩（看起来纵向拉长）。实机调到「看着正」即可。
#[tauri::command]
pub fn 设置纵向压缩(状态: State<应用状态>, 压缩: f64) -> Result<(), String> {
    let 值 = 压缩.clamp(0.20, 1.50);
    *取锁(&状态.纵向压缩) = 值;
    if let Some(服务) = 取锁(&状态.服务).as_ref() {
        服务.设置纵向压缩(值);
    }
    Ok(())
}

#[tauri::command]
pub fn 设置百分比(状态: State<应用状态>, percent: f64) -> Result<(), String> {
    let 值 = percent.clamp(l3_command::最小百分比, l3_command::最大百分比);
    *取锁(&状态.百分比) = 值;
    if let Some(服务) = 取锁(&状态.服务).as_ref() {
        服务.设置百分比(值);
    }
    Ok(())
}

/// 配色：直接吃 L3 的 `配色`（serde 会把 "#RRGGBB" 转成 COLORREF，格式不对就报错）
#[tauri::command]
pub fn 设置配色(状态: State<应用状态>, 颜色: l3_command::配色) -> Result<(), String> {
    *取锁(&状态.配色) = 颜色;
    if let Some(服务) = 取锁(&状态.服务).as_ref() {
        服务.设置配色(颜色);
    }
    Ok(())
}

/// 界面初值：全部取自 L3 默认值。前端不再硬编码一份，避免两边漂移
/// （此前 TS 里写死 #404040/道路填充开/透明度 110，会把 Rust 的新默认值覆盖掉）。
#[derive(Serialize, Clone)]
pub struct 默认配置 {
    pub 配色: l3_command::配色,
    pub 图层: l3_command::图层开关,
    pub 透明度表: l3_command::图层透明度,
    pub 百分比: f64,
    pub 最小百分比: f64,
    pub 最大百分比: f64,
    pub 纵向压缩: f64,
}

#[tauri::command]
pub fn 读取默认配置() -> 默认配置 {
    默认配置 {
        配色: l3_command::配色::默认(),
        图层: l3_command::图层开关::默认(),
        透明度表: l3_command::图层透明度::默认(),
        百分比: l3_command::默认百分比,
        最小百分比: l3_command::最小百分比,
        最大百分比: l3_command::最大百分比,
        纵向压缩: l3_command::默认纵向压缩,
    }
}

#[tauri::command]
pub fn 读取覆盖状态(状态: State<应用状态>) -> 覆盖状态 {
    let 目标 = 状态.当前目标();
    let 标题 = 目标.as_ref().map(|t| t.标题.clone()).unwrap_or_default();
    let 进程号 = 目标.as_ref().map(|t| t.pid).unwrap_or(0);
    let 快照 = 取锁(&状态.服务).as_ref().map(|s| s.快照());
    match 快照 {
        Some(快照) => 覆盖状态 {
            运行中: 快照.运行中,
            已连接: 快照.已连接,
            说明: 快照.说明,
            格宽: 快照.格宽,
            格高: 快照.格高,
            玩家格: 快照.玩家格,
            目标标题: 标题,
            目标进程号: 进程号,
        },
        None => 覆盖状态 {
            运行中: false,
            已连接: false,
            说明: "未启动".to_string(),
            格宽: 0,
            格高: 0,
            玩家格: None,
            目标标题: 标题,
            目标进程号: 进程号,
        },
    }
}

pub fn 构建处理器() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        列举窗口,
        读取默认配置,
        设置目标窗口,
        启动覆盖层,
        停止覆盖层,
        设置配色,
        设置百分比,
        设置纵向压缩,
        设置图层,
        设置透明度表,
        读取覆盖状态
    ]
}
