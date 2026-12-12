//! 标定：连续打印「玩家格 + 本机时间戳」，与截图做互相关即可解出格→屏幕映射
//! cargo run --offline --example 跟随量测 > 输出文件

#![allow(non_snake_case)]

use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn 毫秒() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn main() {
    let 游戏 = match l1_tools::查找游戏进程() {
        Ok(g) => g,
        Err(e) => {
            println!("ERR 找进程失败: {e}");
            return;
        }
    };
    let 句柄 = 游戏.句柄();
    let mut 地形 = match l1_tools::读地形(句柄) {
        Ok(t) => t,
        Err(e) => {
            println!("ERR 读地形失败: {e}");
            return;
        }
    };
    println!("# 绝对毫秒 玩家格x 玩家格y");
    let 开始 = std::time::Instant::now();
    let mut 上次地形 = std::time::Instant::now();
    while 开始.elapsed().as_secs() < 900 {
        if 上次地形.elapsed() >= Duration::from_secs(3) {
            if let Ok(t) = l1_tools::读地形(句柄) {
                地形 = t;
            }
            上次地形 = std::time::Instant::now();
        }
        match l1_tools::读玩家格(句柄, &地形) {
            Ok((x, y)) => println!("{} {} {}", 毫秒(), x, y),
            Err(e) => println!("{} ERR {e}", 毫秒()),
        }
        std::thread::sleep(Duration::from_millis(80));
    }
}
