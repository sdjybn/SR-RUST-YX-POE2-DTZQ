//! 读取与矢量生成的耗时基准（每轮的「读地形 / 掩码复制 / 轮廓段生成」分开计时）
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
        let 掩码 = l2_logic::可走掩码::新建(地形.格宽, 地形.格高, 地形.可走字节.clone());
        let 复制耗时 = t1.elapsed();

        let 玩家 = l1_tools::读玩家格(句柄, &地形).unwrap_or((地形.格宽 / 2, 地形.格高 / 2));
        let 视图 = l2_logic::视图::新建(
            (960.0, 508.0),
            (玩家.0 as f64 + 0.5, 玩家.1 as f64 + 0.5),
            24.0,
            l2_logic::纵向压缩,
        );

        let t2 = Instant::now();
        let 可见段 = l2_logic::收集轮廓段(&掩码, &视图, 视图.可见格(1920, 1017));
        let 可见耗时 = t2.elapsed();

        let t3 = Instant::now();
        let 全段 = l2_logic::收集轮廓段(&掩码, &视图, (0, 0, 掩码.宽 - 1, 掩码.高 - 1));
        let 全耗时 = t3.elapsed();

        let t4 = Instant::now();
        let 实体们 = l1_tools::读地图标记(句柄, &地形, l1_tools::读玩家世界(句柄).ok());
        let 实体耗时 = t4.elapsed();

        println!(
            "第{}轮: 读地形 {:>5.1}ms 掩码 {:.2}MB 复制 {:>4.1}ms 可见段 {} 条 {:>4.2}ms 全图段 {} 条 {:>5.1}ms 实体 {} 个 {:>5.1}ms",
            轮 + 1,
            读耗时.as_secs_f64() * 1000.0,
            掩码.字节数() as f64 / 1e6,
            复制耗时.as_secs_f64() * 1000.0,
            可见段.len(),
            可见耗时.as_secs_f64() * 1000.0,
            全段.len(),
            全耗时.as_secs_f64() * 1000.0,
            实体们.len(),
            实体耗时.as_secs_f64() * 1000.0
        );
    }
}
