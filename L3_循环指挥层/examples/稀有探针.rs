//! 稀有怪识别探针
#![allow(non_snake_case)]

fn main() {
    let 游戏 = match l1_tools::查找游戏进程() {
        Ok(g) => g,
        Err(e) => {
            println!("找进程失败: {e}");
            return;
        }
    };
    println!("pid={}", 游戏.进程ID());
    match l1_tools::怪物诊断(游戏.句柄(), 60.0) {
        Ok(文) => println!("{文}"),
        Err(e) => println!("诊断失败: {e}"),
    }
}
