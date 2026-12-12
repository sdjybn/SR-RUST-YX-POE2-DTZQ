#![allow(non_snake_case)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use l1_tools::{建覆盖层, 挂到窗口, 摘除, 清屏, 覆盖配置, 贴位图};
use l2_logic::{建整图, 算整图框, 算跟随框};

use crate::热键;

/// 可走区域内部：暗一档，做背景
pub const 走格色: u32 = 0x0033_7A4A;
/// 可走区域边缘：亮一档，做轮廓
pub const 边缘色: u32 = 0x0066_FF99;
/// 墙：暗色，让地图连成一片，不至于全是透明洞
/// 墙：透明（用户要求去掉深绿底子，只留可走区域）
pub const 墙色: u32 = l2_logic::掩码::抠底品红;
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
pub const 默认百分比: f64 = 100.0;
pub const 最小百分比: f64 = 30.0;
pub const 最大百分比: f64 = 250.0;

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
    pub 其他实体: bool,
}

impl 图层开关 {
    pub fn 默认() -> Self {
        Self {
            // 实机验证：填充会把游戏画面糊住，默认只留轮廓（DTZQ_填充=1 可打开）
            道路: false,
            墙体: true,
            玩家: true,
            怪物: true,
            稀有: true,
            传奇: true,
            尸体: true,
            宝箱: true,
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
    图像: Option<Arc<l2_logic::整图掩码>>,
    整图: Option<Arc<l2_logic::整图掩码>>,
    玩家像素: Option<(i32, i32)>,
    整图玩家像素: Option<(i32, i32)>,
    玩家格: Option<(i64, i64)>,
    格宽: i64,
    格高: i64,
    标记: Vec<l1_tools::地图标记>,
}

impl 共享状态 {
    pub fn 新建() -> Self {
        Self {
            已连接: false,
            说明: "等待游戏".to_string(),
            静态号: 0,
            图像: None,
            整图: None,
            玩家像素: None,
            整图玩家像素: None,
            玩家格: None,
            格宽: 0,
            格高: 0,
            标记: Vec::new(),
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

pub fn 一把读取(
    进程号: u32,
    上次静态号: u64,
    上次图像: Option<Arc<l2_logic::整图掩码>>,
    配色值: 配色,
    上次标记: &[l1_tools::地图标记],
    重读标记: bool,
) -> Result<共享状态, String> {
    let 游戏 = l1_tools::连接进程(进程号)?;
    let 句柄 = 游戏.句柄();

    let 地形 = l1_tools::读地形(句柄)?;
    let 静态号 = 地形.网格基址
        ^ ((地形.格宽 as u64) << 20)
        ^ ((地形.格高 as u64) << 40)
        ^ (地形.可走字节.len() as u64);

    // 一张图两种模式共用：上下翻转 + 逆时针 45°（技能口径），每格 4 像素
    let (图像, 整图) = if 静态号 == 上次静态号 && 上次图像.is_some() {
        let 缓存 = 上次图像.clone();
        (缓存.clone(), 缓存)
    } else {
        let 图 = Arc::new(建整图(
            地形.格宽,
            地形.格高,
            |x, y| 地形.可走值(x, y) == Some(0),
            配色值.道路,
            配色值.墙体,
            墙色,
        ));
        (Some(图.clone()), Some(图))
    };

    let 玩家世界 = l1_tools::读玩家世界(句柄).ok();
    let 玩家格 = l1_tools::读玩家格(句柄, &地形).ok();
    // 玩家像素 = 45° 变换后的像素；两种模式共用同一张图，所以同一个点
    let 玩家像素 = match (&图像, 玩家格) {
        (Some(图), Some((gx, gy))) => Some(图.投影.像素(gx, gy)),
        _ => None,
    };
    let 整图玩家像素 = 玩家像素;

    Ok(共享状态 {
        已连接: true,
        说明: "已连接".to_string(),
        静态号,
        图像,
        整图,
        玩家像素,
        整图玩家像素,
        玩家格,
        格宽: 地形.格宽,
        格高: 地形.格高,
        标记: if 重读标记 {
            l1_tools::读地图标记(句柄, &地形, 玩家世界)
        } else {
            上次标记.to_vec()
        },
    })
}

/// 把实体按当前变换落成小方块（只画在贴图框覆盖到的区域内）
fn 画标记层(
    设备上下文: isize, 框: &l2_logic::贴图框, 状态: &共享状态, 参数: &视图参数
) {
    if 状态.标记.is_empty() {
        return;
    }
    let 比例X = 框.目标宽 as f64 / 框.源宽.max(1) as f64;
    let 比例Y = 框.目标高 as f64 / 框.源高.max(1) as f64;
    let mut 画出 = 0usize;
    // 低缩放下格子只有 1~2 像素，标记太小会看不见：按缩放放大
    let 放大 = (参数.每格像素() / 4.0).clamp(1.0, 3.0);
    for 标记 in &状态.标记 {
        let (px, py) = match 参数.模式 {
            视图模式::跟随玩家 => match &状态.图像 {
                Some(图) => 图.投影.像素(标记.格.0, 标记.格.1),
                None => continue,
            },
            视图模式::整图 => match &状态.整图 {
                Some(图) => 图.投影.像素(标记.格.0, 标记.格.1),
                None => continue,
            },
        };
        if px < 框.源左 || px >= 框.源左 + 框.源宽 || py < 框.源上 || py >= 框.源上 + 框.源高
        {
            continue;
        }
        let dx = 框.目标左 + ((px - 框.源左) as f64 * 比例X) as i32;
        let dy = 框.目标上 + ((py - 框.源上) as f64 * 比例Y) as i32;
        // 按图层开关过滤：关掉的类别直接不画
        let 显示 = if !标记.存活 {
            参数.图层.尸体
        } else {
            match 标记.类 {
                l1_tools::实体类::Boss => 参数.图层.传奇,
                l1_tools::实体类::稀有 => 参数.图层.稀有,
                l1_tools::实体类::怪物 => 参数.图层.怪物,
                l1_tools::实体类::宝箱 => 参数.图层.宝箱,
                _ => 参数.图层.其他实体,
            }
        };
        if !显示 {
            continue;
        }
        let 色 = 参数.配色.取色(标记.类, 标记.存活);
        match 标记.类 {
            // 传奇：大圆环 + 中心红点
            l1_tools::实体类::Boss => {
                let r = (9.0 * 放大) as i32;
                l1_tools::画圆环(设备上下文, dx, dy, r, 2, 色);
                l1_tools::画圆点(设备上下文, dx, dy, (3.0 * 放大) as i32, 0x0020_20FF);
            }
            l1_tools::实体类::事件
            | l1_tools::实体类::门
            | l1_tools::实体类::传送点
            | l1_tools::实体类::宝箱 => {
                l1_tools::画标记(设备上下文, dx, dy, 色, (5.0 * 放大) as i32)
            }
            _ => l1_tools::画标记(设备上下文, dx, dy, 色, (3.0 * 放大) as i32),
        }
        画出 += 1;
    }
    {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static 上次: AtomicUsize = AtomicUsize::new(usize::MAX);
        if 上次.swap(画出, Ordering::Relaxed) != 画出 {
            l1_tools::诊断一行(format!(
                "标记层 候选={} 画出={} 框源=({},{} {}x{})",
                状态.标记.len(),
                画出,
                框.源左,
                框.源上,
                框.源宽,
                框.源高
            ));
        }
    }
}

fn 绘制(
    窗口设备上下文: isize, 窗宽: i32, 窗高: i32, 状态: &共享状态, 参数: &视图参数
) {
    // 整帧画在离屏位图上，最后一次贴回窗口
    let 设备上下文 = l1_tools::双缓冲开始(窗口设备上下文, 窗宽, 窗高);
    // 每帧自己铺底：系统擦除已关，未覆盖到的区域会留上一帧的残影
    清屏(设备上下文, 窗宽, 窗高);
    // 跟随玩家：贴地面用的等距投影（38.7°）；整图：上下翻转 + 逆时针 45°（技能口径）
    let 取图 = match 参数.模式 {
        视图模式::跟随玩家 => 状态
            .图像
            .as_ref()
            .map(|图| (图.宽, 图.高, 图.像素.as_slice())),
        视图模式::整图 => 状态
            .整图
            .as_ref()
            .map(|图| (图.宽, 图.高, 图.像素.as_slice())),
    };
    if let Some((图宽, 图高, 像素)) = 取图 {
        let 框 = match 参数.模式 {
            视图模式::跟随玩家 => 状态.玩家像素.and_then(|锚| {
                算跟随框(l2_logic::跟随请求 {
                    窗宽,
                    窗高,
                    图宽,
                    图高,
                    锚点: 锚,
                    缩放: 参数.每格像素(),
                    偏移: (参数.偏移X, 参数.偏移Y),
                    源每格: l2_logic::等距投影::每格像素 as f64,
                })
            }),
            视图模式::整图 => Some(算整图框(窗宽, 窗高, 图宽, 图高)),
        };
        if let Some(框) = 框 {
            贴位图(
                设备上下文,
                图宽,
                图高,
                像素,
                (框.源左, 框.源上, 框.源宽, 框.源高),
                (框.目标左, 框.目标上, 框.目标宽, 框.目标高),
            );
            画标记层(设备上下文, &框, 状态, 参数);
            // 玩家自己不画在窗口正中：贴图在图像边界会被裁剪，那时锚点已经不在中心了，
            // 必须和实体标记一样，用「像素 → 目标框」的同一套换算落点。
            let 放大 = (参数.每格像素() / 4.0).clamp(1.0, 3.0);
            let 玩家像素 = match 参数.模式 {
                视图模式::跟随玩家 => 状态.玩家像素,
                视图模式::整图 => 状态.整图玩家像素,
            };
            if let Some((px, py)) = 玩家像素.filter(|_| 参数.图层.玩家) {
                let 比例X = 框.目标宽 as f64 / 框.源宽.max(1) as f64;
                let 比例Y = 框.目标高 as f64 / 框.源高.max(1) as f64;
                if px >= 框.源左
                    && px < 框.源左 + 框.源宽
                    && py >= 框.源上
                    && py < 框.源上 + 框.源高
                {
                    let dx = 框.目标左 + ((px - 框.源左) as f64 * 比例X) as i32;
                    let dy = 框.目标上 + ((py - 框.源上) as f64 * 比例Y) as i32;
                    let 臂 = (7.0 * 放大) as i32;
                    if 放大 >= 1.6 {
                        l1_tools::画标记(设备上下文, dx, dy, 参数.配色.玩家, 臂);
                    } else {
                        l1_tools::画细标记(设备上下文, dx, dy, 参数.配色.玩家, 臂);
                    }
                }
            }
        }
    }
    l1_tools::双缓冲结束(窗口设备上下文, 窗宽, 窗高);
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

        let 绘制共享 = 共享.clone();
        let 绘制参数 = 参数.clone();
        let 回调: l1_tools::绘制回调 = Arc::new(move |上下文| {
            let 参 = *取锁(&绘制参数);
            let 状态 = 取锁(&绘制共享);
            绘制(上下文.设备上下文, 上下文.宽, 上下文.高, &状态, &参);
        });

        l1_tools::诊断一行(format!(
            "服务启动 进程={进程号} 游戏窗={窗口句柄:#x} 软件窗={软件窗口:#x} 透明度={透明度}"
        ));
        // 逐像素通道：按颜色给每层各自的 alpha。整帧只做一次，回调里不再逐像素加锁。
        let 映射源 = 参数.clone();
        let 映射: l1_tools::逐像素映射 = Arc::new(move |缓冲: &mut [u32], _宽: i32, _高: i32| {
            let 参 = *取锁(&映射源);
            let 色 = 参.配色;
            let 层 = 参.图层;
            let a = 参.透明度表;
            let 表: [(u32, u8); 9] = [
                (色.道路, if 层.道路 { a.道路 } else { 0 }),
                (色.墙体, if 层.墙体 { a.墙体 } else { 0 }),
                (色.玩家, if 层.玩家 { a.玩家 } else { 0 }),
                (色.怪物, if 层.怪物 { a.怪物 } else { 0 }),
                (色.稀有, if 层.稀有 { a.稀有 } else { 0 }),
                (色.传奇, if 层.传奇 { a.传奇 } else { 0 }),
                (色.尸体, if 层.尸体 { a.尸体 } else { 0 }),
                (色.宝箱, if 层.宝箱 { a.宝箱 } else { 0 }),
                (色.其他实体, if 层.其他实体 { a.其他实体 } else { 0 }),
            ];
            for 值 in 缓冲.iter_mut() {
                let c = *值 & 0x00FF_FFFF;
                if c == 0 || c == l2_logic::掩码::抠底品红 {
                    *值 = 0;
                    continue;
                }
                // 表里没有的颜色一律透明：宁可少画，也不要把混出来的杂色透出去
                let mut alpha: u32 = 0;
                未知登记(c);
                for (色值, 层alpha) in 表.iter() {
                    if *色值 != 0 && *色值 == c {
                        alpha = *层alpha as u32;
                        break;
                    }
                }
                if alpha == 0 {
                    *值 = 0;
                    continue;
                }
                let r = (c & 0xFF) * alpha / 255;
                let g = ((c >> 8) & 0xFF) * alpha / 255;
                let b = ((c >> 16) & 0xFF) * alpha / 255;
                *值 = (alpha << 24) | (r << 16) | (g << 8) | b;
            }
        });
        // 逐像素通道（每层独立透明度）默认开启：DTZQ_逐像素=0 可退回抠底色
        let 用逐像素 = std::env::var("DTZQ_逐像素")
            .map(|v| v != "0")
            .unwrap_or(true);
        let 管理器 = if 用逐像素 {
            Arc::new(建覆盖层(
                &覆盖配置::新建(窗口类名).设置逐像素(映射),
                回调,
            )?)
        } else {
            Arc::new(建覆盖层(
                &覆盖配置::新建(窗口类名).设置Alpha(透明度),
                回调,
            )?)
        };
        挂到窗口(&管理器, 窗口句柄);
        l1_tools::诊断一行("覆盖窗已挂到游戏窗口".to_string());

        let 线程停止 = 停止.clone();
        let 线程共享 = 共享.clone();
        let 线程参数 = 参数.clone();
        let 线程管理器 = 管理器.clone();
        let 工作线程 = thread::spawn(move || {
            服务工作线程(
                线程共享,
                线程参数,
                线程管理器,
                线程停止,
                进程号,
                窗口句柄,
                软件窗口,
            )
        });

        Ok(Self {
            共享,
            参数,
            管理器,
            停止,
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
        self.管理器.重绘();
    }

    /// 每层各自的透明度
    pub fn 设置透明度表(&self, 表: 图层透明度) {
        {
            let mut 参 = 取锁(&self.参数);
            参.透明度表 = 表;
        }
        self.管理器.重绘();
    }

    /// 图层开关：立刻生效（道路/墙体变色需要重建位图，下一轮读取会做）
    pub fn 设置图层(&self, 图层: 图层开关) {
        {
            let mut 参 = 取锁(&self.参数);
            参.图层 = 图层;
        }
        self.管理器.重绘();
    }

    /// 改配色（位图颜色会在下一轮读取时重建）
    pub fn 设置配色(&self, 新配色: 配色) {
        {
            let mut 参 = 取锁(&self.参数);
            参.配色 = 新配色;
        }
        self.管理器.重绘();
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

/// 唯一的工作线程：热键 → 门控 → 读数据 → 重绘
fn 服务工作线程(
    共享: Arc<Mutex<共享状态>>,
    参数: Arc<Mutex<视图参数>>,
    管理器: Arc<l1_tools::覆盖窗口管理器>,
    停止: Arc<AtomicBool>,
    进程号: u32,
    游戏窗口: isize,
    软件窗口: isize,
) {
    l1_tools::诊断一行("服务线程启动".to_string());
    let mut 沿 = 热键::键沿::新建();
    let mut 当前可见 = false;
    let mut 挖空缓存: Option<(i32, i32, i32, i32)> = None;
    let mut 上次矩形: Option<(i32, i32, i32, i32)> = None;
    let mut 矩形变化时刻 = std::time::Instant::now() - Duration::from_secs(9);
    let mut 上次读 = std::time::Instant::now() - Duration::from_secs(9);
    let mut 上次日志 = std::time::Instant::now();
    let mut 上次日志可见 = false;
    let 本进程 = l1_tools::本进程号();
    let mut 上次配色 = 配色::默认();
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
            // 3) 挖空软件窗口那块。
            // 拖动/缩放软件本体时矩形每帧都在变，此时既不重设区域也不重绘，
            // 否则会和拖动中的模态消息循环互相拖住（表现为卡死黑屏）。
            if 启用挖空 && 软件窗口 != 0 {
                let 新矩形 = l1_tools::相对客户区矩形(软件窗口, 游戏窗口);
                if 新矩形 != 上次矩形 {
                    上次矩形 = 新矩形;
                    矩形变化时刻 = std::time::Instant::now();
                }
                if 新矩形 != 挖空缓存 && 矩形变化时刻.elapsed() >= Duration::from_millis(250)
                {
                    挖空缓存 = 新矩形;
                    管理器.设置区域(新矩形);
                }
            }
            let 正在拖动 = 矩形变化时刻.elapsed() < Duration::from_millis(250);
            if 正在拖动 {
                return;
            }
            // 4) 到点就读一次数据，读完立刻重绘（不靠签名判定）
            记一次(3, "挖空后");
            if 上次读.elapsed() >= Duration::from_millis(读间隔毫秒) {
                上次读 = std::time::Instant::now();
                let 当前配色 = 取锁(&参数).配色;
                let (上次号, 上次图) = {
                    let 锁 = 取锁(&共享);
                    (锁.静态号, 锁.整图.clone())
                };
                let 当前格 = {
                    let 锁 = 取锁(&共享);
                    锁.玩家格
                };
                // 道路/墙体被关掉时等同透明（位图要重建）
                let 图层 = 取锁(&参数).图层;
                let 当前配色 = 配色 {
                    道路: if 图层.道路 {
                        当前配色.道路
                    } else {
                        l2_logic::掩码::抠底品红
                    },
                    墙体: if 图层.墙体 {
                        当前配色.墙体
                    } else {
                        l2_logic::掩码::抠底品红
                    },
                    ..当前配色
                };
                let 换色 = 当前配色.道路 != 上次配色.道路 || 当前配色.墙体 != 上次配色.墙体;
                let 号 = if 换色 { 0 } else { 上次号 };
                let 走远了 = match (当前格, 上次标记格) {
                    (Some(a), Some(b)) => (a.0 - b.0).abs() + (a.1 - b.1).abs() > 6,
                    (Some(_), None) => true,
                    _ => false,
                };
                let 重读标记 = 走远了 || 上次标记读.elapsed() >= Duration::from_millis(750);
                记一次(4, "读数据前");
                match 一把读取(进程号, 号, 上次图.clone(), 当前配色, &上次标记, 重读标记)
                {
                    Ok(mut 新) => {
                        {
                            let 活 = 新.标记.iter().filter(|m| m.存活).count();
                            let 尸 = 新.标记.len() - 活;
                            let 分类 = |类: l1_tools::实体类| {
                                新.标记.iter().filter(|m| m.类 == 类).count()
                            };
                            l1_tools::诊断一行(format!(
                                "标记 总={} 活={} 尸={} 玩家像素={:?} 玩家格={:?} 怪={} 稀={} 传={} 箱={} 其他={}",
                                新.标记.len(), 活, 尸, 新.玩家像素, 新.玩家格,
                                分类(l1_tools::实体类::怪物),
                                分类(l1_tools::实体类::稀有),
                                分类(l1_tools::实体类::Boss),
                                分类(l1_tools::实体类::宝箱),
                                分类(l1_tools::实体类::其他)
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
                上次配色 = 当前配色;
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
