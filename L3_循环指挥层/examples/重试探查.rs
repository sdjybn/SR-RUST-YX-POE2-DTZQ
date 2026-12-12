#![allow(non_snake_case)]

use std::time::Duration;

fn main() {
    let 游戏 = match l1_tools::查找游戏进程() {
        Ok(g) => g,
        Err(e) => {
            println!("找进程失败: {e}");
            return;
        }
    };
    println!("pid={}", 游戏.进程ID());
    for i in 1..=8 {
        let 开始 = std::time::Instant::now();
        let 结果 = l1_tools::读地形(游戏.句柄());
        let 毫秒 = 开始.elapsed().as_secs_f64() * 1000.0;
        match 结果 {
            Ok(t) => println!(
                "第{i}次 ok 格{}x{} 可走字节{} {毫秒:.0}ms",
                t.格宽,
                t.格高,
                t.可走字节.len()
            ),
            Err(e) => println!("第{i}次 err {e} {毫秒:.0}ms"),
        }
        std::thread::sleep(Duration::from_millis(400));
    }
}
