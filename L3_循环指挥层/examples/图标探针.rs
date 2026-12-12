//! 图标探针：回答「带 MinimapIcon 的实体是不是都无视距离常驻」。
//! 分别在「不含睡眠 / 含睡眠」两种读法下，列出所有 有图标=true 的实体及其距离。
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
    println!(
        "地形 {}x{} 玩家格 ({}, {})\n",
        地形.格宽, 地形.格高, 玩家.0, 玩家.1
    );

    for 含睡眠 in [false, true] {
        let 行们 = l1_tools::读实体行(句柄, &地形, 含睡眠);
        let 总 = 行们.len();
        let mut 带图标: Vec<_> = 行们
            .into_iter()
            .filter(|e| e.有图标)
            .map(|e| {
                let dx = (e.格.0 - 玩家.0) as f64;
                let dy = (e.格.1 - 玩家.1) as f64;
                ((dx * dx + dy * dy).sqrt(), e)
            })
            .collect();
        带图标.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        println!(
            "===== 含睡眠={含睡眠}：实体 {总} 个，带图标 {} 个 =====",
            带图标.len()
        );
        for (距, e) in &带图标 {
            println!("  距{:>6.0} 格  {:<16} {}", 距, e.分类, e.元数据尾);
        }
        println!();
    }
}
