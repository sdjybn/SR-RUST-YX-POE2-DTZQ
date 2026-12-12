#![allow(non_snake_case)]

use std::sync::Arc;

use dicengku::覆盖层::覆盖窗口::{
    矩形口径, 绘制回调, 覆盖目标, 覆盖窗口管理器, 覆盖窗口配置, 透明模式,
};
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateSolidBrush, DeleteDC, DeleteObject,
    FillRect, SelectObject, SetStretchBltMode, COLORONCOLOR, HBITMAP, HDC, HGDIOBJ, SRCCOPY,
};

/// 覆盖层透明方式：抠底 + 窗口级 alpha（位图背景用同一品红即镂空）
pub const 抠底品红: u32 = 0x00FF_00FF;

pub struct 覆盖配置 {
    pub 窗口类名: String,
    pub 窗口Alpha: u8,
    /// 设了就切到逐像素 alpha 通道（每层各自透明度靠它）
    pub 逐像素: Option<逐像素映射>,
}

pub type 逐像素映射 = Arc<dyn Fn(&mut [u32], i32, i32) + Send + Sync>;

impl 覆盖配置 {
    pub fn 新建(窗口类名: &str) -> Self {
        Self {
            窗口类名: 窗口类名.to_string(),
            窗口Alpha: 190,
            逐像素: None,
        }
    }

    pub fn 设置逐像素(mut self, 映射: 逐像素映射) -> Self {
        self.逐像素 = Some(映射);
        self
    }

    pub fn 设置Alpha(mut self, alpha: u8) -> Self {
        self.窗口Alpha = alpha;
        self
    }
}

pub fn 建覆盖层(
    配置: &覆盖配置, 绘制: 绘制回调
) -> Result<覆盖窗口管理器, String> {
    let mut 窗口配置 = 覆盖窗口配置::新建(&配置.窗口类名)
        .设置透明(透明模式::半透明(配置.窗口Alpha))
        // 绘制回调每帧铺满整窗，所以关掉系统擦除，消掉「先擦后画」那一帧闪烁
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

/// 把 32 位位图的一块（源）放大/平移到窗口的某处（目标）
/// 源、目标都用 (左, 上, 宽, 高)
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

pub fn 贴位图(
    设备上下文: isize,
    图宽: i32,
    图高: i32,
    像素: &[u32],
    源: (i32, i32, i32, i32),
    目标: (i32, i32, i32, i32),
) {
    let (源左, 源上, 源宽, 源高) = 源;
    let (目标左, 目标上, 目标宽, 目标高) = 目标;
    if 图宽 <= 0 || 图高 <= 0 || 源宽 <= 0 || 源高 <= 0 || 目标宽 <= 0 || 目标高 <= 0
    {
        return;
    }
    // 只把「用到的那一块」拷进 DIB。整图拷贝是 121MB/帧，25fps 就是 3GB/s，
    // 绘制回调会被卡住，刷新线程跟着饿死（表现为不刷新、不隐藏）。
    let 左 = 源左.max(0);
    let 上 = 源上.max(0);
    let 右 = (源左 + 源宽).min(图宽);
    let 下 = (源上 + 源高).min(图高);
    if 右 <= 左 || 下 <= 上 {
        return;
    }
    let 宽 = 右 - 左;
    let 高 = 下 - 上;
    // 源被裁掉多少，目标就按同比例缩进去
    let 缩放X = 目标宽 as f64 / 源宽 as f64;
    let 缩放Y = 目标高 as f64 / 源高 as f64;
    let 目标子左 = 目标左 + (((左 - 源左) as f64) * 缩放X) as i32;
    let 目标子上 = 目标上 + (((上 - 源上) as f64) * 缩放Y) as i32;
    let 目标子宽 = ((宽 as f64) * 缩放X).round().max(1.0) as i32;
    let 目标子高 = ((高 as f64) * 缩放Y).round().max(1.0) as i32;

    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, StretchBlt,
        BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, SRCCOPY,
    };
    let 设备上下文 = HDC(设备上下文 as *mut _);
    unsafe {
        let 信息 = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: 宽,
                biHeight: -高,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut 位: *mut core::ffi::c_void = core::ptr::null_mut();
        let 段 = match CreateDIBSection(Some(设备上下文), &信息, DIB_RGB_COLORS, &mut 位, None, 0)
        {
            Ok(段) => 段,
            Err(_) => return,
        };
        if 位.is_null() {
            let _ = DeleteObject(段.into());
            return;
        }
        let 图宽u = 图宽 as usize;
        let 宽u = 宽 as usize;
        let 目标缓冲 = 位 as *mut u32;
        for 行 in 0..高 as usize {
            let 源起 = (上 as usize + 行) * 图宽u + 左 as usize;
            let 源止 = (源起 + 宽u).min(像素.len());
            if 源止 <= 源起 {
                break;
            }
            let 行长 = 源止 - 源起;
            core::ptr::copy_nonoverlapping(像素.as_ptr().add(源起), 目标缓冲.add(行 * 宽u), 行长);
        }
        let 内存DC = CreateCompatibleDC(Some(设备上下文));
        if 内存DC.is_invalid() {
            let _ = DeleteObject(段.into());
            return;
        }
        // 缩放时用最近邻：默认的 BLACKONWHITE 会把相邻像素混色，
        // 混出来的中间色不对应任何图层，逐像素映射会把它当成杂色透出来。
        SetStretchBltMode(设备上下文, COLORONCOLOR);
        let 旧位图 = SelectObject(内存DC, 段.into());
        let _ = StretchBlt(
            设备上下文,
            目标子左,
            目标子上,
            目标子宽,
            目标子高,
            Some(内存DC),
            0,
            0,
            宽,
            高,
            SRCCOPY,
        );
        SelectObject(内存DC, 旧位图);
        let _ = DeleteDC(内存DC);
        let _ = DeleteObject(段.into());
    }
}

