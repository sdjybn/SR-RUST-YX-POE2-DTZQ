//! 分类构成：统计当前区域（含睡眠）里，每一类实体各自多少，以及「其他」里都是些什么。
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
    let 行们 = l1_tools::读实体行(句柄, &地形, true);
    println!("含睡眠实体（有坐标）共 {}\n", 行们.len());

    let mut 按分类: HashMap<String, usize> = HashMap::new();
    for e in &行们 {
        *按分类.entry(e.分类.clone()).or_insert(0) += 1;
    }
    let mut 项: Vec<_> = 按分类.into_iter().collect();
    项.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!("{:<18} {:>6}", "数据面分类", "数量");
    for (类, 数) in &项 {
        println!("{类:<18} {数:>6}");
    }

    println!("\n被归到「其他」的实体，按元数据前缀（前 3 段）统计：");
    let mut 前缀: HashMap<String, usize> = HashMap::new();
    for e in &行们 {
        if l1_tools::归类为(&e.分类, &e.元数据) != l1_tools::实体类::其他 {
            continue;
        }
        let 段: Vec<&str> = e.元数据.split('/').take(4).collect();
        *前缀.entry(段.join("/")).or_insert(0) += 1;
    }
    let mut 前缀项: Vec<_> = 前缀.into_iter().collect();
    前缀项.sort_by_key(|x| std::cmp::Reverse(x.1));
    for (前, 数) in 前缀项.iter().take(12) {
        println!("  {数:>5}  {前}");
    }
}
