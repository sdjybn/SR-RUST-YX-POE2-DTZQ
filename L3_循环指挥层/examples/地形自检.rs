//! 真机自检：不建窗口，只把数据面链路与掩码尺寸/内存打出来
//! cargo run --offline --example 地形自检

#![allow(non_snake_case)]

use std::time::Instant;

fn main() {
    println!("=== POE2 地图增强 地形自检 ===");
    let 启动 = Instant::now();
    let 游戏 = match l1_tools::查找游戏进程() {
        Ok(g) => g,
        Err(e) => {
            println!("找进程失败: {e}");
            return;
        }
    };
    println!("游戏进程 pid={}", 游戏.进程ID());
    match l1_tools::找游戏主窗口(游戏.进程ID()) {
        Some(h) => {
            println!("游戏窗口句柄={h:#x}");
            match l1_tools::客户区矩形(h) {
                Some(r) => println!(
                    "客户区 {:+}x{:+} @ ({:+}, {:+})",
                    r.宽度(),
                    r.高度(),
                    r.left,
                    r.top
                ),
                None => println!("客户区读取失败"),
            }
        }
        None => println!("没找到游戏主窗口"),
    }

    let 读开始 = Instant::now();
    let 地形 = match l1_tools::读地形(游戏.句柄()) {
        Ok(t) => t,
        Err(e) => {
            println!("读地形失败: {e}");
            return;
        }
    };
    let 读耗时 = 读开始.elapsed();
    let 可走数 = 地形.可走字节.iter().filter(|b| **b == 0).count();
    let 总数 = 地形.可走字节.len();
    println!(
        "地形 格 {}x{} | 可走 {} / {} ({:.1}%) | 读耗时 {:.1} ms",
        地形.格宽,
        地形.格高,
        可走数,
        总数,
        可走数 as f64 * 100.0 / 总数.max(1) as f64,
        读耗时.as_secs_f64() * 1000.0
    );

    // 与生产路径一致：走 建整图（45°，每格 4 像素）
    let 建开始 = Instant::now();
    let 图 = l2_logic::建整图(
        地形.格宽,
        地形.格高,
        |x, y| 地形.可走值(x, y) == Some(0),
        l3_command::编排::走格色,
        l3_command::编排::边缘色,
        l3_command::编排::墙色,
    );
    let 像素数 = 图.宽 as u64 * 图.高 as u64;
    let 字节 = 像素数 * 4;
    println!(
        "整图 {}x{} | {:.1} M 像素 | 位图 {:.1} MB | 建图耗时 {:.1} ms",
        图.宽,
        图.高,
        像素数 as f64 / 1e6,
        字节 as f64 / 1e6,
        建开始.elapsed().as_secs_f64() * 1000.0
    );

    match l1_tools::读玩家格(游戏.句柄(), &地形) {
        Ok((gx, gy)) => {
            let (px, py) = 图.投影.像素(gx, gy);
            println!("玩家格 ({gx}, {gy}) -> 整图像素 ({px}, {py})");
        }
        Err(e) => println!("读玩家失败: {e}"),
    }
    println!("总耗时 {:.0} ms", 启动.elapsed().as_secs_f64() * 1000.0);
}
