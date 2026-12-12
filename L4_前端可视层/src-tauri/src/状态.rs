#![allow(non_snake_case)]
//! 运行期共享状态

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use serde::{Deserialize, Serialize};

use l3_command::覆盖服务;

/// 取锁：即使有线程 panic 把 Mutex 毒化了，也要能继续工作。
///
/// 以前每处都写 `if let Ok(mut x) = m.lock()`，中毒后写入被静默丢弃、
/// 命令还返回 Ok(())，界面显示「设置成功」而实际没生效。
pub fn 取锁<T>(锁: &Mutex<T>) -> MutexGuard<'_, T> {
    锁.lock().unwrap_or_else(|中毒| 中毒.into_inner())
}

/// 绑定的目标程序（落盘，下次启动自动沿用）
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct 目标窗口 {
    pub 标题: String,
    pub pid: u32,
    pub hwnd: isize,
}

pub struct 应用状态 {
    /// 覆盖层整体透明度（0~255）
    pub 透明度: std::sync::atomic::AtomicU8,
    /// 覆盖层配色（界面可调），启动时带上
    pub 配色: Mutex<l3_command::配色>,
    /// 图层开关（界面竖排勾选）
    pub 图层: Mutex<l3_command::图层开关>,
    /// 缩放百分比（默认值与 L3 同源，不再各写一份）
    pub 百分比: Mutex<f64>,
    /// 每层透明度
    pub 透明度表: Mutex<l3_command::图层透明度>,
    /// 纵向压缩比（实机调「看着正」）
    pub 纵向压缩: Mutex<f64>,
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
            百分比: Mutex::new(l3_command::默认百分比),
            透明度表: Mutex::new(l3_command::图层透明度::默认()),
            纵向压缩: Mutex::new(l3_command::默认纵向压缩),
            透明度: std::sync::atomic::AtomicU8::new(190),
            目标: Mutex::new(目标),
            服务: Mutex::new(None),
            配置路径,
        }
    }

    pub fn 当前目标(&self) -> Option<目标窗口> {
        取锁(&self.目标).clone()
    }

    pub fn 绑定目标(&self, 新目标: 目标窗口) -> Result<(), String> {
        let 文本 = serde_json::to_string_pretty(&新目标).map_err(|e| e.to_string())?;
        if let Some(目录) = self.配置路径.parent() {
            std::fs::create_dir_all(目录).map_err(|e| e.to_string())?;
        }
        std::fs::write(&self.配置路径, 文本).map_err(|e| e.to_string())?;
        *取锁(&self.目标) = Some(新目标);
        Ok(())
    }

    /// 取出服务并在锁外停止（停止会 join 线程，不能持锁做）
    pub fn 停止覆盖(&self) -> bool {
        let 取出 = 取锁(&self.服务).take();
        match 取出 {
            Some(mut 服务) => {
                服务.停止();
                true
            }
            None => false,
        }
    }

    pub fn 覆盖在跑(&self) -> bool {
        取锁(&self.服务).is_some()
    }
}

fn 读目标(路径: &PathBuf) -> Option<目标窗口> {
    let 文本 = std::fs::read_to_string(路径).ok()?;
    // 这里不做窗口存活校验：窗口可能还没开、也可能已关闭。
    // 真实状态由 覆盖状态.目标有效 每次轮询现算（旧注释曾声称「窗口还在就复用」，与实现不符）
    serde_json::from_str(&文本).ok()
}
