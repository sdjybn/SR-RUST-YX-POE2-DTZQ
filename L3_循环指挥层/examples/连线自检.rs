//! 连线自检（不开窗口）：分别画「近距离」和「远距离（出屏）」两条连线，
//! 走完整上色流程，数一数线像素有没有被画出来、有没有被填色覆盖。
#![allow(non_snake_case)]
use windows::Win32::Graphics::Gdi::*;

fn 试(标签: &str, 终点: (i32, i32)) {
    let 窗宽 = 800i32;
    let 窗高 = 600i32;
    unsafe {
        let 屏 = GetDC(None);
        let 内存DC = CreateCompatibleDC(Some(屏));
        let 信息 = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: 窗宽,
                biHeight: -窗高,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut 位: *mut core::ffi::c_void = core::ptr::null_mut();
        let 段 =
            CreateDIBSection(Some(内存DC), &信息, DIB_RGB_COLORS, &mut 位, None, 0).expect("dib");
        let 旧 = SelectObject(内存DC, 段.into());
        core::ptr::write_bytes(位 as *mut u8, 0, (窗宽 * 窗高) as usize * 4);

        // 玩家在正中，画一条到终点的线（终点可以远在画外）
        let 线 = [[窗宽 / 2, 窗高 / 2, 终点.0, 终点.1]];
        // 传 COLORREF（0x00BBGGRR）= #c08040
        l1_tools::画线段组(内存DC.0 as isize, &线, 1, 0x0040_80C0);

        let 缓冲 = core::slice::from_raw_parts_mut(位 as *mut u32, (窗宽 * 窗高) as usize);
        let 上色前 = 缓冲.iter().filter(|v| **v != 0).count();
        // 表里第 0 项是道路（会做屏幕栅格化填充），门色在第 9 项
        let 表: [(u32, u8); 13] = [
            (0x00B0_B0B0, 90),
            (0x0099_FF66, 200),
            (0x0033_FF66, 255),
            (0x0040_40FF, 255),
            (0x001A_8CFF, 255),
            (0x0000_AAFF, 255),
            (0x0060_6060, 170),
            (0x0040_FFFF, 255),
            (0x00FF_60C0, 255),
            (0x0040_80C0, 200),
            (0x00FF_C040, 255),
            (0x0080_FF80, 255),
            (0x00CC_33FF, 235),
        ];
        // 模拟生产里的「绘制框」：玩家点 ±(臂+7) 与终点 ±2 合并（不钳制）
        let (px, py) = (窗宽 / 2, 窗高 / 2);
        let 框 = (
            (px - 14).min(终点.0 - 2),
            (py - 14).min(终点.1 - 2),
            (px + 14).max(终点.0 + 2),
            (py + 14).max(终点.1 + 2),
        );
        l3_command::编排::上色(缓冲, 窗宽, 窗高, Some(框), &表, None);
        let 线像素 = 缓冲
            .iter()
            .filter(|v| (**v >> 24) == 200 && (**v & 0x00FF_FFFF) != 0)
            .count();
        println!("{标签:<12} 终点={终点:?}  上色前非零={上色前:>6}  上色后线像素={线像素:>6}");

        SelectObject(内存DC, 旧);
        let _ = DeleteObject(段.into());
        let _ = DeleteDC(内存DC);
        ReleaseDC(None, 屏);
    }
}

fn main() {
    试("近距离", (500, 300));
    试("右侧出屏", (5000, 300));
    试("左侧出屏", (-5000, 300));
    试("左上出屏", (-4000, -3000));
}
