//! 建图与读取耗时基准
#![allow(non_snake_case)]
use std::time::Instant;

fn main() {
    let 游戏 = match l1_tools::查找游戏进程() {
        Ok(g) => g,
        Err(e) => {
            println!("找进程失败: {e}");
            return;
        }
    };
    let 句柄 = 游戏.句柄();
    for 轮 in 0..3 {
        let t0 = Instant::now();
        let 地形 = match l1_tools::读地形(句柄) {
            Ok(t) => t,
            Err(e) => {
                println!("读地形失败: {e}");
                return;
            }
        };
        let 读耗时 = t0.elapsed();

        let t1 = Instant::now();
        let 图 = l2_logic::建整图(
            地形.格宽,
            地形.格高,
            |x, y| 地形.可走值(x, y) == Some(0),
            0x00B0B0B0,
            0x00404040,
            l2_logic::掩码::抠底品红,
        );
        let 建图耗时 = t1.elapsed();
        println!(
            "第{}轮: 读地形 {:>6.1}ms  建图 {:>6.1}ms  图 {}x{}  格 {}x{}",
            轮 + 1,
            读耗时.as_secs_f64() * 1000.0,
            建图耗时.as_secs_f64() * 1000.0,
            图.宽,
            图.高,
            地形.格宽,
            地形.格高
        );

        let t2 = Instant::now();
        let 实体们 = l1_tools::读地图标记(句柄, &地形, l1_tools::读玩家世界(句柄).ok());
        println!(
            "        读实体标记 {:>6.1}ms  标记 {} 个",
            t2.elapsed().as_secs_f64() * 1000.0,
            实体们.len()
        );
    }
}
