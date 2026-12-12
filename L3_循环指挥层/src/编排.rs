#![allow(non_snake_case)]

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use l1_tools::{建覆盖层, 挂到窗口, 画十字, 贴位图, 写标签, 覆盖配置};
use l2_logic::{建掩码, 掩码图, 算跟随框, 算整图框};

use crate::热键;

pub const 走格色: u32 = 0x0044_CC66;
pub const 玩家色: u32 = 0x0022_2BFF;
pub const 默认缩放: f64 = 20.0;
pub const 缩放最小: f64 = 4.0;
pub const 缩放最大: f64 = 80.0;
pub const 偏移步长: i32 = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum 视图模式 {
    跟随玩家,
    整图,
}

impl 视图模式 {
    pub fn 名称(&self) -> &'static str {
        match self {
            视图模式::跟随玩家 => "跟随玩家",
            视图模式::整图 => "整图",
        }
    }
}

#[derive(Clone, Copy)]
pub struct 视图参数 {
    pub 模式: 视图模式,
    pub 缩放: f64,
    pub 偏移X: i32,
    pub 偏移Y: i32,
}

pub fn 默认视图参数() -> 视图参数 {
    视图参数 {
        模式: 视图模式::跟随玩家,
        缩放: 默认缩放,
        偏移X: 0,
        偏移Y: 0,
    }
}

pub struct 共享状态 {
    已连接: bool,
    说明: String,
    静态号: u64,
    图像: Option<Arc<掩码图>>,
    玩家像素: Option<(i32, i32)>,
    玩家格: Option<(i64, i64)>,
    格宽: i64,
    格高: i64,
}

impl 共享状态 {
    pub fn 新建() -> Self {
        Self {
            已连接: false,
            说明: "等待游戏".to_string(),
            静态号: 0,
            图像: None,
            玩家像素: None,
            玩家格: None,
            格宽: 0,
            格高: 0,
        }
    }
}

