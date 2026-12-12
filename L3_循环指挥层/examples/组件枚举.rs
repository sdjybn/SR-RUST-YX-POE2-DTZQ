//! 组件枚举探针：把「没有世界坐标」的实体逐个列出它们带的组件，
//! 目的是给 读实体坐标 找一条不依赖 Render 的兜底来源。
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
    let 全 = l1_tools::读实体全量(句柄, true);
    let _ = 全;

    // 直接按地址取：先用实体行拿到地址，再挑「无坐标」的那些
    let 地形 = l1_tools::读地形(句柄).expect("地形");
    let 行们 = l1_tools::读实体行(句柄, &地形, true);
    let 有坐标: std::collections::HashSet<u64> = 行们.iter().map(|e| e.地址).collect();

    let 全量 = l1_tools::读实体全量地址(句柄, true);
    let 无坐标: Vec<_> = 全量
        .into_iter()
        .filter(|(地址, _, _)| !有坐标.contains(地址))
        .collect();
    println!(
        "实体 {}，有坐标 {}，无坐标 {}\n",
        有坐标.len() + 无坐标.len(),
        有坐标.len(),
        无坐标.len()
    );

    for (地址, 分类, 元数据) in 无坐标.iter().take(6) {
        println!("--- {分类}  {元数据}");
        for 组件 in l1_tools::列组件名(句柄, *地址) {
            println!("      {组件}");
        }
    }
}
