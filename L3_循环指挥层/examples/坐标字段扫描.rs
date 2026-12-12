//! 坐标字段扫描：在组件前 0x400 字节里找「像世界坐标」的 float 三元组。
//! 判据：x/y 在 (1000, 100000) 量级、z 在 (-10000, 10000)，三个都有限。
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

    let 地形 = l1_tools::读地形(句柄).expect("地形");
    let 行们 = l1_tools::读实体行(句柄, &地形, true);
    let 有坐标: std::collections::HashSet<u64> = 行们.iter().map(|e| e.地址).collect();
    let 全量 = l1_tools::读实体全量地址(句柄, true);

    if let Some((地址, _, 元数据)) = 全量
        .iter()
        .find(|(a, c, _)| c == "Monster" && 有坐标.contains(a))
    {
        let 命中 = 扫(句柄, *地址, "Render");
        println!("[对照] {元数据}");
        println!("  Render 里像坐标的偏移: {命中:?}\n");
    }

    for (地址, 分类, 元数据) in 全量.iter().filter(|(a, _, _)| !有坐标.contains(a)).take(4)
    {
        let 位 = 扫(句柄, *地址, "Positioned");
        let 渲 = 扫(句柄, *地址, "Render");
        println!("[无坐标] {分类} {元数据}");
        println!("  Positioned: {位:?}   Render: {渲:?}");
    }
}
