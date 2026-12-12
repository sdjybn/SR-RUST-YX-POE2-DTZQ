//! 区域诊断：为什么读不到地形（哪一条校验没过）
//! cargo run --offline --example 区域诊断

#![allow(non_snake_case)]

fn main() {
    println!("=== 区域诊断 ===");
    let 游戏 = match l1_tools::查找游戏进程() {
        Ok(g) => g,
        Err(e) => {
            println!("找进程失败: {e}");
            return;
        }
    };
    match l1_tools::读地图信息(游戏.句柄()) {
        Ok(信息) => println!(
            "读地图信息: {} 等级 {} 地形 {}x{} 定位方式 {}",
            信息.区域代码, 信息.区域等级, 信息.地形宽, 信息.地形高, 信息.全局.定位方式
        ),
        Err(e) => println!("读地图信息 失败: {e}"),
    }
    print!("{}", l1_tools::诊断区域(游戏.句柄()));
    match l1_tools::读地形(游戏.句柄()) {
        Ok(t) => println!(
            "读地形: 格 {}x{} 可走字节 {}",
            t.格宽,
            t.格高,
            t.可走字节.len()
        ),
        Err(e) => println!("读地形 失败: {e}"),
    }
}
