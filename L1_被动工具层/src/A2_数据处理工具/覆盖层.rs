#![allow(non_snake_case)]

//! 覆盖层绘制：窗口挂载 + 矢量图元。
//!
//! 位图路线（整图烘焙 → StretchBlt → 双缓冲 → 清屏）已删除：
//! 共享库在「逐像素」模式下每帧提供一块已清零的离屏 DIB，
//! 这里直接往上画矢量图元即可，不再需要第二层缓冲和品红哨兵。

use std::sync::Arc;

use dicengku::覆盖层::覆盖窗口::{
    矩形口径, 绘制回调, 覆盖目标, 覆盖窗口管理器, 覆盖窗口配置, 透明模式,
};
use windows::Win32::Foundation::COLORREF;
use windows::Win32::Graphics::Gdi::{
    CreatePen, CreateSolidBrush, DeleteObject, Ellipse, FillRect, GetStockObject, PolyPolyline,
    SelectObject, HDC, NULL_BRUSH, NULL_PEN, PS_SOLID,
};

pub struct 覆盖配置 {
    pub 窗口类名: String,
    /// 设了就切到逐像素 alpha 通道（每层各自透明度靠它；本产品的默认也是它）
    pub 逐像素: Option<逐像素映射>,
}

pub type 逐像素映射 = Arc<dyn Fn(&mut [u32], i32, i32) + Send + Sync>;

impl 覆盖配置 {
    pub fn 新建(窗口类名: &str) -> Self {
        Self {
            窗口类名: 窗口类名.to_string(),
            逐像素: None,
        }
    }

    pub fn 设置逐像素(mut self, 映射: 逐像素映射) -> Self {
        self.逐像素 = Some(映射);
        self
    }
}

pub fn 建覆盖层(
    配置: &覆盖配置, 绘制: 绘制回调
) -> Result<覆盖窗口管理器, String> {
    let mut 窗口配置 = 覆盖窗口配置::新建(&配置.窗口类名)
        // 逐像素模式下窗口级 alpha 不参与合成，这里给 255 只是让共享库的配置合法
        .设置透明(透明模式::半透明(255))
        .设置擦除背景(false)
        .设置绘制(绘制);
    if let Some(映射) = 配置.逐像素.clone() {
        窗口配置 = 窗口配置.设置逐像素(映射);
    }
    覆盖窗口管理器::新建(窗口配置)
}

/// 把覆盖窗贴到游戏客户区，并逐帧跟随（最小化时隐藏）
pub fn 挂到窗口(管理器: &覆盖窗口管理器, 窗口句柄: isize) {
    管理器.显示(覆盖目标::窗口 {
        句柄: 窗口句柄,
        口径: 矩形口径::客户区矩形,
    });
    use dicengku::覆盖层::覆盖窗口::跟随目标;
    管理器.开始跟随(
        跟随目标::矩形提供方(Arc::new(move || 客户区矩形(窗口句柄))),
        true,
    );
}

/// 摘掉覆盖层：必须先停跟随，否则跟随线程下一轮就把窗口又建回来了
pub fn 摘除(管理器: &覆盖窗口管理器) {
    管理器.停止跟随();
    管理器.隐藏();
}

fn 客户区矩形(窗口句柄: isize) -> Option<dicengku::覆盖层::覆盖窗口::覆盖矩形> {
    dicengku::窗口::获取客户区矩形(窗口句柄)
        .ok()
        .map(|r| dicengku::覆盖层::覆盖窗口::覆盖矩形::新建(r.左, r.上, r.右, r.下))
}

/// 诊断落盘（临时通道；正式日志迁移见优化方案 P6）
pub fn 诊断写(文本: String) {
    use std::io::Write;
    let 路径 = std::env::var("APPDATA")
        .map(|基| format!("{基}\\dtzq\\诊断.log"))
        .unwrap_or_else(|_| "诊断.log".to_string());
    if let Ok(mut 文件) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(路径)
    {
        let _ = writeln!(文件, "{文本}");
    }
}

/// 一次 GDI 调用画出成百上千条线段（矢量轮廓用）。
///
/// 每段是 `[x0, y0, x1, y1]`。底层用 `PolyPolyline`：把 N 条两段线打包成一次调用，
/// 比逐段 `MoveToEx/LineTo` 快一个数量级（实机轮廓段数在千级）。
pub fn 画线段组(设备上下文: isize, 段们: &[[i32; 4]], 粗细: i32, 颜色: u32) {
    if 段们.is_empty() {
        return;
    }
    let 设备上下文 = HDC(设备上下文 as *mut _);
    unsafe {
        let 画笔 = CreatePen(PS_SOLID, 粗细.max(1), COLORREF(颜色));
        if 画笔.is_invalid() {
            return;
        }
        let 旧笔 = SelectObject(设备上下文, 画笔.into());
        let mut 点们: Vec<windows::Win32::Foundation::POINT> = Vec::with_capacity(段们.len() * 2);
        let mut 计数: Vec<u32> = Vec::with_capacity(段们.len());
        for 段 in 段们 {
            点们.push(windows::Win32::Foundation::POINT {
                x: 段[0], y: 段[1]
            });
            点们.push(windows::Win32::Foundation::POINT {
                x: 段[2], y: 段[3]
            });
            计数.push(2);
        }
        let _ = PolyPolyline(设备上下文, 点们.as_ptr(), &计数);
        SelectObject(设备上下文, 旧笔);
        let _ = DeleteObject(画笔.into());
    }
}

