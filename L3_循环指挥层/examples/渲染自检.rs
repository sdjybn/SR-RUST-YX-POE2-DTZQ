//! 渲染自检（不开窗口）：合成一个房间掩码，跑完整「填充 + 轮廓 + 标记 + 上色」流水线，
//! 统计各类像素数与填充覆盖率，用来量化「道路是不是连成一整片」。
#![allow(non_snake_case)]

use windows::Win32::Graphics::Gdi::*;

fn main() {
    let 窗宽 = 800i32;
    let 窗高 = 600i32;
    let 格宽 = 40i64;
    let 格高 = 30i64;
    let 每格 = 12.0f64;

    // 合成掩码：1..39 × 1..29 可走（一块完整房间），其余不可走
    let mut 位 = vec![1u8; (格宽 * 格高) as usize];
    for y in 1..格高 - 1 {
        for x in 1..格宽 - 1 {
            位[(y * 格宽 + x) as usize] = 0;
        }
    }
    let 掩码 = l2_logic::可走掩码::新建(格宽, 格高, 位);
    let 视图 = l2_logic::视图::新建(
        (窗宽 as f64 / 2.0, 窗高 as f64 / 2.0),
        (格宽 as f64 / 2.0, 格高 as f64 / 2.0),
        每格,
    );

    let 轮廓 = l2_logic::收集轮廓段(&掩码, &视图, (0, 0, 格宽 - 1, 格高 - 1));
    println!("轮廓段 {} 条", 轮廓.len());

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
        let mut 位指针: *mut core::ffi::c_void = core::ptr::null_mut();
        let 段 = CreateDIBSection(Some(内存DC), &信息, DIB_RGB_COLORS, &mut 位指针, None, 0)
            .expect("CreateDIBSection");
        let 旧 = SelectObject(内存DC, 段.into());
        core::ptr::write_bytes(位指针 as *mut u8, 0, (窗宽 * 窗高) as usize * 4);

        // 注意：这里传的是 COLORREF（0x00BBGGRR），与配色表口径一致
        l1_tools::画线段组(内存DC.0 as isize, &轮廓, 1, 0x0099_FF66);
        l1_tools::画标记(内存DC.0 as isize, 窗宽 / 2, 窗高 / 2, 0x0033_FF66, 7);

        let 缓冲 = core::slice::from_raw_parts_mut(位指针 as *mut u32, (窗宽 * 窗高) as usize);
        let 原始非零 = 缓冲.iter().filter(|v| **v != 0).count();
        let mut 样本: Vec<u32> = Vec::new();
        for v in 缓冲.iter() {
            if *v != 0 && !样本.contains(v) {
                样本.push(*v);
                if 样本.len() >= 6 {
                    break;
                }
            }
        }
        println!("上色前：非零像素 {原始非零}，出现的原始颜色 {样本:08X?}");
        let 表: [(u32, u8); 9] = [
            (0x00B0_B0B0, 90),
            (0x0099_FF66, 200),
            (0x0033_FF66, 255),
            (0x00FF_4040, 255),
            (0x00FF_8C1A, 255),
            (0x00AA_FF00, 255),
            (0x0060_6060, 170),
            (0x00FF_FF40, 255),
            (0x00FF_33CC, 235),
        ];
        l3_command::编排::上色(
            缓冲,
            窗宽,
            窗高,
            Some((0, 0, 窗宽, 窗高)),
            &表,
            Some((&掩码, &视图)),
        );

        let 全 = &*缓冲;
        let 道路 = 全
            .iter()
            .filter(|v| (**v >> 24) == 90 && (**v & 0x00FF_FFFF) != 0)
            .count();
        let 轮廓像素 = 全.iter().filter(|v| (**v >> 24) == 200).count();
        let 标记像素 = 全.iter().filter(|v| (**v >> 24) == 255).count();
        let 室内理论 = (格宽 - 2) as f64 * (格高 - 2) as f64 * 每格 * 每格;
        println!(
            "道路像素 {道路}（理论面积 {:.0}，覆盖率 {:.1}%）",
            室内理论,
            道路 as f64 * 100.0 / 室内理论
        );
        println!("轮廓像素 {轮廓像素}，标记像素 {标记像素}");

        SelectObject(内存DC, 旧);
        let _ = DeleteObject(段.into());
        let _ = DeleteDC(内存DC);
        ReleaseDC(None, 屏);
    }
}
