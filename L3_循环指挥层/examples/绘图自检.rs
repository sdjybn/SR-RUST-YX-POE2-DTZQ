//! 绘图自检：不开窗口，直接用内存 DIB 验证「填充四边形组/画线段组」是否真的画出来了、
//! 以及颜色字节序（GDI 写进 32 位 DIB 到底是 0x00RRGGBB 还是 0x00BBGGRR）。
#![allow(non_snake_case)]

use windows::Win32::Graphics::Gdi::*;

fn main() {
    let 宽 = 800i32;
    let 高 = 600i32;
    unsafe {
        let 屏 = GetDC(None);
        let 内存DC = CreateCompatibleDC(Some(屏));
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
        let 段 = match CreateDIBSection(Some(内存DC), &信息, DIB_RGB_COLORS, &mut 位, None, 0)
        {
            Ok(h) => h,
            Err(e) => {
                println!("CreateDIBSection 失败: {e:?}");
                return;
            }
        };
        if 位.is_null() {
            println!("位指针为空");
            return;
        }
        let 旧 = SelectObject(内存DC, 段.into());
        core::ptr::write_bytes(位 as *mut u8, 0, (宽 * 高) as usize * 4);

        // 两块四边形：一块在 (50,50)-(250,250)，一块在 (400,100)-(700,300)
        let 块们: [[i32; 8]; 2] = [
            [50, 50, 250, 50, 250, 250, 50, 250],
            [400, 100, 700, 100, 700, 300, 400, 300],
        ];
        l1_tools::填充四边形组(内存DC.0 as isize, &块们, 0x00B0_B0B0);

        let 段们: [[i32; 4]; 2] = [[10, 500, 780, 500], [10, 520, 400, 560]];
        l1_tools::画线段组(内存DC.0 as isize, &段们, 1, 0x0066_FF99);

        let 像素 = core::slice::from_raw_parts(位 as *const u32, (宽 * 高) as usize);
        let 非零: Vec<u32> = 像素.iter().copied().filter(|v| *v != 0).take(8).collect();
        let 非零数 = 像素.iter().filter(|v| **v != 0).count();
        println!("非零像素 {非零数} 个；前 8 个值 = {非零:08X?}");
        let 灰 = 像素
            .iter()
            .filter(|v| (**v & 0x00FF_FFFF) == 0x00B0_B0B0)
            .count();
        let 灰反 = 像素
            .iter()
            .filter(|v| (**v & 0x00FF_FFFF) == 0x00B0_B0B0)
            .count();
        let 绿_自然 = 像素
            .iter()
            .filter(|v| (**v & 0x00FF_FFFF) == 0x66_FF99)
            .count();
        let 绿_交换 = 像素
            .iter()
            .filter(|v| (**v & 0x00FF_FFFF) == 0x99_FF66)
            .count();
        println!("灰(B0B0B0) 像素 {灰} 个（灰阶两种字节序一致，不区分）");
        println!("绿：按 RRGGBB=66FF99 命中 {绿_自然} 个；按 BBGGRR=99FF66 命中 {绿_交换} 个");
        let _ = 灰反;

        SelectObject(内存DC, 旧);
        let _ = DeleteObject(段.into());
        let _ = DeleteDC(内存DC);
        ReleaseDC(None, 屏);
    }
}
