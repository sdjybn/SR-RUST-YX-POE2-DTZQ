//! CreateDIBSection 可用性自检
#![allow(non_snake_case)]
use windows::Win32::Graphics::Gdi::*;

fn 试(宽: i32, 高: i32) {
    unsafe {
        let 屏 = GetDC(None);
        let dc = CreateCompatibleDC(Some(屏));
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
        let mut 位: *mut core::ffi::c_void = std::ptr::null_mut();
        println!("  调用前");
        match CreateDIBSection(Some(dc), &信息, DIB_RGB_COLORS, &mut 位, None, 0) {
            Ok(h) => println!("  ok {宽}x{高} bitmap={:?} bits={:?}", h.0, 位.is_null()),
            Err(e) => println!("  err {e:?}"),
        }
    }
}

fn main() {
    println!("主线程:");
    试(1920, 1017);
    println!("子线程:");
    let t = std::thread::spawn(|| 试(1920, 1017));
    let _ = t.join();
    println!("完成");
}