pub fn 取锁<T>(锁: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    锁.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn 一把读取(
    上次静态号: u64, 上次图像: Option<Arc<掩码图>>
) -> Result<共享状态, String> {
    let 游戏 = l1_tools::查找游戏进程()?;
    let 句柄 = 游戏.句柄();

    let 地形 = l1_tools::读地形(句柄)?;
    let 静态号 = 地形.网格基址
        ^ ((地形.格宽 as u64) << 20)
        ^ ((地形.格高 as u64) << 40)
        ^ (地形.可走字节.len() as u64);

    let 图像 = if 静态号 == 上次静态号 && 上次图像.is_some() {
        上次图像
    } else {
        Some(Arc::new(建掩码(
            地形.格宽,
            地形.格高,
            |x, y| 地形.可走值(x, y) == Some(0),
            走格色,
        )))
    };

    let 玩家格 = l1_tools::读玩家格(句柄, &地形).ok();
    let 玩家像素 = match (&图像, 玩家格) {
        (Some(图), Some((gx, gy))) => Some(图.投影.像素(gx as f64, gy as f64)),
        _ => None,
    };

    Ok(共享状态 {
        已连接: true,
        说明: "已连接".to_string(),
        静态号,
        图像,
        玩家像素,
        玩家格,
        格宽: 地形.格宽,
        格高: 地形.格高,
    })
}

pub fn 启动读取线程(共享: Arc<Mutex<共享状态>>) {
    thread::spawn(move || loop {
        let (上次号, 上次图) = {
            let 锁 = 取锁(&共享);
            (锁.静态号, 锁.图像.clone())
        };
        match 一把读取(上次号, 上次图) {
            Ok(新) => {
                let mut 锁 = 取锁(&共享);
                *锁 = 新;
            }
            Err(e) => {
                let mut 锁 = 取锁(&共享);
                锁.已连接 = false;
                锁.说明 = e;
            }
        }
        thread::sleep(Duration::from_millis(250));
    });
}

fn 说明文字(状态: &共享状态, 参数: &视图参数) -> String {
    if !状态.已连接 {
        return format!("POE2 地图增强 | 未连接: {}", 状态.说明);
    }
    let 玩家 = match 状态.玩家格 {
        Some((x, y)) => format!("玩家格({}, {})", x, y),
        None => "玩家格未读到".to_string(),
    };
    format!(
        "POE2 地图增强 | {} | 缩放 {:.0} 像素/格 | 偏移({}, {}) | {} | 格 {}x{} | 静态号 {:#x}",
        参数.模式.名称(),
        参数.缩放,
        参数.偏移X,
        参数.偏移Y,
        玩家,
        状态.格宽,
        状态.格高,
        状态.静态号
    )
}

pub fn 绘制(
    设备上下文: isize, 窗宽: i32, 窗高: i32, 状态: &共享状态, 参数: &视图参数
) {
    if let Some(图像) = &状态.图像 {
        let 框 = match 参数.模式 {
            视图模式::跟随玩家 => 状态.玩家像素.and_then(|锚| {
                算跟随框(
                    窗宽,
                    窗高,
                    图像.宽(),
                    图像.高(),
                    锚,
                    参数.缩放,
                    参数.偏移X,
                    参数.偏移Y,
                )
            }),
            视图模式::整图 => Some(算整图框(窗宽, 窗高, 图像.宽(), 图像.高())),
        };
        if let Some(框) = 框 {
            贴位图(
                设备上下文,
                图像.宽(),
                图像.高(),
                &图像.像素,
                (框.源左, 框.源上, 框.源宽, 框.源高),
                (框.目标左, 框.目标上, 框.目标宽, 框.目标高),
            );
        }
        if 参数.模式 == 视图模式::跟随玩家 {
            画十字(设备上下文, 窗宽, 窗高, 玩家色, 6, 1);
        }
    }
    写标签(设备上下文, 24, 56, &说明文字(状态, 参数), 18, 0x00FFFFFF, 0x0020_1414);
}

pub fn 运行(窗口类名: &str) -> Result<(), String> {
    let 游戏 = l1_tools::查找游戏进程()?;
    println!("游戏进程 pid={}", 游戏.进程ID());
    let 窗口句柄 = l1_tools::找游戏主窗口(游戏.进程ID())
        .ok_or_else(|| "没找到游戏主窗口".to_string())?;
    println!("游戏窗口句柄={窗口句柄:#x}");
    println!("热键: PageUp/PageDown 缩放 | 方向键 锚点微调 | Home 复位 | F8 切换整图/跟随");

    let 共享 = Arc::new(Mutex::new(共享状态::新建()));
    let 参数 = Arc::new(Mutex::new(默认视图参数()));
    启动读取线程(共享.clone());

    let 绘制共享 = 共享.clone();
    let 绘制参数 = 参数.clone();
    let 回调: l1_tools::绘制回调 = Arc::new(move |上下文| {
        let 参 = *取锁(&绘制参数);
        let 状态 = 取锁(&绘制共享);
        绘制(
            上下文.设备上下文,
            上下文.宽,
            上下文.高,
            &状态,
            &参,
        );
    });

    let 管理器 = 建覆盖层(&覆盖配置::新建(窗口类名), 回调)?;
    挂到窗口(&管理器, 窗口句柄);
    println!("覆盖层已启动（Ctrl+C 退出）");

    主循环(&管理器, &参数);
    Ok(())
}

pub fn 主循环(管理器: &l1_tools::覆盖窗口管理器, 参数: &Arc<Mutex<视图参数>>) {
    let mut 沿 = 热键::键沿::新建();
    loop {
        {
            let mut 参 = 取锁(参数);
            热键::处理(&mut 沿, &mut 参);
        }
        thread::sleep(Duration::from_millis(70));
        管理器.重绘();
    }
}
