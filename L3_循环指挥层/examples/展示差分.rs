//! 展示差分：把「含睡眠全表里有坐标的实体」和「实际生成的标记」按类别对比，
//! 找出「表里有、但没变成标记」的东西——回答「全表是不是都展示了」。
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
    let 地形 = l1_tools::读地形(句柄).expect("地形");
    let 玩家格 = l1_tools::读玩家格(句柄, &地形).expect("玩家");
    let 玩家世界 = l1_tools::读玩家世界(句柄).ok();

    let 行们 = l1_tools::读实体行(句柄, &地形, true);
    let 标记 = l1_tools::读地图标记(句柄, &地形, 玩家世界);
    println!(
        "含睡眠全表（有坐标）: {} 个；实际标记: {} 个",
        行们.len(),
        标记.len()
    );

    let mut 表计: HashMap<String, usize> = HashMap::new();
    for e in &行们 {
        let 类 = l1_tools::归类为(&e.分类, &e.元数据);
        *表计.entry(format!("{类:?}")).or_insert(0) += 1;
    }
    let mut 标记计: HashMap<String, usize> = HashMap::new();
    for m in &标记 {
        *标记计.entry(format!("{:?}", m.类)).or_insert(0) += 1;
    }

    println!("\n{:<10} {:>8} {:>8}  差异", "类别", "全表", "标记");
    let mut 键: Vec<String> = 表计.keys().cloned().collect();
    键.sort();
    let mut 总差 = 0isize;
    for 类 in 键 {
        let a = *表计.get(&类).unwrap_or(&0) as isize;
        let b = *标记计.get(&类).unwrap_or(&0) as isize;
        总差 += a - b;
        let 文 = if a != b {
            format!("少 {}", a - b)
        } else {
            "一致".to_string()
        };
        println!("{类:<10} {a:>8} {b:>8}  {文}");
    }
    println!("\n合计差（全表 - 标记）= {总差}（差额来自「同格同元数据去重」）");

    println!("\n门/传送点/NPC 逐个核对是否都有标记：");
    let mut 缺 = 0;
    for e in &行们 {
        let 类 = l1_tools::归类为(&e.分类, &e.元数据);
        if !matches!(
            类,
            l1_tools::实体类::门 | l1_tools::实体类::传送点 | l1_tools::实体类::NPC
        ) {
            continue;
        }
        let 命中 = 标记
            .iter()
            .any(|m| m.格 == e.格 && std::mem::discriminant(&m.类) == std::mem::discriminant(&类));
        if !命中 {
            缺 += 1;
            let dx = (e.格.0 - 玩家格.0) as f64;
            let dy = (e.格.1 - 玩家格.1) as f64;
            println!(
                "  缺: 距{:>6.0} 格  {:<14} 格({:>4},{:>4})  {}",
                (dx * dx + dy * dy).sqrt(),
                e.分类,
                e.格.0,
                e.格.1,
                e.元数据尾
            );
        } else {
            let dx = (e.格.0 - 玩家格.0) as f64;
            let dy = (e.格.1 - 玩家格.1) as f64;
            println!(
                "  ok: 距{:>6.0} 格  {:<14} 格({:>4},{:>4})  {}",
                (dx * dx + dy * dy).sqrt(),
                e.分类,
                e.格.0,
                e.格.1,
                e.元数据尾
            );
        }
    }
    if 缺 == 0 {
        println!("  全部有标记");
    }
}
