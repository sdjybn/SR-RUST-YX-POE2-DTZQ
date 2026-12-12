#![allow(non_snake_case)]

fn main() {
    println!("=== POE2 地图增强（dtzq）===");
    if let Err(e) = l3_command::运行("POE2_MAP_OVERLAY_DTZQ") {
        println!("启动失败: {e}");
    }
}
