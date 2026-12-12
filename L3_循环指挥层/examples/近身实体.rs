//! 近身实体：把玩家 40 格内的所有实体（含睡眠、不过滤装饰）原样列出，
//! 用来确认「游戏里能看到的通道/对象」在实体表里长什么样。
#![allow(non_snake_case)]

fn main() {
    let 游戏 = match l1_tools::查找游戏进程() {
        Ok(g) => g,
        Err(e) => {
            println!("找进程失败: {e}");
            return;
        }
    };
    let 句柄 = 游戏.句柄();
    let 地形 = l1_tools::读地形(句柄).expect("地形");
    let 玩家 = l1_tools::读玩家格(句柄, &地形).expect("玩家");
    let 行们 = l1_tools::读实体行(句柄, &地形, true);
    println!("玩家格 ({}, {})  实体 {}", 玩家.0, 玩家.1, 行们.len());

    let mut 近: Vec<_> = 行们
        .clone()
        .into_iter()
        .filter_map(|e| {
            let dx = (e.格.0 - 玩家.0) as f64;
            let dy = (e.格.1 - 玩家.1) as f64;
            let 距 = (dx * dx + dy * dy).sqrt();
            (距 <= 40.0).then_some((距, e))
        })
        .collect();
    近.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    println!("40 格内 {} 个：", 近.len());
    for (距, e) in &近 {
        println!(
            "  距{:>5.1} 格 {:<16} 格({:>4},{:>4}) {}",
            距, e.分类, e.格.0, e.格.1, e.元数据
        );
    }

    println!("\n全表里非 Monster/Misc 的实体（前 40 个）：");
    let mut 特殊: Vec<_> = 行们
        .into_iter()
        .filter(|e| !matches!(e.分类.as_str(), "Monster" | "Misc" | "Effect" | "WorldItem"))
        .collect();
    特殊.sort_by_key(|e| e.分类.clone());
    for e in 特殊.iter().take(40) {
        println!(
            "  {:<16} 格({:>4},{:>4}) {}",
            e.分类, e.格.0, e.格.1, e.元数据
        );
    }
}