pub fn 画十字(
    设备上下文: isize, 窗宽: i32, 窗高: i32, 颜色: u32, 臂长: i32, 粗细: i32
) {
    let cx = 窗宽 / 2;
    let cy = 窗高 / 2;
    let 设备上下文 = HDC(设备上下文 as *mut _);
    unsafe {
        let 画刷 = CreateSolidBrush(COLORREF(颜色));
        if 画刷.is_invalid() {
            return;
        }
        let _ = FillRect(
            设备上下文,
            &RECT {
                left: cx - 臂长,
                top: cy - 粗细,
                right: cx + 臂长,
                bottom: cy + 粗细,
            },
            画刷,
        );
        let _ = FillRect(
            设备上下文,
            &RECT {
                left: cx - 粗细,
                top: cy - 臂长,
                right: cx + 粗细,
                bottom: cy + 臂长,
            },
            画刷,
        );
        let _ = DeleteObject(画刷.into());
    }
}

pub fn 写标签(
    设备上下文: isize,
    左: i32,
    上: i32,
    文字: &str,
    字号: i32,
    文字色: u32,
    背景色: u32,
) {
    dicengku::覆盖层::覆盖绘制::绘制标签(
        HDC(设备上下文 as *mut _),
        左,
        上,
        文字,
        字号,
        文字色,
        Some(背景色),
    );
}
/// 填一个实心矩形（覆盖层用位图之外的第二条画法，便于对照排查）
pub fn 填充矩形(设备上下文: isize, 左: i32, 上: i32, 右: i32, 下: i32, 颜色: u32) {
    if 右 <= 左 || 下 <= 上 {
        return;
    }
    let 设备上下文 = HDC(设备上下文 as *mut _);
    unsafe {
        let 画刷 = CreateSolidBrush(COLORREF(颜色));
        if 画刷.is_invalid() {
            return;
        }
        let _ = FillRect(
            设备上下文,
            &RECT {
                left: 左,
                top: 上,
                right: 右,
                bottom: 下,
            },
            画刷,
        );
        let _ = DeleteObject(画刷.into());
    }
}
/// 在指定位置画一个小十字（整图模式下标玩家）
pub fn 画标记(设备上下文: isize, cx: i32, cy: i32, 颜色: u32, 臂长: i32) {
    let 设备上下文 = HDC(设备上下文 as *mut _);
    unsafe {
        let 画刷 = CreateSolidBrush(COLORREF(颜色));
        if 画刷.is_invalid() {
            return;
        }
        let _ = FillRect(
            设备上下文,
            &RECT {
                left: cx - 臂长,
                top: cy - 2,
                right: cx + 臂长 + 1,
                bottom: cy + 3,
            },
            画刷,
        );
        let _ = FillRect(
            设备上下文,
            &RECT {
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
/// 把整窗涂成抠底色（=透明），用于每帧开头清屏
pub fn 清屏(设备上下文: isize, 宽: i32, 高: i32) {
    if 宽 <= 0 || 高 <= 0 {
        return;
    }
    let 设备上下文 = HDC(设备上下文 as *mut _);
    unsafe {
        let 画刷 = CreateSolidBrush(COLORREF(抠底品红));
        if 画刷.is_invalid() {
            return;
        }
        let _ = FillRect(
            设备上下文,
            &RECT {
                left: 0,
                top: 0,
                right: 宽,
                bottom: 高,
            },
            画刷,
        );
        let _ = DeleteObject(画刷.into());
    }
}
/// 双缓冲：整帧先画在内存位图上，最后一次性 BitBlt 到窗口。
/// 分层窗口上直接一段段画，合成器会把中间态也画出来 —— 那就是高频闪烁的来源。
struct 缓冲 {
    宽: i32,
    高: i32,
    内存DC: HDC,
    位图: HBITMAP,
    旧位图: HGDIOBJ,
}

impl 缓冲 {
    fn 释放(&mut self) {
        unsafe {
            SelectObject(self.内存DC, self.旧位图);
            let _ = DeleteObject(self.位图.into());
            let _ = DeleteDC(self.内存DC);
        }
    }
}

thread_local! {
    static 后缓冲: std::cell::RefCell<Option<缓冲>> = const { std::cell::RefCell::new(None) };
}

unsafe fn 建缓冲(设备上下文: HDC, 宽: i32, 高: i32) -> Option<缓冲> {
    let 内存DC = CreateCompatibleDC(Some(设备上下文));
    if 内存DC.is_invalid() {
        return None;
    }
    let 位图 = CreateCompatibleBitmap(设备上下文, 宽, 高);
    if 位图.is_invalid() {
        let _ = DeleteDC(内存DC);
        return None;
    }
    let 旧位图 = SelectObject(内存DC, 位图.into());
    Some(缓冲 {
        宽,
        高,
        内存DC,
        位图,
        旧位图,
    })
}

/// 开始一帧：返回离屏 DC（后续所有绘制都画在它上面）
pub fn 双缓冲开始(设备上下文: isize, 宽: i32, 高: i32) -> isize {
    let 设备上下文 = HDC(设备上下文 as *mut _);
    后缓冲.with(|槽| {
        let mut 槽 = 槽.borrow_mut();
        let 需重建 = match 槽.as_ref() {
            Some(b) => b.宽 != 宽 || b.高 != 高,
            None => true,
        };
        if 需重建 {
            if let Some(mut 旧) = 槽.take() {
                旧.释放();
            }
            *槽 = unsafe { 建缓冲(设备上下文, 宽, 高) };
        }
        槽.as_ref()
            .map(|b| b.内存DC.0 as isize)
            .unwrap_or(设备上下文.0 as isize)
    })
}

/// 结束一帧：一次性把离屏内容贴到窗口
pub fn 双缓冲结束(设备上下文: isize, 宽: i32, 高: i32) {
    let 目标 = HDC(设备上下文 as *mut _);
    后缓冲.with(|槽| {
        if let Some(b) = 槽.borrow().as_ref() {
            unsafe {
                let _ = BitBlt(目标, 0, 0, 宽, 高, Some(b.内存DC), 0, 0, SRCCOPY);
            }
        }
    });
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
            &RECT {
                left: cx - 臂长,
                top: cy,
                right: cx + 臂长 + 1,
                bottom: cy + 1,
            },
            画刷,
        );
        let _ = FillRect(
            设备上下文,
            &RECT {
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
    use windows::Win32::Graphics::Gdi::{
        CreatePen, Ellipse, GetStockObject, SelectObject, NULL_BRUSH, PS_SOLID,
    };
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
    use windows::Win32::Graphics::Gdi::{Ellipse, GetStockObject, NULL_PEN};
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
/// 把覆盖窗的区域挖掉一块（通常是我们的软件本体窗口），
/// 这样即便覆盖层是 TOPMOST，也绝不会盖住那块矩形。
pub fn 挖空矩形(覆盖窗: isize, 左: i32, 上: i32, 右: i32, 下: i32) {
    use windows::Win32::Graphics::Gdi::{
        CombineRgn, CreateRectRgn, DeleteObject, SetWindowRgn, RGN_DIFF,
    };
    if 覆盖窗 == 0 || 右 <= 左 || 下 <= 上 {
        return;
    }
    unsafe {
        let 覆盖 = windows::Win32::Foundation::HWND(覆盖窗 as *mut _);
        let mut 客户 = windows::Win32::Foundation::RECT::default();
        if windows::Win32::UI::WindowsAndMessaging::GetClientRect(覆盖, &mut 客户).is_err() {
            return;
        }
        let 全 = CreateRectRgn(0, 0, 客户.right, 客户.bottom);
        let 挖 = CreateRectRgn(左, 上, 右, 下);
        if 全.is_invalid() || 挖.is_invalid() {
            let _ = DeleteObject(全.into());
            let _ = DeleteObject(挖.into());
            return;
        }
        let 结果 = CombineRgn(Some(全), Some(全), Some(挖), RGN_DIFF);
        if 结果.0 > 0 {
            let _ = SetWindowRgn(覆盖, Some(全), true);
        }
        let _ = DeleteObject(挖.into());
    }
}

/// 恢复完整区域
pub fn 恢复区域(覆盖窗: isize) {
    use windows::Win32::Graphics::Gdi::SetWindowRgn;
    if 覆盖窗 == 0 {
        return;
    }
    unsafe {
        let 覆盖 = windows::Win32::Foundation::HWND(覆盖窗 as *mut _);
        let _ = SetWindowRgn(覆盖, None, true);
    }
}
