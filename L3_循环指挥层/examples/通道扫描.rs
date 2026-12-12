//! 通道关键词扫描：把全表实体元数据按可疑关键词过滤，找出「不是 AreaTransition 名字」的通道对象。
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
    println!("实体 {}（玩家格 {:?}）\n", 行们.len(), 玩家);

    // 先确认读到的是什么：分类直方图 + 若干样本路径
    let mut 直方: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for e in &行们 {
        *直方.entry(e.分类.clone()).or_insert(0) += 1;
    }
    let mut 项: Vec<_> = 直方.into_iter().collect();
    项.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!("分类直方图：{项:?}");
    println!("样本路径：");
    for e in 行们.iter().take(6) {
        println!("  [{}] {}", e.分类, e.元数据);
    }
    println!();

    let 词 = [
        "exit",
        "entrance",
        "cave",
        "tunnel",
        "stairs",
        "stair",
        "gate",
        "passage",
        "path",
        "bridge",
        "ship",
        "ladder",
        "portal",
        "transition",
        "door",
        "waypoint",
        "checkpoint",
        "quest",
        "objective",
        "marker",
        "sign",
        "区域",
        "入口",
        "出口",
    ];
    let mut 命中: Vec<(f64, &l1_tools::实体行)> = Vec::new();
    for e in &行们 {
        let 低 = e.元数据.to_ascii_lowercase();
        if !词.iter().any(|w| 低.contains(w)) {
            continue;
        }
        let dx = (e.格.0 - 玩家.0) as f64;
        let dy = (e.格.1 - 玩家.1) as f64;
        命中.push(((dx * dx + dy * dy).sqrt(), e));
    }
    命中.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    println!("命中 {} 个（按距离）：", 命中.len());
    for (距, e) in 命中.iter().take(40) {
        println!(
            "  距{:>6.1} 格 {:<14} 格({:>4},{:>4}) {}",
            距, e.分类, e.格.0, e.格.1, e.元数据
        );
    }
}
