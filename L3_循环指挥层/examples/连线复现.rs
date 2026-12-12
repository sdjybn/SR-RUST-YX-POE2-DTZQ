//! 连线复现：用日志里的真实坐标，画「近距离 + 屏幕外」两条线，看画布里到底有没有线像素。
#![allow(non_snake_case)]
use windows::Win32::Graphics::Gdi::*;

fn 测(标签: &str, 线段们: &[[i32; 4]], 框: (i32, i32, i32, i32)) {
    let (窗宽, 窗高) = (1920i32, 1017i32);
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
        l1_tools::画线段组(内存DC.0 as isize, 线段们, 1, 0x0040_80C0);
        let 缓冲 = core::slice::from_raw_parts_mut(位 as *mut u32, (窗宽 * 窗高) as usize);
        let 画布非零 = 缓冲.iter().filter(|v| **v != 0).count();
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
            (0x0040_80C0, 255),
            (0x00FF_C040, 255),
            (0x0080_FF80, 255),
            (0x00CC_33FF, 235),
        ];
        l3_command::编排::上色(缓冲, 窗宽, 窗高, Some(框), &表, None);
        let 门像素 = 缓冲.iter().filter(|v| (**v >> 24) == 255).count();
        println!("{标签:<26} 画布非零={画布非零:>6}  上色后门色像素={门像素:>6}  框={框:?}");
        SelectObject(内存DC, 旧);
        let _ = DeleteObject(段.into());
        let _ = DeleteDC(内存DC);
        ReleaseDC(None, 屏);
    }
}

fn main() {
    // 生产里「道路填充」会把绘制框撑成整窗，这里直接用整窗（等同于最宽松情况）
    let 全窗 = (-960, -508, 2880, 1517);
    测("单条·屏幕上方远处", &[[960, 509, 892, -2573]], 全窗);
    测(
        "两条·一远一近",
        &[[960, 509, 892, -2573], [960, 509, 926, 475]],
        全窗,
    );
    测("单条·近", &[[960, 509, 926, 475]], 全窗);
    // 只有「端点合并框」（生产里若不是道路填充撑开就是这种）
    测(
        "单条·远·端点框",
        &[[960, 509, 892, -2573]],
        (878, -2575, 974, 523),
    );
}
