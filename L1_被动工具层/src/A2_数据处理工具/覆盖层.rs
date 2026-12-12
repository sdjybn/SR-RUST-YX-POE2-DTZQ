#![allow(non_snake_case)]

use std::ffi::c_void;
use std::sync::Arc;

use dicengku::覆盖层::覆盖窗口::{
    覆盖窗口管理器, 覆盖窗口配置, 覆盖目标, 矩形口径, 绘制回调, 透明模式,
};
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{
    CreateSolidBrush, DeleteObject, FillRect, SetStretchBltMode, StretchDIBits, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, COLORONCOLOR, DIB_RGB_COLORS, HDC, SRCCOPY,
};

/// 覆盖层透明方式：抠底 + 窗口级 alpha（位图背景用同一品红即镂空）
pub const 抠底品红: u32 = 0x00FF_00FF;

pub struct 覆盖配置 {
    pub 窗口类名: String,
    pub 窗口Alpha: u8,
}

impl 覆盖配置 {
    pub fn 新建(窗口类名: &str) -> Self {
        Self {
            窗口类名: 窗口类名.to_string(),
            窗口Alpha: 190,
        }
    }
}

pub fn 建覆盖层(配置: &覆盖配置, 绘制: 绘制回调) -> Result<覆盖窗口管理器, String> {
    let 窗口配置 = 覆盖窗口配置::新建(&配置.窗口类名)
        .设置透明(透明模式::半透明(配置.窗口Alpha))
        .设置绘制(绘制);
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

fn 客户区矩形(窗口句柄: isize) -> Option<dicengku::覆盖层::覆盖窗口::覆盖矩形> {
    dicengku::窗口::获取客户区矩形(窗口句柄)
        .ok()
        .map(|r| dicengku::覆盖层::覆盖窗口::覆盖矩形::新建(r.左, r.上, r.右, r.下))
}

/// 把 32 位位图的一块（源）放大/平移到窗口的某处（目标）
/// 源、目标都用 (左, 上, 宽, 高)
pub fn 贴位图(
    设备上下文: isize, 图宽: i32, 图高: i32, 像素: &[u32], 源: (i32, i32, i32, i32),
    目标: (i32, i32, i32, i32)
) {
    let (源左, 源上, 源宽, 源高) = 源;
    let (目标左, 目标上, 目标宽, 目标高) = 目标;
    if 图宽 <= 0 || 图高 <= 0 || 源宽 <= 0 || 源高 <= 0 || 目标宽 <= 0 || 目标高 <= 0 {
        return;
    }
    let 信息 = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: 图宽,
            biHeight: -图高,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let 设备上下文 = HDC(设备上下文 as *mut _);
    unsafe {
        SetStretchBltMode(设备上下文, COLORONCOLOR);
        let 行数 = StretchDIBits(
            设备上下文,
            目标左,
            目标上,
            目标宽,
            目标高,
            源左,
            源上,
            源宽,
            源高,
            Some(像素.as_ptr() as *const c_void),
            &信息,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
        if 行数 == 0 {
            log::warn!("StretchDIBits 返回 0 行");
        }
    }
}

pub fn 画十字(设备上下文: isize, 窗宽: i32, 窗高: i32, 颜色: u32, 臂长: i32, 粗细: i32) {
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
    设备上下文: isize, 左: i32, 上: i32, 文字: &str, 字号: i32, 文字色: u32, 背景色: u32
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
