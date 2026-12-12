//! 实体普查：回答「哪些实体无视距离一直在表里」
//! 对比「不含睡眠 / 含睡眠」两种读法，按分类统计数量、最远距离、MinimapIcon 有无、超过 140 格的数量。
#![allow(non_snake_case)]
use std::collections::HashMap;

fn main() {
    let 游戏 = match l1_tools::查找游戏进程() {
        Ok(g) => g,
        Err(e) => {
            println!("找进程失败: {e}");
            return;
        }
    };
    let 句柄 = 游戏.句柄();
    let 地形 = match l1_tools::读地形(句柄) {
        Ok(t) => t,
        Err(e) => {
            println!("读地形失败: {e}");
            return;
        }
    };
    let 玩家 = match l1_tools::读玩家格(句柄, &地形) {
        Ok(p) => p,
        Err(e) => {
            println!("读玩家失败: {e}");
            return;
        }
    };
    println!(
        "地形 {}x{} 玩家格 ({}, {})",
        地形.格宽, 地形.格高, 玩家.0, 玩家.1
    );

    for 含睡眠 in [false, true] {
        let 开始 = std::time::Instant::now();
        let 行们 = l1_tools::读实体行(句柄, &地形, 含睡眠);
        let 耗时 = 开始.elapsed().as_secs_f64() * 1000.0;
        println!(
            "\n===== 含睡眠={含睡眠}：{} 个实体，{:.0} ms =====",
            行们.len(),
            耗时
        );
        if 行们.is_empty() {
            continue;
        }
        let mut 按类: HashMap<String, (usize, f64, usize, usize)> = HashMap::new();
        let mut 远: Vec<(f64, String, bool, String)> = Vec::new();
        for e in &行们 {
            let dx = (e.格.0 - 玩家.0) as f64;
            let dy = (e.格.1 - 玩家.1) as f64;
            let 距 = (dx * dx + dy * dy).sqrt();
            let 项 = 按类.entry(e.分类.clone()).or_insert((0, 0.0, 0, 0));
            项.0 += 1;
            项.1 = 项.1.max(距);
            if e.有图标 {
                项.2 += 1;
            }
            if 距 > 140.0 {
                项.3 += 1;
                远.push((距, e.分类.clone(), e.有图标, e.元数据尾.clone()));
            }
        }
        远.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        let mut 表: Vec<_> = 按类.into_iter().collect();
        表.sort_by_key(|x| std::cmp::Reverse(x.1 .0));
        println!(
            "{:<14} {:>6} {:>9} {:>7} {:>7}",
            "分类", "数量", "最远格", "有图标", ">140格"
        );
        for (类, (数, 最远, 图标, 远处数)) in 表 {
            println!("{类:<14} {数:>6} {最远:>9.0} {图标:>7} {远处数:>7}");
        }
        println!("\n最远的 12 个：");
        for (距, 类, 图标, 名) in 远.iter().take(12) {
            println!("  {距:>7.0} 格  {类:<12} 图标={图标}  {名}");
        }
    }
}
