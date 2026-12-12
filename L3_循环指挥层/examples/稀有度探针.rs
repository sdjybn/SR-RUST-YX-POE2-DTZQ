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
        let 转储 = l1_tools::魔法属性转储(句柄值, e.地址, 0x60);
        println!("--- 距{:>4.0} 格  {}", 距, e.元数据尾);
        println!("    词缀={词缀} 生命={}/{}", 生命.0, 生命.1);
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
}
