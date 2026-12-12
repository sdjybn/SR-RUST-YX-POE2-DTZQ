//! 分树对账：数据面自报「醒着/睡眠」数量 vs 我们实际读到的数量。
//! 实读 < 自报 → 是我们读漏（遍历上限/逻辑问题）；实读 == 自报 → 游戏真的没这个实体。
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

    let 自报 = l1_tools::读实体自报数(句柄);
    let 醒着 = l1_tools::读实体行(句柄, &地形, false);
    let 全部 = l1_tools::读实体行(句柄, &地形, true);

    match 自报 {
        Some((n, m)) => println!("数据面自报：醒着 {n}，睡眠 {m}，合计 {}", n + m),
        None => println!("数据面自报：读不到"),
    }
    println!("实际读到：不含睡眠 {}，含睡眠 {}", 醒着.len(), 全部.len());
    println!("（注意：读实体行 只保留有世界坐标的实体，所以实读一般少于自报）");

    // 单看「门」：两种读法下各有多少
    let 门数 = |列表: &[l1_tools::实体行]| {
        列表
            .iter()
            .filter(|e| l1_tools::归类为(&e.分类, &e.元数据) == l1_tools::实体类::门)
            .count()
    };
    println!("门：不含睡眠 {} 个，含睡眠 {} 个", 门数(&醒着), 门数(&全部));

    let 玩家 = l1_tools::读玩家格(句柄, &地形).expect("玩家");
    println!("\n含睡眠读法下的门：");
    for e in &全部 {
        if l1_tools::归类为(&e.分类, &e.元数据) != l1_tools::实体类::门 {
            continue;
        }
        let dx = (e.格.0 - 玩家.0) as f64;
        let dy = (e.格.1 - 玩家.1) as f64;
        println!(
            "  距{:>6.0} 格  格({:>4},{:>4})  {}",
            (dx * dx + dy * dy).sqrt(),
            e.格.0,
            e.格.1,
            e.元数据尾
        );
    }
    println!("\n=== 两个表头的原始字节 ===");
    if let Some(((醒头, 醒数, 醒块), (睡头, 睡数, 睡块))) = l1_tools::实体表头转储(句柄, 0x40)
    {
        println!("醒着头={醒头:#x} 自报数={醒数}");
        打块(&醒块);
        println!("睡眠头={睡头:#x} 自报数={睡数}");
        打块(&睡块);
    }
}

fn 打块(块: &[u8]) {
    for 行 in 0..块.len() / 16 {
        let 段 = &块[行 * 16..行 * 16 + 16];
        let 十六: Vec<String> = 段.iter().map(|b| format!("{b:02x}")).collect();
        println!("  +{:02x} {}", 行 * 16, 十六.join(" "));
    }
}
