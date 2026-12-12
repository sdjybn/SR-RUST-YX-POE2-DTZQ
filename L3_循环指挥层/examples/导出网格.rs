//! 导出当前区域的原始可走网格（排查「像缩略图」用）
//! cargo run --offline --example 导出网格 -- <输出目录>

#![allow(non_snake_case)]

fn main() {
    let 目录 = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "导出".to_string());
    let 游戏 = match l1_tools::查找游戏进程() {
        Ok(g) => g,
        Err(e) => {
            println!("找进程失败: {e}");
            return;
        }
    };
    let 地形 = match l1_tools::读地形(游戏.句柄()) {
        Ok(t) => t,
        Err(e) => {
            println!("读地形失败: {e}");
            return;
        }
    };
    std::fs::create_dir_all(&目录).ok();
    let mut 文本 = String::with_capacity((地形.格宽 * 地形.格高) as usize + 1024);
    for y in 0..地形.格高 {
        for x in 0..地形.格宽 {
            文本.push(match 地形.可走值(x, y) {
                Some(0) => '0',
                Some(_) => '#',
                None => '?',
            });
        }
        文本.push('\n');
    }
    let 路径 = format!("{目录}/grid.txt");
    std::fs::write(&路径, 文本).ok();
    println!("已写 {路径} 格 {}x{}", 地形.格宽, 地形.格高);
    if let Ok((gx, gy)) = l1_tools::读玩家格(游戏.句柄(), &地形) {
        println!("玩家格 ({gx}, {gy})");
    }
}
