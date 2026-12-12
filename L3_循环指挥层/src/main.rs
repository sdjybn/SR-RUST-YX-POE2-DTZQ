#![allow(non_snake_case)]

fn main() {
    println!("=== POE2 地图增强（dtzq）===");
    if let Err(e) = l3_command::运行(l3_command::默认窗口类名) {
        println!("启动失败: {e}");
    }
}
