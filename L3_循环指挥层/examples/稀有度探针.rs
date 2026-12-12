//! 稀有度探针：打印附近怪物的元数据、词缀条数、生命、ObjectMagicProperties 前 0x60 字节。
//! 拿真机上的「传奇 / 稀有 / 普通」各一份，比出只有稀有度在变的那一列，
//! 替换掉现在「按词缀条数猜」的启发式。
#![allow(non_snake_case)]

use windows::Win32::Foundation::HANDLE;

fn main() {
    let 游戏 = match l1_tools::查找游戏进程() {
        Ok(g) => g,
        Err(e) => {
            println!("找进程失败: {e}");
            return;
        }
    };
    let 句柄 = 游戏.句柄();
    let 句柄值 = HANDLE(句柄 as *mut _);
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
    let 行们 = l1_tools::读实体行(句柄, &地形, true);
    let mut 怪物: Vec<_> = 行们
        .into_iter()
        .filter(|e| e.分类 == "Monster")
        .filter_map(|e| {
            let dx = (e.格.0 - 玩家.0) as f64;
            let dy = (e.格.1 - 玩家.1) as f64;
            let 距 = (dx * dx + dy * dy).sqrt();
            (距 <= 120.0).then_some((距, e))
        })
        .collect();
    怪物.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    println!(
        "玩家格 ({}, {})，120 格内怪物 {} 只\n",
        玩家.0,
        玩家.1,
        怪物.len()
    );

    for (距, e) in 怪物.iter().take(25) {
        let 词缀 = l1_tools::读词缀条数(句柄值, e.地址).unwrap_or(-1);
        let 生命 = l1_tools::读实体生命(句柄值, e.地址).unwrap_or((0, 0));
        let 转储 = l1_tools::魔法属性转储(句柄值, e.地址, 0x100);
        println!(
            "--- 距{:>4.0} 格  图标={}  分类={}  {}",
            距, e.有图标, e.分类, e.元数据尾
        );
        println!("    词缀={词缀} 生命={}/{}", 生命.0, 生命.1);
        if 转储.len() >= 0xB8 {
            let 值 = |偏: usize| {
                u32::from_le_bytes([转储[偏], 转储[偏 + 1], 转储[偏 + 2], 转储[偏 + 3]])
            };
            let 字节 = |偏: usize| 转储[偏];
            println!(
                "    ★ +A8={} +AC={} +B0={} +B4={} +B8={} | 字节 A8={} AC={} B0={} B4={} B8={}",
                值(0xA8),
                值(0xAC),
                值(0xB0),
                值(0xB4),
                值(0xB8),
                字节(0xA8),
                字节(0xAC),
                字节(0xB0),
                字节(0xB4),
                字节(0xB8)
            );
        }
        if 转储.is_empty() {
            println!("    (无 ObjectMagicProperties)");
        } else {
            for 行 in 0..转储.len() / 16 {
                let 段 = &转储[行 * 16..行 * 16 + 16];
                let 十六: Vec<String> = 段.iter().map(|b| format!("{b:02x}")).collect();
                let 值: Vec<String> = 段
                    .chunks(4)
                    .map(|c| format!("{:>10}", u32::from_le_bytes([c[0], c[1], c[2], c[3]])))
                    .collect();
                println!(
                    "    +{:02x}  {:<47}  {}",
                    行 * 16,
                    十六.join(" "),
                    值.join("")
                );
            }
        }
    }
    // 验证最终分类：把 读地图标记 的结果按类别打出来
    let 世界 = l1_tools::读玩家世界(句柄).ok();
    let 标记 = l1_tools::读地图标记(句柄, &地形, 世界);
    let mut 统计: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for m in &标记 {
        *统计.entry(format!("{:?}", m.类)).or_insert(0) += 1;
    }
    println!("\n=== 读地图标记 分类统计（共 {} 个）===", 标记.len());
    let mut 项: Vec<_> = 统计.into_iter().collect();
    项.sort_by_key(|x| std::cmp::Reverse(x.1));
    for (类, 数) in 项 {
        println!("  {类:<12} {数}");
    }
    println!("\n传奇(Boss)标记：");
    for m in 标记
        .iter()
        .filter(|m| matches!(m.类, l1_tools::实体类::Boss))
    {
        println!("  格({}, {})  {}", m.格.0, m.格.1, m.名字);
    }
}
