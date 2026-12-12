//! 门探针：列出全区域里所有「门/通道」类实体（含睡眠、无距离限制），
//! 打印 分类 / 完整路径 / 距离 / 是否带小地图图标，用来区分「真门（跨区域）」与普通门闸。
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
    println!("玩家格 ({}, {})，实体总数 {}", 玩家.0, 玩家.1, 行们.len());

    let 候选: Vec<_> = 行们
        .into_iter()
        .filter(|e| {
            e.分类 == "AreaTransition"
                || e.元数据.contains("Door")
                || e.元数据.contains("Transition")
                || e.元数据.contains("Portal")
                || e.元数据.contains("Gate")
        })
        .map(|e| {
            let dx = (e.格.0 - 玩家.0) as f64;
            let dy = (e.格.1 - 玩家.1) as f64;
            ((dx * dx + dy * dy).sqrt(), e)
        })
        .collect();

    let mut 候选 = 候选;
    候选.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    println!("门/通道类候选 {} 个：\n", 候选.len());
    for (距, e) in &候选 {
        println!(
            "  距{:>5.0} 格  {:<16} 图标={}  格({:>4},{:>4})  {}",
            距, e.分类, e.有图标, e.格.0, e.格.1, e.元数据
        );
    }

    println!("\n按分类统计：");
    let mut 计: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for (_, e) in &候选 {
        *计.entry(e.分类.as_str()).or_insert(0) += 1;
    }
    for (类, 数) in 计 {
        println!("  {类:<16} {数}");
    }
}
