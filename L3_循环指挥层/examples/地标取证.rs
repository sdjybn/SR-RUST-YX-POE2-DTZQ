//! 地标对象取证：专门看 …MinimapIcon / Landmark 这类地形对象带的组件与坐标。
#![allow(non_snake_case)]

fn 扫(句柄: isize, 实体: u64, 组件名: &str) -> Vec<usize> {
    let 组件 = l1_tools::取组件(句柄, 实体, 组件名);
    if 组件 == 0 {
        return Vec::new();
    }
    let 块 = l1_tools::读原始(句柄, 组件, 0x400);
    let f32at = |偏: usize| {
        if 偏 + 4 > 块.len() {
            return f32::NAN;
        }
        f32::from_le_bytes([块[偏], 块[偏 + 1], 块[偏 + 2], 块[偏 + 3]])
    };
    let mut 命中 = Vec::new();
    let mut 偏 = 0usize;
    while 偏 + 12 <= 块.len() {
        let (x, y, z) = (f32at(偏), f32at(偏 + 4), f32at(偏 + 8));
        if x.is_finite() && y.is_finite() && z.is_finite() {
            let 合理 = x.abs() > 1000.0
                && x.abs() < 100000.0
                && y.abs() > 1000.0
                && y.abs() < 100000.0
                && z.abs() < 10000.0;
            if 合理 {
                命中.push(偏);
            }
        }
        偏 += 4;
    }
    命中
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
    let 全量 = l1_tools::读实体全量地址(句柄, true);

    let 目标: Vec<_> = 全量
        .iter()
        .filter(|(_, _, m)| {
            let 低 = m.to_ascii_lowercase();
            低.contains("minimapicon") || 低.contains("landmark") || 低.contains("areatransition")
        })
        .collect();
    println!("命中 {} 个：", 目标.len());
    for (地址, 分类, 元数据) in 目标.iter().take(8) {
        println!("\n--- {分类}  {元数据}");
        for 组件 in l1_tools::列组件名(句柄, *地址) {
            println!("    {组件}");
        }
        println!(
            "    坐标候选 Positioned={:?}",
            扫(句柄, *地址, "Positioned")
        );
        println!("    坐标候选 Render   ={:?}", 扫(句柄, *地址, "Render"));
    }
}
