//! 真机自检：不建窗口，只把数据面链路、掩码体积与矢量轮廓段数打出来
//! cargo run --offline --example 地形自检

#![allow(non_snake_case)]

use std::time::Instant;

fn main() {
    println!("=== POE2 地图增强 地形自检（矢量路线） ===");
    let 启动 = Instant::now();
    let 游戏 = match l1_tools::查找游戏进程() {
        Ok(g) => g,
        Err(e) => {
            println!("找进程失败: {e}");
            return;
        }
    };
    println!("游戏进程 pid={}", 游戏.进程ID());

    let 读开始 = Instant::now();
    let 地形 = match l1_tools::读地形(游戏.句柄()) {
        Ok(t) => t,
        Err(e) => {
            println!("读地形失败: {e}");
            return;
        }
    };
    let 读耗时 = 读开始.elapsed();
    let 走数 = 地形.可走字节.iter().filter(|b| **b == 0).count();
    let 总数 = 地形.可走字节.len();
    println!(
        "地形 格 {}x{} | 可走 {} / {} ({:.1}%) | 读耗时 {:.1} ms",
        地形.格宽,
        地形.格高,
        走数,
        总数,
        走数 as f64 * 100.0 / 总数.max(1) as f64,
        读耗时.as_secs_f64() * 1000.0
    );

    let 建开始 = Instant::now();
    let 掩码 = l2_logic::可走掩码::新建(地形.格宽, 地形.格高, 地形.可走字节.clone());
    println!(
        "掩码 {:.2} MB（位图路线同区域约 48.7 MB）| 复制耗时 {:.2} ms",
        掩码.字节数() as f64 / 1e6,
        建开始.elapsed().as_secs_f64() * 1000.0
    );

    let 玩家 = match l1_tools::读玩家格(游戏.句柄(), &地形) {
        Ok(v) => v,
        Err(e) => {
            println!("读玩家失败: {e}");
            return;
        }
    };
    // 与生产默认一致：24 px/格
    let 视图 = l2_logic::视图::新建(
        (960.0, 508.0),
        (玩家.0 as f64 + 0.5, 玩家.1 as f64 + 0.5),
        24.0,
        l2_logic::纵向压缩,
    );
    let (px, py) = 视图.像素(玩家.0 as f64 + 0.5, 玩家.1 as f64 + 0.5);
    println!(
        "玩家格 ({}, {}) -> 屏幕 ({:.0}, {:.0})（应为窗口中心）",
        玩家.0, 玩家.1, px, py
    );

    let 段开始 = Instant::now();
    let 可见段 = l2_logic::收集轮廓段(&掩码, &视图, 视图.可见格(1920, 1017));
    let 可见耗时 = 段开始.elapsed();
    println!(
        "可见域轮廓 {} 段 | 生成耗时 {:.2} ms",
        可见段.len(),
        可见耗时.as_secs_f64() * 1000.0
    );

    let 全开始 = Instant::now();
    let 全段 = l2_logic::收集轮廓段(&掩码, &视图, (0, 0, 掩码.宽 - 1, 掩码.高 - 1));
    println!(
        "全图轮廓 {} 段 | 生成耗时 {:.1} ms（整图模式用）",
        全段.len(),
        全开始.elapsed().as_secs_f64() * 1000.0
    );
    println!("总耗时 {:.0} ms", 启动.elapsed().as_secs_f64() * 1000.0);
}
