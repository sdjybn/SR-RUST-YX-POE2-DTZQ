//! 地标坐标定位：把 HallLandmarkRoomMinimapIcon 的 Positioned / MinimapIcon 字节摊开，
//! 直接找玩家附近的坐标量级（约 38000 / 28000）。
#![allow(non_snake_case)]

fn 摊(句柄: isize, 实体: u64, 组件名: &str) {
    let 组件 = l1_tools::取组件(句柄, 实体, 组件名);
    if 组件 == 0 {
        println!("  {组件名}: 无");
        return;
    }
    let 块 = l1_tools::读原始(句柄, 组件, 0x180);
    println!("  {组件名} @ {组件:#x}（{} 字节）", 块.len());
    for 行 in 0..块.len() / 16 {
        let 段 = &块[行 * 16..行 * 16 + 16];
        let 十六: Vec<String> = 段.iter().map(|b| format!("{b:02x}")).collect();
        let f: Vec<String> = 段
            .chunks(4)
            .map(|c| {
                let v = f32::from_le_bytes([c[0], c[1], c[2], c[3]]);
                if v.is_finite() && v.abs() > 1.0 && v.abs() < 200000.0 {
                    format!("{:>11.1}", v)
                } else {
                    "          .".to_string()
                }
            })
            .collect();
        println!("    +{:03x} {:<47} {}", 行 * 16, 十六.join(" "), f.join(""));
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
    let 全量 = l1_tools::读实体全量地址(句柄, true);
    let 目标 = 全量
        .iter()
        .find(|(_, _, m)| m.contains("HallLandmarkRoomMinimapIcon"));
    let Some((地址, 分类, 元数据)) = 目标 else {
        println!("本区域没有 HallLandmarkRoomMinimapIcon（换到有它的区域再跑）");
        return;
    };
    println!("{分类} {元数据}\n");
    for 名 in ["Positioned", "MinimapIcon", "StateMachine"] {
        摊(句柄, *地址, 名);
        println!();
    }
}
