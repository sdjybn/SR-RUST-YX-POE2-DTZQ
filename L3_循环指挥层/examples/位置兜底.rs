//! 位置兜底探针：对比「有 Render 的实体」与「只有 Positioned 的实体」的组件字节，
//! 找出 Positioned 里哪几个 float 才是世界坐标。
#![allow(non_snake_case)]

fn 转储(句柄: isize, 组件: u64, 标签: &str) {
    if 组件 == 0 {
        return;
    }
    let 块 = l1_tools::读原始(句柄, 组件, 0x60);
    println!("  {标签} @ {组件:#x}");
    for 行 in 0..块.len() / 16 {
        let 段 = &块[行 * 16..行 * 16 + 16];
        let 十六: Vec<String> = 段.iter().map(|b| format!("{b:02x}")).collect();
        let f: Vec<String> = 段
            .chunks(4)
            .map(|c| format!("{:>12.2}", f32::from_le_bytes([c[0], c[1], c[2], c[3]])))
            .collect();
        println!("    +{:02x} {:<47} {}", 行 * 16, 十六.join(" "), f.join(""));
    }
}

fn main() {
    let 游戏 = match l1_tools::查找游戏进程() {
        Ok(g) => g,
        Err(e) => {
            println!("找进程失败: {e}");
            return;
        }
    };
    let 句柄 = 游戏.句柄();
    println!("玩家世界坐标: {:?}\n", l1_tools::读玩家世界(句柄).ok());

    let 地形 = l1_tools::读地形(句柄).expect("地形");
    let 行们 = l1_tools::读实体行(句柄, &地形, true);
    let 有坐标: std::collections::HashSet<u64> = 行们.iter().map(|e| e.地址).collect();
    let 全量 = l1_tools::读实体全量地址(句柄, true);

    if let Some((地址, 分类, 元数据)) = 全量
        .iter()
        .find(|(a, c, _)| c == "Monster" && 有坐标.contains(a))
    {
        println!("[对照] {分类} {元数据}");
        转储(句柄, l1_tools::取组件(句柄, *地址, "Render"), "Render");
    }

    let 无坐标: Vec<_> = 全量
        .iter()
        .filter(|(a, _, _)| !有坐标.contains(a))
        .cloned()
        .collect();
    for (地址, 分类, 元数据) in 无坐标.iter().take(3) {
        println!("\n[无坐标] {分类} {元数据}");
        转储(
            句柄,
            l1_tools::取组件(句柄, *地址, "Positioned"),
            "Positioned",
        );
        转储(句柄, l1_tools::取组件(句柄, *地址, "Render"), "Render");
    }
}