/// 在覆盖层上写一行小字（NPC 名字等）。
///
/// 必须用 NONANTIALIASED_QUALITY：逐像素上色只认调色板里的**精确颜色**，
/// 抗锯齿字形会与黑底混出大量中间色 → 被判成未知色 → 字变成碎片
/// （实机现象：NPC 名字是一堆绿色碎块）。关掉抗锯齿后字形像素就是纯色。
pub fn 写文字(
    设备上下文: isize, 左: i32, 上: i32, 文本: &str, 字号: i32, 文字色: u32
) {
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::{
        CreateFontW, DeleteObject, SelectObject, SetBkMode, SetTextColor, TextOutW,
        CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, NONANTIALIASED_QUALITY, OUT_DEFAULT_PRECIS,
        TRANSPARENT,
    };
    if 文本.is_empty() {
        return;
    }
    let 设备上下文 = HDC(设备上下文 as *mut _);
    let 宽字符: Vec<u16> = 文本.encode_utf16().collect();
    unsafe {
        let 字体 = CreateFontW(
            -字号,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            NONANTIALIASED_QUALITY,
            0u32, // pitch = DEFAULT_PITCH, family = FF_DONTCARE（两者都是 0）
            PCWSTR::null(),
        );
        if 字体.is_invalid() {
            return;
        }
        let 旧字体 = SelectObject(设备上下文, 字体.into());
        SetBkMode(设备上下文, TRANSPARENT);
        SetTextColor(设备上下文, COLORREF(文字色));
        let _ = TextOutW(设备上下文, 左, 上, &宽字符);
        SelectObject(设备上下文, 旧字体);
        let _ = DeleteObject(字体.into());
    }
}

/// 在指定位置画一个小十字（实体标记）
pub fn 画标记(设备上下文: isize, cx: i32, cy: i32, 颜色: u32, 臂长: i32) {
    let 设备上下文 = HDC(设备上下文 as *mut _);
    unsafe {
        let 画刷 = CreateSolidBrush(COLORREF(颜色));
        if 画刷.is_invalid() {
            return;
        }
        let _ = FillRect(
            设备上下文,
            &windows::Win32::Foundation::RECT {
                left: cx - 臂长,
                top: cy - 2,
                right: cx + 臂长 + 1,
                bottom: cy + 3,
            },
            画刷,
        );
        let _ = FillRect(
            设备上下文,
            &windows::Win32::Foundation::RECT {
                left: cx - 2,
                top: cy - 臂长,
                right: cx + 3,
                bottom: cy + 臂长 + 1,
            },
            画刷,
        );
        let _ = DeleteObject(画刷.into());
    }
}

/// 细十字（玩家用）：1 像素宽
pub fn 画细标记(设备上下文: isize, cx: i32, cy: i32, 颜色: u32, 臂长: i32) {
    let 设备上下文 = HDC(设备上下文 as *mut _);
    unsafe {
        let 画刷 = CreateSolidBrush(COLORREF(颜色));
        if 画刷.is_invalid() {
            return;
        }
        let _ = FillRect(
            设备上下文,
            &windows::Win32::Foundation::RECT {
                left: cx - 臂长,
                top: cy,
                right: cx + 臂长 + 1,
                bottom: cy + 1,
            },
            画刷,
        );
        let _ = FillRect(
            设备上下文,
            &windows::Win32::Foundation::RECT {
                left: cx,
                top: cy - 臂长,
                right: cx + 1,
                bottom: cy + 臂长 + 1,
            },
            画刷,
        );
        let _ = DeleteObject(画刷.into());
    }
}

/// 空心圆（传奇怪用）
pub fn 画圆环(设备上下文: isize, cx: i32, cy: i32, 半径: i32, 线宽: i32, 颜色: u32) {
    if 半径 <= 0 || 线宽 <= 0 {
        return;
    }
    let 设备上下文 = HDC(设备上下文 as *mut _);
    unsafe {
        let 画笔 = CreatePen(PS_SOLID, 线宽, COLORREF(颜色));
        if 画笔.is_invalid() {
            return;
        }
        let 旧笔 = SelectObject(设备上下文, 画笔.into());
        let 旧刷 = SelectObject(设备上下文, GetStockObject(NULL_BRUSH));
        let _ = Ellipse(设备上下文, cx - 半径, cy - 半径, cx + 半径, cy + 半径);
        SelectObject(设备上下文, 旧刷);
        SelectObject(设备上下文, 旧笔);
        let _ = DeleteObject(画笔.into());
    }
}

/// 实心圆点
pub fn 画圆点(设备上下文: isize, cx: i32, cy: i32, 半径: i32, 颜色: u32) {
    if 半径 <= 0 {
        return;
    }
    let 设备上下文 = HDC(设备上下文 as *mut _);
    unsafe {
        let 画刷 = CreateSolidBrush(COLORREF(颜色));
        if 画刷.is_invalid() {
            return;
        }
        let 旧刷 = SelectObject(设备上下文, 画刷.into());
        let 旧笔 = SelectObject(设备上下文, GetStockObject(NULL_PEN));
        let _ = Ellipse(
            设备上下文,
            cx - 半径,
            cy - 半径,
            cx + 半径 + 1,
            cy + 半径 + 1,
        );
        SelectObject(设备上下文, 旧笔);
        SelectObject(设备上下文, 旧刷);
        let _ = DeleteObject(画刷.into());
    }
}
