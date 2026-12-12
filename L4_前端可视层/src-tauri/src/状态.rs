#![allow(non_snake_case)]
//! 运行期共享状态

use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use l3_command::覆盖服务;

/// 绑定的目标程序（落盘，下次启动自动沿用）
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct 目标窗口 {
    pub 标题: String,
    pub 进程名: String,
    pub pid: u32,
    pub hwnd: isize,
}

pub struct 应用状态 {
    /// 覆盖层整体透明度（0~255），界面可调
    pub 透明度: std::sync::atomic::AtomicU8,
    /// 覆盖层配色（界面可调），启动时带上
    pub 配色: Mutex<l3_command::配色>,
    /// 图层开关（界面竖排勾选）
    pub 图层: Mutex<l3_command::图层开关>,
    /// 缩放百分比
    pub 百分比: Mutex<f64>,
    /// 每层透明度
    pub 透明度表: Mutex<l3_command::图层透明度>,
    pub 目标: Mutex<Option<目标窗口>>,
    pub 服务: Mutex<Option<覆盖服务>>,
    pub 配置路径: PathBuf,
}

impl 应用状态 {
    pub fn 新建(配置路径: PathBuf) -> Self {
        let 目标 = 读目标(&配置路径);
        Self {
            配色: Mutex::new(l3_command::配色::默认()),
            图层: Mutex::new(l3_command::图层开关::默认()),
            百分比: Mutex::new(100.0),
            透明度表: Mutex::new(l3_command::图层透明度::默认()),
            透明度: std::sync::atomic::AtomicU8::new(190),
            目标: Mutex::new(目标),
            服务: Mutex::new(None),
            配置路径,
        }
    }

    pub fn 当前目标(&self) -> Option<目标窗口> {
        self.目标.lock().ok().and_then(|g| g.clone())
    }

    pub fn 绑定目标(&self, 新目标: 目标窗口) -> Result<(), String> {
        let 文本 = serde_json::to_string_pretty(&新目标).map_err(|e| e.to_string())?;
        if let Some(目录) = self.配置路径.parent() {
            std::fs::create_dir_all(目录).map_err(|e| e.to_string())?;
        }
        std::fs::write(&self.配置路径, 文本).map_err(|e| e.to_string())?;
        if let Ok(mut 当前) = self.目标.lock() {
            *当前 = Some(新目标);
        }
        Ok(())
    }

    pub fn 停止覆盖(&self) -> bool {
        if let Ok(mut 服务) = self.服务.lock() {
            if let Some(mut 服务) = 服务.take() {
                服务.停止();
                return true;
            }
        }
        false
    }

    pub fn 覆盖在跑(&self) -> bool {
        self.服务
            .lock()
            .map(|g| g.is_some())
            .unwrap_or(false)
    }
}

fn 读目标(路径: &PathBuf) -> Option<目标窗口> {
    let 文本 = std::fs::read_to_string(路径).ok()?;
    let 目标: 目标窗口 = serde_json::from_str(&文本).ok()?;
    // 窗口还在就复用；不在了也不用它，界面会提示重新选
    Some(目标)
}