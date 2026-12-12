#![allow(non_snake_case)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use l1_tools::{建覆盖层, 挂到窗口, 摘除, 覆盖配置};

use crate::热键;

/// 玩家色（内部固定值，界面配色表另有同名项）
pub const 玩家色: u32 = 0x0022_2BFF;
pub const 偏移步长: i32 = 4;
pub const 默认窗口类名: &str = "POE2_MAP_OVERLAY_DTZQ";
const 读间隔毫秒: u64 = 250;
// 热键靠轮询采样，间隔太大 Ctrl+Tab 这种快速组合键会被漏掉
const 重绘间隔毫秒: u64 = 40;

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

/// 覆盖层用到的颜色（都是 GDI COLORREF：0x00BBGGRR）
///
/// IPC 上以 "#RRGGBB" 文本传输（界面用原生颜色选择器），内部是 COLORREF。
/// 默认值是全仓唯一真源：界面不再自己写一份十六进制。
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct 配色 {
    /// 道路（可走区域内部）
    #[serde(with = "色文本")]
    pub 道路: u32,
    /// 墙体（可走区域边缘）
    #[serde(with = "色文本")]
    pub 墙体: u32,
    #[serde(with = "色文本")]
    pub 玩家: u32,
    #[serde(with = "色文本")]
    pub 怪物: u32,
    /// 稀有怪物
    #[serde(with = "色文本")]
    pub 稀有: u32,
    /// 传奇怪物（Boss）
    #[serde(with = "色文本")]
    pub 传奇: u32,
    #[serde(with = "色文本")]
    pub 尸体: u32,
    #[serde(with = "色文本")]
    pub 宝箱: u32,
    /// 事件（祭坛/试炼/深渊等机制）
    #[serde(with = "色文本")]
    pub 事件: u32,
    /// 门/区域通道
    #[serde(with = "色文本")]
    pub 门: u32,
    /// 传送点/传送门
    #[serde(with = "色文本")]
    pub 传送点: u32,
    /// NPC
    #[serde(with = "色文本")]
    pub NPC: u32,
    #[serde(with = "色文本")]
    pub 其他实体: u32,
}

