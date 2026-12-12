//! 无坐标实体扫描：列出没有世界坐标的实体，找「读不到位置的通道」。
#![allow(non_snake_case)]

fn main() {
    let 游戏 = match l1_tools::查找游戏进程() {
        Ok(g) => g,
        Err(e) => {
            println!("找进程失败: {e}");
            return;
        }
    };
    let 全 = l1_tools::读实体全量(游戏.句柄(), true);
    let 无坐标: Vec<_> = 全.iter().filter(|(_, _, 有)| !有).collect();
    println!(
        "实体 {} 个，其中没有世界坐标 {} 个\n",
        全.len(),
        无坐标.len()
    );

    let mut 直方: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for (类, _, _) in &无坐标 {
        *直方.entry(类.as_str()).or_insert(0) += 1;
    }
    let mut 项: Vec<_> = 直方.into_iter().collect();
    项.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!("无坐标实体按分类：{项:?}\n");

    let 词 = [
        "exit",
        "entrance",
        "transition",
        "portal",
        "door",
        "gate",
        "cave",
        "tunnel",
        "stairs",
        "quest",
        "checkpoint",
        "waypoint",
        "area",
    ];
    println!("无坐标实体里带通道关键词的：");
    let mut 命中 = 0;
    for (类, 元数据, _) in &无坐标 {
        let 低 = 元数据.to_ascii_lowercase();
        if 词.iter().any(|w| 低.contains(w)) {
            命中 += 1;
            println!("  {类:<14} {元数据}");
        }
    }
    if 命中 == 0 {
        println!("  （没有）");
    }

    println!("\n全部无坐标实体的元数据（前 30）：");
    for (类, 元数据, _) in 无坐标.iter().take(30) {
        println!("  {类:<14} {元数据}");
    }
}