/// 让 serde 直接吃/吐 "#RRGGBB"
mod 色文本 {
    use serde::{de::Error as _, Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(色: &u32, s: S) -> Result<S::Ok, S::Error> {
        let 值 = *色;
        s.serialize_str(&format!(
            "#{:02x}{:02x}{:02x}",
            值 & 0xFF,
            (值 >> 8) & 0xFF,
            (值 >> 16) & 0xFF
        ))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
        let 文本 = String::deserialize(d)?;
        super::配色::解析十六进制(&文本)
            .ok_or_else(|| D::Error::custom(format!("颜色应为 #RRGGBB，实际收到 {文本}")))
    }
}

impl 配色 {
    /// 实体该用哪个颜色：一行一色，和界面上的配色行一一对应
    pub fn 取色(&self, 类: l1_tools::实体类, 存活: bool) -> u32 {
        if !存活 {
            return self.尸体;
        }
        match 类 {
            l1_tools::实体类::Boss => self.传奇,
            l1_tools::实体类::稀有 => self.稀有,
            l1_tools::实体类::怪物 => self.怪物,
            l1_tools::实体类::宝箱 => self.宝箱,
            l1_tools::实体类::事件 => self.事件,
            l1_tools::实体类::门 => self.门,
            l1_tools::实体类::传送点 => self.传送点,
            l1_tools::实体类::NPC => self.NPC,
            _ => self.其他实体,
        }
    }

    pub fn 默认() -> Self {
        // 全仓唯一真源（界面经 IPC 下发，不再自己写一份十六进制）
        let 取 = |十六进制: &str| Self::从十六进制(十六进制, 0x00FF_00FF);
        Self {
            道路: 取("#b0b0b0"),
            // 「墙体」这一行实际画的是「可走区轮廓」：原来 #404040 近乎黑色，实机是一条黑带，改亮绿
            墙体: 取("#66ff99"),
            玩家: 取("#66ff33"),
            怪物: 取("#ff4040"),
            稀有: 取("#ff8c1a"),
            传奇: 取("#ffaa00"),
            尸体: 取("#606060"),
            宝箱: 取("#ffff40"),
            事件: 取("#c060ff"),
            门: 取("#c08040"),
            传送点: 取("#40c0ff"),
            NPC: 取("#80ff80"),
            其他实体: 取("#ff33cc"),
        }
    }

    /// "#RRGGBB" → COLORREF；格式不对返回 None（IPC 层据此报错，不再静默兜底）
    pub fn 解析十六进制(文本: &str) -> Option<u32> {
        let 去井 = 文本.trim().trim_start_matches('#');
        if 去井.len() != 6 {
            return None;
        }
        let 值 = u32::from_str_radix(去井, 16).ok()?;
        let r = (值 >> 16) & 0xFF;
        let g = (值 >> 8) & 0xFF;
        let b = 值 & 0xFF;
        Some((b << 16) | (g << 8) | r)
    }

    /// 带兜底的版本（只给内置默认值用；外部输入请走 解析十六进制 并报错）
    pub fn 从十六进制(文本: &str, 兜底: u32) -> u32 {
        Self::解析十六进制(文本).unwrap_or(兜底)
    }
}

/// 游戏世界里 1 格在屏幕上的像素数（基准；100% = 世界原尺寸）。
///
/// 2026-12-13 实机标定（区域 G4_5_1，805×897）：玩家所在走廊在网格里宽 17 格，
/// 屏幕上实测约 420 px → 约 24~25 px/格。此前这里是 8.0 且默认 20%，
/// 等于把地图画成 1/15 大小的缩略图（这就是「像缩略图」的根因，不是朝向问题）。
///
/// 复核方法：站到一段笔直的墙边，PageUp/PageDown 调到轮廓与墙沿重合，
/// 此时 每格像素 = 基准 × 百分比/100，反解即可。
pub const 游戏每格像素: f64 = 24.0;
/// 100% 对应的每格屏幕像素（与游戏同尺度；保留旧名以免外部引用断掉）
pub const 基准每格像素: f64 = 游戏每格像素;
/// 默认缩放百分比（100% = 与游戏同尺度）
pub const 默认百分比: f64 = 20.0;
pub const 最小百分比: f64 = 5.0;
pub const 最大百分比: f64 = 100.0;

/// 每类内容单独开关，界面上竖排勾选，改动立刻生效
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct 图层开关 {
    pub 道路: bool,
    pub 墙体: bool,
    pub 玩家: bool,
    pub 怪物: bool,
    pub 稀有: bool,
    pub 传奇: bool,
    pub 尸体: bool,
    pub 宝箱: bool,
    pub 事件: bool,
    pub 门: bool,
    pub 传送点: bool,
    pub NPC: bool,
    pub 其他实体: bool,
}

impl 图层开关 {
    pub fn 默认() -> Self {
        Self {
            // 「道路」= 可走区填充，默认打开（半透明，能看出路形，又不糊住游戏）
            道路: true,
            墙体: true,
            玩家: true,
            怪物: true,
            稀有: true,
            传奇: true,
            尸体: true,
            宝箱: true,
            事件: true,
            门: true,
            传送点: true,
            NPC: true,
            其他实体: true,
        }
    }
}

/// 逐像素映射里遇到的不在色表中的颜色（诊断用，最多记 8 个）
fn 未知登记(色: u32) {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::Mutex;
    static 槽: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static 已报: AtomicBool = AtomicBool::new(false);
    static 计数: AtomicU32 = AtomicU32::new(0);
    let n = 计数.fetch_add(1, Ordering::Relaxed);
    if n > 400_000 {
        return;
    }
    if let Ok(mut v) = 槽.lock() {
        if v.len() < 8 && !v.contains(&色) {
            v.push(色);
        }
        if v.len() == 8 && !已报.swap(true, Ordering::Relaxed) {
            let 文本: Vec<String> = v.iter().map(|c| format!("{c:#08x}")).collect();
            l1_tools::诊断一行(format!("未知颜色样本: {}", 文本.join(" ")));
        }
    }
}

/// 每类内容各自的透明度（0~255）
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct 图层透明度 {
    pub 道路: u8,
    pub 墙体: u8,
    pub 玩家: u8,
    pub 怪物: u8,
    pub 稀有: u8,
    pub 传奇: u8,
    pub 尸体: u8,
    pub 宝箱: u8,
    pub 事件: u8,
    pub 门: u8,
    pub 传送点: u8,
    pub NPC: u8,
    pub 其他实体: u8,
}

impl 图层透明度 {
    pub fn 默认() -> Self {
        Self {
            // 道路给太高的不透明度会把游戏地形糊住，默认偏淡
            道路: 90,
            墙体: 200,
            玩家: 255,
            怪物: 255,
            稀有: 255,
            传奇: 255,
            尸体: 170,
            宝箱: 255,
            事件: 255,
            门: 255,
            传送点: 255,
            NPC: 255,
            其他实体: 235,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct 视图参数 {
    pub 模式: 视图模式,
    /// 缩放百分比：100% = 基准每格像素
    pub 百分比: f64,
    pub 偏移X: i32,
    pub 偏移Y: i32,
    pub 配色: 配色,
    pub 图层: 图层开关,
    pub 透明度表: 图层透明度,
}

impl 视图参数 {
    /// 每格占几屏幕像素（由百分比换算，内部唯一入口）
    pub fn 每格像素(&self) -> f64 {
        (基准每格像素 * self.百分比 / 100.0).clamp(1.0, 200.0)
    }
}

/// 标定用：读环境变量里的数字（未设或非法则用兜底）
fn 环境数(名: &str, 兜底: f64) -> f64 {
    std::env::var(名)
        .ok()
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .unwrap_or(兜底)
}

pub fn 默认视图参数() -> 视图参数 {
    // 调试开关（README 未文档化，属临时标定入口）：
    //   DTZQ_起始模式=整图  DTZQ_缩放=400  DTZQ_偏移X=0  DTZQ_偏移Y=131
    let 起始整图 = std::env::var("DTZQ_起始模式")
        .map(|v| v == "整图")
        .unwrap_or(false);
    视图参数 {
        模式: if 起始整图 {
            视图模式::整图
        } else {
            视图模式::跟随玩家
        },
        百分比: 环境数("DTZQ_缩放", 默认百分比),
        偏移X: 环境数("DTZQ_偏移X", 0.0) as i32,
        偏移Y: 环境数("DTZQ_偏移Y", 0.0) as i32,
        配色: 配色::默认(),
        图层: {
            let mut 层 = 图层开关::默认();
            // 默认只轮廓；DTZQ_填充=1 打开可走区填充（观察地形时用）
            if std::env::var("DTZQ_填充")
                .map(|v| v == "1")
                .unwrap_or(false)
            {
                层.道路 = true;
            }
            层
        },
        透明度表: 图层透明度::默认(),
    }
}

pub struct 共享状态 {
    已连接: bool,
    说明: String,
    静态号: u64,
    /// 可走掩码（0 = 可走）。矢量路线不再烘焙位图，这里只是地形字节的一份快照，
    /// 实机 805×897 区域 = 722 KB（位图路线同区域要 48.7 MB）。
    可走: Option<Arc<l2_logic::可走掩码>>,
    玩家格: Option<(i64, i64)>,
    格宽: i64,
    格高: i64,
    标记: Vec<l1_tools::地图标记>,
    /// 地标缓存：区域通道 / 传送点 / NPC 一旦见过就记住，游戏把它们卸载后仍然继续画。
    /// 键是 (类, 格)；换区域（静态号变）时清空。
    地标: Vec<l1_tools::地图标记>,
    地标静态号: u64,
}

impl 共享状态 {
    pub fn 新建() -> Self {
        Self {
            已连接: false,
            说明: "等待游戏".to_string(),
            静态号: 0,
            可走: None,
            玩家格: None,
            格宽: 0,
            格高: 0,
            标记: Vec::new(),
            地标: Vec::new(),
            地标静态号: 0,
        }
    }
}

/// 给界面看的只读快照
#[derive(Clone)]
pub struct 覆盖快照 {
    pub 运行中: bool,
    pub 已连接: bool,
    pub 说明: String,
    pub 格宽: i64,
    pub 格高: i64,
    pub 玩家格: Option<(i64, i64)>,
    pub 静态号: u64,
}

pub fn 取锁<T>(锁: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    锁.lock().unwrap_or_else(|e| e.into_inner())
}

/// 需要「记住」的类别：区域通道、传送点、NPC。
/// 游戏在玩家走远后会把这些实体从实体表卸载（日志实测 门=3→2→3 来回跳），
/// 所以见过一次就缓存下来，卸载后继续画——这才是真正的「无视距离」。
fn 是地标(类: l1_tools::实体类) -> bool {
    matches!(
        类,
        l1_tools::实体类::门 | l1_tools::实体类::传送点 | l1_tools::实体类::NPC
    )
}

pub fn 一把读取(
    进程号: u32,
    上次静态号: u64,
    上次掩码: Option<Arc<l2_logic::可走掩码>>,
    上次标记: &[l1_tools::地图标记],
    上次地标: &[l1_tools::地图标记],
    上次地标静态号: u64,
    重读标记: bool,
) -> Result<共享状态, String> {
    let 游戏 = l1_tools::连接进程(进程号)?;
    let 句柄 = 游戏.句柄();

    let 地形 = l1_tools::读地形(句柄)?;
    let 静态号 = 地形.网格基址
        ^ ((地形.格宽 as u64) << 20)
        ^ ((地形.格高 as u64) << 40)
        ^ (地形.可走字节.len() as u64);

    // 矢量路线：只留一份可走字节快照（722 KB 级），不再烘焙 48.7 MB 位图。
    // 静态号没变就复用上一份，避免每 250 ms 复制一次。
    let 可走 = if 静态号 == 上次静态号 && 上次掩码.is_some() {
        上次掩码.clone()
    } else {
        Some(Arc::new(l2_logic::可走掩码::新建(
            地形.格宽,
            地形.格高,
            地形.可走字节.clone(),
        )))
    };

    let 玩家世界 = l1_tools::读玩家世界(句柄).ok();
    let 玩家格 = l1_tools::读玩家格(句柄, &地形).ok();

    let mut 标记 = if 重读标记 {
        l1_tools::读地图标记(句柄, &地形, 玩家世界)
    } else {
        上次标记.to_vec()
    };

    // 换区域就清空地标缓存
    let mut 地标 = if 静态号 == 上次地标静态号 {
        上次地标.to_vec()
    } else {
        Vec::new()
    };
    if 重读标记 {
        // 新看见的地标并入缓存（同格同类视为同一个）
        for m in &标记 {
            if !是地标(m.类) {
                continue;
            }
            if !地标.iter().any(|c| c.类 == m.类 && c.格 == m.格) {
                地标.push(m.clone());
            }
        }
        // 缓存里有、这一帧没读到的（被游戏卸载了）补回标记列表
        for c in &地标 {
            if !标记.iter().any(|m| m.类 == c.类 && m.格 == c.格) {
                标记.push(c.clone());
            }
        }
    }

    Ok(共享状态 {
        已连接: true,
        说明: "已连接".to_string(),
        静态号,
        可走,
        玩家格,
        格宽: 地形.格宽,
        格高: 地形.格高,
        标记,
        地标,
        地标静态号: 静态号,
    })
}

/// 把实体按当前视图落成标记（窗口外的直接跳过）
fn 画标记层(
    设备上下文: isize,
    视图: &l2_logic::视图,
    状态: &共享状态,
    参数: &视图参数,
    绘制框: &Mutex<Option<(i32, i32, i32, i32)>>,
) {
    if 状态.标记.is_empty() {
        return;
    }
    let mut 画出 = 0usize;
    // 小缩放下标记会挤成一团，按缩放放大
    let 放大 = (参数.每格像素() / 4.0).clamp(1.0, 3.0);
    for 标记 in &状态.标记 {
        let (fx, fy) = 视图.像素(标记.格.0 as f64 + 0.5, 标记.格.1 as f64 + 0.5);
        let dx = fx.round() as i32;
        let dy = fy.round() as i32;
        // 不做「是否在窗口内」的判断：标记一律交给 GDI 画，出界的部分由 GDI 天然裁掉。
        // （以前这里有一句「出窗就 continue」，导致连半露在窗口里的标记也被整个丢掉。）
        // 按图层开关过滤：关掉的类别直接不画
        let 显示 = if !标记.存活 {
            参数.图层.尸体
        } else {
            match 标记.类 {
                l1_tools::实体类::Boss => 参数.图层.传奇,
                l1_tools::实体类::稀有 => 参数.图层.稀有,
                l1_tools::实体类::怪物 => 参数.图层.怪物,
                l1_tools::实体类::宝箱 => 参数.图层.宝箱,
                l1_tools::实体类::事件 => 参数.图层.事件,
                l1_tools::实体类::门 => 参数.图层.门,
                l1_tools::实体类::传送点 => 参数.图层.传送点,
                l1_tools::实体类::NPC => 参数.图层.NPC,
                _ => 参数.图层.其他实体,
            }
        };
        if !显示 {
            continue;
        }
        记录点框(绘制框, dx, dy, 12);
        let 色 = 参数.配色.取色(标记.类, 标记.存活);
        match 标记.类 {
            // 传奇：大圆环 + 中心红点
            l1_tools::实体类::Boss => {
                let r = (9.0 * 放大) as i32;
                l1_tools::画圆环(设备上下文, dx, dy, r, 2, 色);
                l1_tools::画圆点(设备上下文, dx, dy, (3.0 * 放大) as i32, 0x0020_20FF);
            }
            // 事件/门/传送点：空心环 + 十字，和怪物区分开
            l1_tools::实体类::事件 | l1_tools::实体类::门 | l1_tools::实体类::传送点 =>
            {
                let r = (6.0 * 放大) as i32;
                l1_tools::画圆环(设备上下文, dx, dy, r, 2, 色);
                l1_tools::画标记(设备上下文, dx, dy, 色, (2.0 * 放大) as i32);
            }
            l1_tools::实体类::宝箱 => {
                l1_tools::画标记(设备上下文, dx, dy, 色, (5.0 * 放大) as i32)
            }
            // NPC：圆点 + 名字（名字写在点上方，透明底）
            l1_tools::实体类::NPC => {
                l1_tools::画圆点(设备上下文, dx, dy, (4.0 * 放大) as i32, 色);
                if !标记.名字.is_empty() {
                    let 字号 = (13.0 * 放大.clamp(1.0, 1.5)) as i32;
                    l1_tools::写文字(设备上下文, dx + 8, dy - 8, &标记.名字, 字号, 色);
                }
            }
            _ => l1_tools::画标记(设备上下文, dx, dy, 色, (3.0 * 放大) as i32),
        }
        画出 += 1;
    }
    {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static 上次: AtomicUsize = AtomicUsize::new(usize::MAX);
        if 上次.swap(画出, Ordering::Relaxed) != 画出 {
            l1_tools::诊断一行(format!("标记层 候选={} 画出={}", 状态.标记.len(), 画出));
        }
    }
}

/// 当前帧的视图：跟随模式锚在玩家，整图模式锚在地图中心并按窗口自适应
fn 算视图(
    窗宽: i32, 窗高: i32, 状态: &共享状态, 参数: &视图参数
) -> l2_logic::视图 {
    match 参数.模式 {
        视图模式::跟随玩家 => {
            let 锚格 = 状态
                .玩家格
                .map(|(x, y)| (x as f64 + 0.5, y as f64 + 0.5))
                .unwrap_or((状态.格宽 as f64 / 2.0, 状态.格高 as f64 / 2.0));
            l2_logic::视图::新建(
                (
                    窗宽 as f64 / 2.0 + 参数.偏移X as f64,
                    窗高 as f64 / 2.0 + 参数.偏移Y as f64,
                ),
                锚格,
                参数.每格像素(),
            )
        }
        视图模式::整图 => {
            // 整图：让整张图刚好装进窗口（留 24 px 边距）
            let 斜 = std::f64::consts::FRAC_1_SQRT_2;
            let 跨度 = (状态.格宽.max(1) + 状态.格高.max(1)) as f64 * 斜;
            let 可用宽 = (窗宽 - 48).max(1) as f64;
            let 可用高 = (窗高 - 48).max(1) as f64;
            let 每格 = (可用宽 / 跨度).min(可用高 / 跨度);
            l2_logic::视图::新建(
                (窗宽 as f64 / 2.0, 窗高 as f64 / 2.0),
                (状态.格宽 as f64 / 2.0, 状态.格高 as f64 / 2.0),
                每格.max(0.5),
            )
        }
    }
}

/// 把一帧 DIB 里「GDI 画出来的颜色」换成带 alpha 的预乘 AARRGGBB。
///
/// 字节序（2026-12-13 用 examples/渲染自检 实测，别再猜）：
///   - 调色板 配色 是 Windows COLORREF：0x00BBGGRR
///   - GDI 把 COLORREF 画进 32 位 DIB 后，像素是 0x00RRGGBB（R/B 换过）
///   - UpdateLayeredWindow 要的是预乘 AARRGGBB
///
/// 所以：查表前把 DIB 值换序成 COLORREF，写入时按 DIB 的 R/G/B 正确预乘。
///
/// `填充` 给了就顺手把可走区按屏幕像素栅格化成一片（而不是用多边形拼，那样斜边会留缝）。
pub fn 上色(
    缓冲: &mut [u32],
    宽: i32,
    高: i32,
    框: Option<(i32, i32, i32, i32)>,
    表: &[(u32, u8)],
    填充: Option<(&l2_logic::可走掩码, &l2_logic::视图)>,
) {
    let (x0, y0, x1, y1) = match 框 {
        Some((a0, b0, a1, b1)) => (a0.max(0), b0.max(0), a1.min(宽).max(0), b1.min(高).max(0)),
        None => return,
    };
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let 行宽 = 宽.max(1) as usize;
    for y in y0..y1 {
        let 基 = (y as usize) * 行宽;
        for x in x0..x1 {
            let Some(槽) = 缓冲.get_mut(基 + x as usize) else {
                continue;
            };
            let c = *槽 & 0x00FF_FFFF; // 0xRRGGBB
            if c == 0 {
                // 没画过线的像素：需要填充时反算格坐标，可走就写成道路色（预乘）
                if let Some((掩码, 视图)) = 填充 {
                    let (格x, 格y) = 视图.反解(x as f64 + 0.5, y as f64 + 0.5);
                    if 掩码.可走(格x.floor() as i64, 格y.floor() as i64) {
                        if let Some((色值, alpha)) = 表.first() {
                            let alpha = *alpha as u32;
                            if alpha > 0 && *色值 != 0 {
                                let r = (色值 & 0xFF) * alpha / 255;
                                let g = ((色值 >> 8) & 0xFF) * alpha / 255;
                                let b = ((色值 >> 16) & 0xFF) * alpha / 255;
                                *槽 = (alpha << 24) | (r << 16) | (g << 8) | b;
                            }
                        }
                    }
                }
                continue;
            }
            let 查 = ((c & 0xFF) << 16) | (c & 0x0000_FF00) | ((c >> 16) & 0xFF);
            let mut alpha = 0u32;
            for (色值, 层alpha) in 表.iter() {
                if *色值 != 0 && *色值 == 查 {
                    alpha = *层alpha as u32;
                    break;
                }
            }
            if alpha == 0 {
                // 严格匹配：文字已改用「无抗锯齿」字体（L1 写文字），字形像素就是纯色，
                // 不再需要容差猜测。混色一律透明，避免杂色透出。
                未知登记(查);
                *槽 = 0;
                continue;
            }
            let r = ((c >> 16) & 0xFF) * alpha / 255;
            let g = ((c >> 8) & 0xFF) * alpha / 255;
            let b = (c & 0xFF) * alpha / 255;
            *槽 = (alpha << 24) | (r << 16) | (g << 8) | b;
        }
    }
}

/// 本帧「画过的矩形」：逐像素上色只扫这一块，没画过的区域（通常是全屏的绝大部分）直接跳过。
type 绘制框 = Arc<Mutex<Option<(i32, i32, i32, i32)>>>;

/// 整图模式的轮廓段缓存槽：(静态号, 窗宽, 窗高, 每格像素 bits) → 线段
#[allow(clippy::type_complexity)]
type 整图缓存槽 = std::cell::RefCell<Option<((u64, i32, i32, u64), std::rc::Rc<Vec<[i32; 4]>>)>>;

thread_local! {
    /// 整图模式的轮廓段缓存：(静态号, 窗宽, 窗高, 每格像素 bits)
    static 整图缓存: 整图缓存槽 = const { std::cell::RefCell::new(None) };
}

fn 绘制(
    窗口设备上下文: isize,
    窗宽: i32,
    窗高: i32,
    状态: &共享状态,
    参数: &视图参数,
    绘制框: &Mutex<Option<(i32, i32, i32, i32)>>,
    绘制视图: &Mutex<Option<l2_logic::视图>>,
) {
    *取锁(绘制框) = None;
    *取锁(绘制视图) = None;
    let Some(掩码) = 状态.可走.as_ref() else {
        return;
    };
    let 视图 = 算视图(窗宽, 窗高, 状态, 参数);
    *取锁(绘制视图) = Some(视图);
    let 段: std::rc::Rc<Vec<[i32; 4]>> = match 参数.模式 {
        视图模式::跟随玩家 => std::rc::Rc::new(l2_logic::收集轮廓段(
            掩码,
            &视图,
            视图.可见格(窗宽, 窗高),
        )),
        视图模式::整图 => {
            let 钥匙 = (状态.静态号, 窗宽, 窗高, 视图.每格像素.to_bits());
            整图缓存.with(|槽| {
                let mut 槽 = 槽.borrow_mut();
                let 命中 = match 槽.as_ref() {
                    Some((k, _)) => *k == 钥匙,
                    None => false,
                };
                if !命中 {
                    let 全图 =
                        l2_logic::收集轮廓段(掩码, &视图, (0, 0, 掩码.宽 - 1, 掩码.高 - 1));
                    *槽 = Some((钥匙, std::rc::Rc::new(全图)));
                }
                槽.as_ref().map(|(_, v)| v.clone()).unwrap_or_default()
            })
        }
    };
    // 记录本帧覆盖范围（含标记，标记在下面并入）
    记录段框(绘制框, &段);
    // 「道路」不走 GDI 多边形：可走区由上色那一步按屏幕像素栅格化，保证是一整片、无缝。
    // 这里只负责把「需要填充」的范围告诉上色（跟随模式=整窗；整图模式=整图范围）。
    if 参数.图层.道路 {
        match 参数.模式 {
            视图模式::跟随玩家 => 记录点框(绘制框, 窗宽 / 2, 窗高 / 2, 窗宽.max(窗高)),
            视图模式::整图 => 记录点框(绘制框, 窗宽 / 2, 窗高 / 2, 窗宽.max(窗高)),
        }
    }
    if 参数.图层.墙体 {
        l1_tools::画线段组(窗口设备上下文, &段, 1, 参数.配色.墙体);
    }
    // 区域通道 → 玩家 的连线：一眼看出「出口在哪个方向、多远」。
    // 连着「门」图层：关掉门就不再画线。颜色取门的配色，保证能被逐像素上色命中。
    if 参数.图层.门 {
        if let Some((gx, gy)) = 状态.玩家格 {
            let (fx, fy) = 视图.像素(gx as f64 + 0.5, gy as f64 + 0.5);
            let (px, py) = (fx.round() as i32, fy.round() as i32);
            let mut 连线: Vec<[i32; 4]> = Vec::new();
            for m in &状态.标记 {
                if m.类 != l1_tools::实体类::门 {
                    continue;
                }
                let (mx, my) = 视图.像素(m.格.0 as f64 + 0.5, m.格.1 as f64 + 0.5);
                let (mx, my) = (mx.round() as i32, my.round() as i32);
                连线.push([px, py, mx, my]);
                // 端点也要进绘制框，否则逐像素上色不会处理到这一段
                记录点框(绘制框, mx, my, 2);
            }
            if !连线.is_empty() {
                // 2 像素：1 像素在半透明填色上几乎看不见
                l1_tools::画线段组(窗口设备上下文, &连线, 2, 参数.配色.门);
                // 诊断：只在「门数量/首条线端点」变化时打一行，便于复现「远了线没了」
                use std::sync::atomic::{AtomicUsize, Ordering};
                static 上次: AtomicUsize = AtomicUsize::new(usize::MAX);
                static 末点: std::sync::atomic::AtomicI64 =
                    std::sync::atomic::AtomicI64::new(i64::MIN);
                let (末x, 末y) = (连线[0][2], 连线[0][3]);
                let 键 = 连线.len();
                let 坐标键 = ((末x as i64) << 32) ^ (末y as i64 & 0xFFFF_FFFF);
                if 上次.swap(键, Ordering::Relaxed) != 键
                    || 末点.swap(坐标键, Ordering::Relaxed) != 坐标键
                {
                    l1_tools::诊断一行(format!(
                        "连线 门={} 首条终点=({},{}) 玩家=({},{}) 窗={}x{}",
                        键, 末x, 末y, px, py, 窗宽, 窗高
                    ));
                }
            }
        }
    }

    let 放大 = (参数.每格像素() / 4.0).clamp(1.0, 3.0);
    if 参数.图层.玩家 {
        if let Some((gx, gy)) = 状态.玩家格 {
            let (fx, fy) = 视图.像素(gx as f64 + 0.5, gy as f64 + 0.5);
            let (dx, dy) = (fx.round() as i32, fy.round() as i32);
            // 玩家：一个 X 外面套一个圆（X 比十字更容易在杂乱画面上认出来）
            // 玩家标记：原来 7 太大，按需求缩到约 2/3
            let 臂 = (7.0 * 放大 * 2.0 / 3.0) as i32;
            记录点框(绘制框, dx, dy, 臂 + 7);
            let 圆半径 = 臂 + 3;
            l1_tools::画圆环(窗口设备上下文, dx, dy, 圆半径, 2, 参数.配色.玩家);
            let 叉 = [
                [dx - 臂, dy - 臂, dx + 臂, dy + 臂],
                [dx - 臂, dy + 臂, dx + 臂, dy - 臂],
            ];
            l1_tools::画线段组(窗口设备上下文, &叉, 2, 参数.配色.玩家);
        }
    }
    画标记层(窗口设备上下文, &视图, 状态, 参数, 绘制框);
}

/// 把线段数组的包围盒并入绘制框
fn 记录段框(框: &Mutex<Option<(i32, i32, i32, i32)>>, 段们: &[[i32; 4]]) {
    if 段们.is_empty() {
        return;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for s in 段们 {
        x0 = x0.min(s[0]).min(s[2]);
        y0 = y0.min(s[1]).min(s[3]);
        x1 = x1.max(s[0]).max(s[2]);
        y1 = y1.max(s[1]).max(s[3]);
    }
    let mut 槽 = 取锁(框);
    *槽 = Some(match *槽 {
        Some((a, b, c, d)) => (a.min(x0), b.min(y0), c.max(x1), d.max(y1)),
        None => (x0, y0, x1, y1),
    });
}

/// 把一个点（含半径）并入绘制框
fn 记录点框(框: &Mutex<Option<(i32, i32, i32, i32)>>, x: i32, y: i32, 半: i32) {
    let mut 槽 = 取锁(框);
    *槽 = Some(match *槽 {
        Some((a, b, c, d)) => (a.min(x - 半), b.min(y - 半), c.max(x + 半), d.max(y + 半)),
        None => (x - 半, y - 半, x + 半, y + 半),
    });
}

/// 可启停的覆盖层服务：界面按「启动」建一份，按「停止」销毁
///
/// 只有一个工作线程：读数据 → 更新状态 → 前台门控 → 重绘。
/// 早期拆成「读取线程 + 绘制线程」时，两者会因为锁与重绘互相拖死，
/// 表现为「启动后不出现、只有动一下缩放才刷新」。
pub struct 覆盖服务 {
    共享: Arc<Mutex<共享状态>>,
    参数: Arc<Mutex<视图参数>>,
    管理器: Arc<l1_tools::覆盖窗口管理器>,
    停止: Arc<AtomicBool>,
    /// 参数变了但还没重绘（拖滑杆时只置位，由工作线程合并成一次重绘）
    需要重绘: Arc<AtomicBool>,
    工作线程: Option<thread::JoinHandle<()>>,
}

impl 覆盖服务 {
    pub fn 启动(
        进程号: u32,
        窗口句柄: isize,
        窗口类名: &str,
        透明度: u8,
        软件窗口: isize,
    ) -> Result<Self, String> {
        let 共享 = Arc::new(Mutex::new(共享状态::新建()));
        let 参数 = Arc::new(Mutex::new(默认视图参数()));
        let 停止 = Arc::new(AtomicBool::new(false));
        let 需要重绘 = Arc::new(AtomicBool::new(false));

        let 绘制共享 = 共享.clone();
        let 绘制参数 = 参数.clone();
        let 绘制框: 绘制框 = Arc::new(Mutex::new(None));
        let 绘制框回调 = 绘制框.clone();
        let 绘制视图: Arc<Mutex<Option<l2_logic::视图>>> = Arc::new(Mutex::new(None));
        let 绘制视图回调 = 绘制视图.clone();
        let 回调: l1_tools::绘制回调 = Arc::new(move |上下文| {
            let 参 = *取锁(&绘制参数);
            let 状态 = 取锁(&绘制共享);
            绘制(
                上下文.设备上下文,
                上下文.宽,
                上下文.高,
                &状态,
                &参,
                &绘制框回调,
                &绘制视图回调,
            );
        });

        l1_tools::诊断一行(format!(
            "服务启动 进程={进程号} 游戏窗={窗口句柄:#x} 软件窗={软件窗口:#x} 透明度={透明度}"
        ));
        // 逐像素通道：按颜色给每层各自的 alpha。整帧只做一次，回调里不再逐像素加锁。
        let 映射源 = 参数.clone();
        let 映射框 = 绘制框.clone();
        let 映射视图 = 绘制视图.clone();
        let 映射共享 = 共享.clone();
        let 映射: l1_tools::逐像素映射 = Arc::new(move |缓冲: &mut [u32], 宽: i32, 高: i32| {
            let 参 = *取锁(&映射源);
            let 色 = 参.配色;
            let 层 = 参.图层;
            let a = 参.透明度表;
            // 表里存 COLORREF（0x00BBGGRR），由 上色 负责换序比对 + 转预乘 AARRGGBB
            let 表: Vec<(u32, u8)> = vec![
                (色.道路, if 层.道路 { a.道路 } else { 0 }),
                (色.墙体, if 层.墙体 { a.墙体 } else { 0 }),
                (色.玩家, if 层.玩家 { a.玩家 } else { 0 }),
                (色.怪物, if 层.怪物 { a.怪物 } else { 0 }),
                (色.稀有, if 层.稀有 { a.稀有 } else { 0 }),
                (色.传奇, if 层.传奇 { a.传奇 } else { 0 }),
                (色.尸体, if 层.尸体 { a.尸体 } else { 0 }),
                (色.宝箱, if 层.宝箱 { a.宝箱 } else { 0 }),
                (色.事件, if 层.事件 { a.事件 } else { 0 }),
                (色.门, if 层.门 { a.门 } else { 0 }),
                (色.传送点, if 层.传送点 { a.传送点 } else { 0 }),
                (色.NPC, if 层.NPC { a.NPC } else { 0 }),
                (色.其他实体, if 层.其他实体 { a.其他实体 } else { 0 }),
            ];
            // 道路填充：只在跟随模式做（整图模式格子太小，填充无意义）
            let 填充开关 = 层.道路 && 参.模式 == 视图模式::跟随玩家 && a.道路 > 0;
            let 视图 = *取锁(&映射视图);
            let 掩码 = 取锁(&映射共享).可走.clone();
            let 填充 = match (&掩码, &视图) {
                (Some(m), Some(v)) if 填充开关 => Some((m.as_ref(), v)),
                _ => None,
            };
            上色(缓冲, 宽, 高, *取锁(&映射框), &表, 填充);
        });
        // 只走逐像素通道：共享库在该模式下会提供一块离屏 DIB（并每帧清零），
        // 矢量绘制直接往上画，因此本仓不再需要双缓冲与清屏；
        // 原来 DTZQ_逐像素=0 的「抠底色 + 窗口 alpha」退路已删除（两条路并存只会让行为不可测）。
        let _ = 透明度;
        let 管理器 = Arc::new(建覆盖层(
            &覆盖配置::新建(窗口类名).设置逐像素(映射),
            回调,
        )?);
        挂到窗口(&管理器, 窗口句柄);
        l1_tools::诊断一行("覆盖窗已挂到游戏窗口".to_string());

        let 线程停止 = 停止.clone();
        let 线程共享 = 共享.clone();
        let 线程参数 = 参数.clone();
        let 线程管理器 = 管理器.clone();
        let 线程需要重绘 = 需要重绘.clone();
        let 工作线程 = thread::spawn(move || {
            服务工作线程(
                线程共享,
                线程参数,
                线程管理器,
                线程停止,
                线程需要重绘,
                线程目标 {
                    进程号,
                    游戏窗口: 窗口句柄,
                    软件窗口,
                },
            )
        });

        Ok(Self {
            共享,
            参数,
            管理器,
            停止,
            需要重绘,
            工作线程: Some(工作线程),
        })
    }

    pub fn 快照(&self) -> 覆盖快照 {
        let 状态 = 取锁(&self.共享);
        覆盖快照 {
            运行中: !self.停止.load(Ordering::Relaxed),
            已连接: 状态.已连接,
            说明: 状态.说明.clone(),
            格宽: 状态.格宽,
            格高: 状态.格高,
            玩家格: 状态.玩家格,
            静态号: 状态.静态号,
        }
    }

    pub fn 百分比(&self) -> f64 {
        取锁(&self.参数).百分比
    }

    /// 运行时改覆盖层整体透明度（0~255）
    pub fn 设置透明度(&self, 透明度: u8) {
        self.管理器.设置透明度(透明度);
    }

    /// 运行时改缩放百分比（100% = 基准每格像素）
    pub fn 设置百分比(&self, 百分比: f64) {
        {
            let mut 参 = 取锁(&self.参数);
            参.百分比 = 百分比.clamp(最小百分比, 最大百分比);
        }
        self.需要重绘.store(true, Ordering::Relaxed);
    }

    /// 每层各自的透明度
    pub fn 设置透明度表(&self, 表: 图层透明度) {
        {
            let mut 参 = 取锁(&self.参数);
            参.透明度表 = 表;
        }
        self.需要重绘.store(true, Ordering::Relaxed);
    }

    /// 图层开关：立刻生效（道路/墙体变色需要重建位图，下一轮读取会做）
    pub fn 设置图层(&self, 图层: 图层开关) {
        {
            let mut 参 = 取锁(&self.参数);
            参.图层 = 图层;
        }
        self.需要重绘.store(true, Ordering::Relaxed);
    }

    /// 改配色（位图颜色会在下一轮读取时重建）
    pub fn 设置配色(&self, 新配色: 配色) {
        {
            let mut 参 = 取锁(&self.参数);
            参.配色 = 新配色;
        }
        self.需要重绘.store(true, Ordering::Relaxed);
    }

    pub fn 停止(&mut self) {
        self.停止.store(true, Ordering::Relaxed);
        self.管理器.停止();
        if let Some(句柄) = self.工作线程.take() {
            let _ = 句柄.join();
        }
    }
}

impl Drop for 覆盖服务 {
    fn drop(&mut self) {
        self.停止();
    }
}

/// 工作线程要盯的目标（收成结构体，避免一排裸参数）
#[derive(Clone, Copy)]
struct 线程目标 {
    进程号: u32,
    游戏窗口: isize,
    软件窗口: isize,
}

/// 唯一的工作线程：热键 → 门控 → 读数据 → 重绘
fn 服务工作线程(
    共享: Arc<Mutex<共享状态>>,
    参数: Arc<Mutex<视图参数>>,
    管理器: Arc<l1_tools::覆盖窗口管理器>,
    停止: Arc<AtomicBool>,
    需要重绘: Arc<AtomicBool>,
    目标: 线程目标,
) {
    let 线程目标 {
        进程号,
        游戏窗口,
        软件窗口,
    } = 目标;
    l1_tools::诊断一行("服务线程启动".to_string());
    let mut 沿 = 热键::键沿::新建();
    let mut 当前可见 = false;
    let mut 挖空缓存: Option<(i32, i32, i32, i32)> = None;
    let mut 上次矩形刷新 = std::time::Instant::now() - Duration::from_secs(9);
    let mut 拖动中 = false;
    let mut 上次读 = std::time::Instant::now() - Duration::from_secs(9);
    let mut 上次日志 = std::time::Instant::now();
    let mut 上次日志可见 = false;
    let 本进程 = l1_tools::本进程号();
    // 挖空交给覆盖窗自己的线程执行（DTZQ_挖空=0 可关闭）
    let 启用挖空 = std::env::var("DTZQ_挖空").map(|v| v != "0").unwrap_or(true);
    // 自测用：不看前台，强制显示（仅为验证渲染通路）
    let 忽略前台 = std::env::var("DTZQ_忽略前台")
        .map(|v| v == "1")
        .unwrap_or(false);
    // 实体标记很贵（一次约 27ms），节流：750ms 一次，或玩家挪动超过 6 格
    let mut 上次标记: Vec<l1_tools::地图标记> = Vec::new();
    let mut 上次标记读 = std::time::Instant::now() - Duration::from_secs(9);
    let mut 上次标记格: Option<(i64, i64)> = None;
    // 走到的宝箱记为「已交互」，本次运行内不再标出来
    let mut 已交互: std::collections::HashSet<(i64, i64)> = std::collections::HashSet::new();
    let mut 已记 = [false; 8];
    let mut 记一次 = |序号: usize, 文本: &str| {
        if !已记[序号] {
            已记[序号] = true;
            l1_tools::诊断一行(format!("步骤{序号} {文本}"));
        }
    };

    while !停止.load(Ordering::Relaxed) {
        // 参数改动（拖滑杆/改颜色）合并成一次重绘，避免每个 IPC 调用都排队一帧
        if 需要重绘.swap(false, Ordering::Relaxed) {
            管理器.重绘();
        }
        let 结果 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            // 1) 热键
            {
                let mut 参 = 取锁(&参数);
                热键::处理(&mut 沿, &mut 参);
            }
            // 2) 前台门控
            let 前台 = l1_tools::前台窗口();
            let 前台进程 = l1_tools::前台进程号();
            let 应显示 = 忽略前台
                || 前台 == 游戏窗口
                || (软件窗口 != 0 && 前台 == 软件窗口)
                || 前台进程 == 本进程;
            记一次(
                0,
                &format!("前台={前台:#x} 应显示={应显示} 当前可见={当前可见}"),
            );
            if 应显示 != 当前可见 {
                当前可见 = 应显示;
                if 应显示 {
                    记一次(1, "挂窗前");
                    挂到窗口(&管理器, 游戏窗口);
                    记一次(2, "挂窗后");
                } else {
                    摘除(&管理器);
                    挖空缓存 = None;
                }
            }
            if !应显示 {
                return;
            }
            // 3) 拖动软件本体时：整帧跳过，且**绝不触碰被拖的那个窗口**。
            //    原因：窗口在系统模态拖动循环里，任何 GetWindowRect / SetWindowRgn
            //    类调用都可能把它的消息循环拖住 → 实机表现为覆盖层黑屏 + 整机卡顿。
            //    判定只用 GetAsyncKeyState(左键) + 前台窗口，都是本进程本地开销。
            let 软件在前台 = 软件窗口 != 0 && 前台 == 软件窗口;
            let 可能在拖 = 软件在前台 && 热键::左键按下();
            if 可能在拖 {
                拖动中 = true;
                return;
            }
            if 拖动中 {
                // 拖动刚结束：先补一次区域，再强制重绘，避免停在半帧（黑屏）状态
                拖动中 = false;
                if 启用挖空 && 软件窗口 != 0 {
                    挖空缓存 = l1_tools::相对客户区矩形(软件窗口, 游戏窗口);
                    管理器.设置区域(挖空缓存);
                }
                管理器.重绘();
            }
            // 4) 挖空软件窗口那块：只在可能变化时低频重算（200 ms），不再每帧读
            if 启用挖空 && 软件窗口 != 0 && 上次矩形刷新.elapsed() >= Duration::from_millis(200)
            {
                上次矩形刷新 = std::time::Instant::now();
                let 新矩形 = l1_tools::相对客户区矩形(软件窗口, 游戏窗口);
                if 新矩形 != 挖空缓存 {
                    挖空缓存 = 新矩形;
                    管理器.设置区域(新矩形);
                }
            }
            // 4) 到点就读一次数据，读完立刻重绘（不靠签名判定）
            记一次(3, "挖空后");
            if 上次读.elapsed() >= Duration::from_millis(读间隔毫秒) {
                上次读 = std::time::Instant::now();
                // 矢量路线：颜色与图层开关只在绘制时生效，不再触发位图重建
                let (上次号, 上次掩码, 上次地标, 上次地标号) = {
                    let 锁 = 取锁(&共享);
                    (锁.静态号, 锁.可走.clone(), 锁.地标.clone(), 锁.地标静态号)
                };
                let 当前格 = {
                    let 锁 = 取锁(&共享);
                    锁.玩家格
                };
                let 走远了 = match (当前格, 上次标记格) {
                    (Some(a), Some(b)) => (a.0 - b.0).abs() + (a.1 - b.1).abs() > 6,
                    (Some(_), None) => true,
                    _ => false,
                };
                let 重读标记 = 走远了 || 上次标记读.elapsed() >= Duration::from_millis(750);
                记一次(4, "读数据前");
                match 一把读取(
                    进程号,
                    上次号,
                    上次掩码.clone(),
                    &上次标记,
                    &上次地标,
                    上次地标号,
                    重读标记,
                ) {
                    Ok(mut 新) => {
                        {
                            let 活 = 新.标记.iter().filter(|m| m.存活).count();
                            let 尸 = 新.标记.len() - 活;
                            let 分类 = |类: l1_tools::实体类| {
                                新.标记.iter().filter(|m| m.类 == 类).count()
                            };
                            l1_tools::诊断一行(format!(
                                "标记 总={} 活={} 尸={} 玩家格={:?} 怪={} 稀={} 传={} 箱={} 其他={} 缩放={:.0}%",
                                新.标记.len(),
                                活,
                                尸,
                                新.玩家格,
                                分类(l1_tools::实体类::怪物),
                                分类(l1_tools::实体类::稀有),
                                分类(l1_tools::实体类::Boss),
                                分类(l1_tools::实体类::宝箱),
                                分类(l1_tools::实体类::其他),
                                取锁(&参数).百分比
                            ));
                        }
                        if 重读标记 {
                            // 玩家 4 格内的宝箱视为已交互
                            if let Some((px, py)) = 新.玩家格 {
                                for 标记 in &新.标记 {
                                    if matches!(标记.类, l1_tools::实体类::宝箱) {
                                        let dx = (标记.格.0 - px).abs();
                                        let dy = (标记.格.1 - py).abs();
                                        if dx + dy <= 4 {
                                            已交互.insert(标记.格);
                                        }
                                    }
                                }
                            }
                            新.标记.retain(|m| {
                                !matches!(m.类, l1_tools::实体类::宝箱) || !已交互.contains(&m.格)
                            });
                            上次标记 = 新.标记.clone();
                            上次标记读 = std::time::Instant::now();
                            上次标记格 = 新.玩家格;
                        }
                        let mut 锁 = 取锁(&共享);
                        *锁 = 新;
                    }
                    Err(e) => {
                        let mut 锁 = 取锁(&共享);
                        锁.已连接 = false;
                        锁.说明 = e;
                    }
                }
                记一次(5, "重绘前");
                管理器.重绘();
                记一次(6, "重绘后");
            }
        }));
        if 结果.is_err() {
            l1_tools::诊断一行("服务线程单帧 panic，已跳过本轮".to_string());
        }
        if 当前可见 != 上次日志可见 {
            上次日志可见 = 当前可见;
            上次日志 = std::time::Instant::now();
            l1_tools::诊断一行(format!(
                "可见切换为 {当前可见} 前台={:#x}",
                l1_tools::前台窗口()
            ));
        } else if 上次日志.elapsed().as_secs() >= 30 {
            上次日志 = std::time::Instant::now();
            l1_tools::诊断一行(format!("心跳 应显示={当前可见}"));
        }
        thread::sleep(Duration::from_millis(重绘间隔毫秒));
    }
    l1_tools::诊断一行("服务线程退出".to_string());
}

/// 命令行入口（开发自测用）：绑第一个客户端 + 它的窗口，直接跑
pub fn 运行(窗口类名: &str) -> Result<(), String> {
    let 游戏 = l1_tools::查找游戏进程()?;
    println!("游戏进程 pid={}", 游戏.进程ID());
    let 窗口句柄 =
        l1_tools::找游戏主窗口(游戏.进程ID()).ok_or_else(|| "没找到游戏主窗口".to_string())?;
    println!("游戏窗口句柄={窗口句柄:#x}");
    println!("热键: PageUp/PageDown 缩放 | 方向键 锚点微调 | Home 复位 | Ctrl+Tab 整图对照");

    let _服务 = 覆盖服务::启动(游戏.进程ID(), 窗口句柄, 窗口类名, 190, 0)?;
    println!("覆盖层已启动（Ctrl+C 退出）");
    loop {
        thread::sleep(Duration::from_secs(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 表(色: u32, alpha: u8) -> [(u32, u8); 9] {
        [
            (色, alpha),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
        ]
    }

    #[test]
    fn 彩色按_COLORREF_字节序还原成预乘_ARGB() {
        // GDI 把 #66ff99(COLORREF 0x0099FF66) 写进 DIB 后就是这个值。
        // 期望输出：A=200, R=0x66*200/255=80, G=0xFF*200/255=200, B=0x99*200/255=120
        // DIB 里的绿是 0x0066FF99（R=66 G=FF B=99），调色板里同一个颜色是 COLORREF 0x0099FF66
        let mut 缓冲 = vec![0x0066_FF99u32];
        上色(
            &mut 缓冲,
            1,
            1,
            Some((0, 0, 1, 1)),
            &表(0x0099_FF66, 200),
            None,
        );
        let 期望 = (200u32 << 24) | (80 << 16) | (200 << 8) | 120;
        assert_eq!(缓冲[0], 期望, "实际 {:#010X}", 缓冲[0]);
    }

    #[test]
    fn 灰阶颜色不受字节序影响() {
        let mut 缓冲 = vec![0x00B0_B0B0u32];
        上色(
            &mut 缓冲,
            1,
            1,
            Some((0, 0, 1, 1)),
            &表(0x00B0_B0B0, 90),
            None,
        );
        let 值 = 0xB0 * 90 / 255;
        assert_eq!(缓冲[0], (90u32 << 24) | (值 << 16) | (值 << 8) | 值);
    }

    #[test]
    fn 表里没有的颜色变透明() {
        let mut 缓冲 = vec![0x0033_2211u32];
        上色(
            &mut 缓冲,
            1,
            1,
            Some((0, 0, 1, 1)),
            &表(0x0099_FF66, 200),
            None,
        );
        assert_eq!(缓冲[0], 0);
    }

    #[test]
    fn 框外的像素不动() {
        let mut 缓冲 = vec![0x0066_FF99u32; 4];
        上色(
            &mut 缓冲,
            2,
            2,
            Some((0, 0, 1, 1)),
            &表(0x0099_FF66, 200),
            None,
        );
        assert_ne!(缓冲[0], 0x0066_FF99, "框内应已处理");
        assert_eq!(缓冲[3], 0x0066_FF99, "框外应保持原样");
    }

    #[test]
    fn 配色按十六进制文本往返() {
        let 色 = 配色::默认();
        let 文本 = serde_json::to_string(&色).expect("序列化配色");
        assert!(文本.contains("\"玩家\":\"#66ff33\""), "实际: {文本}");
        let 回: 配色 = serde_json::from_str(&文本).expect("反序列化配色");
        assert_eq!(回, 色);
    }

    #[test]
    fn 配色拒绝非法十六进制() {
        let 坏 = r##"{"道路":"nope","墙体":"#404040","玩家":"#66ff33","怪物":"#ff4040","稀有":"#ff8c1a","传奇":"#ffaa00","尸体":"#606060","宝箱":"#ffff40","其他实体":"#ff33cc"}"##;
        assert!(
            serde_json::from_str::<配色>(坏).is_err(),
            "非法颜色必须报错，不能静默兜底"
        );
    }

    #[test]
    fn 图层开关与透明度往返() {
        let 开 = 图层开关::默认();
        let 回: 图层开关 = serde_json::from_str(&serde_json::to_string(&开).expect("序列化开关"))
            .expect("反序列化开关");
        assert_eq!(回, 开);

        let 透 = 图层透明度::默认();
        let 回: 图层透明度 =
            serde_json::from_str(&serde_json::to_string(&透).expect("序列化透明度"))
                .expect("反序列化透明度");
        assert_eq!(回, 透);
    }
}
