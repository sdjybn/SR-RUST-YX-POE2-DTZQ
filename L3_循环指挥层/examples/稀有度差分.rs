//! 稀有度差分探针：在附近怪物里取「血上限最高」和「血上限较低」各一只，
//! 逐字节比较 ObjectMagicProperties，只打印「两边都是小整数」的差异列（稀有度枚举的形态）。
#![allow(non_snake_case)]

use windows::Win32::Foundation::HANDLE;

fn main() {
    let 游戏 = match l1_tools::查找游戏进程() {
        Ok(g) => g,
        Err(e) => {
            println!("找进程失败: {e}");
            return;
        }
    };
    let 句柄 = 游戏.句柄();
    let 句柄值 = HANDLE(句柄 as *mut _);
    let 地形 = l1_tools::读地形(句柄).expect("地形");
    let 玩家 = l1_tools::读玩家格(句柄, &地形).expect("玩家");
    let 行们 = l1_tools::读实体行(句柄, &地形, true);

    let mut 样本 = Vec::new();
    for e in 行们.into_iter().filter(|e| e.分类 == "Monster") {
        let dx = (e.格.0 - 玩家.0) as f64;
        let dy = (e.格.1 - 玩家.1) as f64;
        if (dx * dx + dy * dy).sqrt() > 120.0 {
            continue;
        }
        let Some((当前, 上限)) = l1_tools::读实体生命(句柄值, e.地址) else {
            continue;
        };
        if 上限 == 0 {
            continue;
        }
        let 转储 = l1_tools::魔法属性转储(句柄值, e.地址, 0x400);
        if 转储.len() < 0x400 {
            continue;
        }
        println!("样本 {:<44} 血 {}/{}", e.元数据尾, 当前, 上限);
        样本.push((上限, e.元数据尾.clone(), 转储));
    }
    if 样本.len() < 2 {
        println!("样本不足（需要至少两只可读血量的怪）");
        return;
    }
    println!("\n各样本在候选偏移上的值（u8 / u32）：");
    let 候选: [usize; 11] = [
        0xC3, 0x144, 0x155, 0x15D, 0x165, 0x1FD, 0x205, 0x20D, 0x28D, 0x32D, 0x335,
    ];
    print!("{:<44}", "样本");
    for c in 候选 {
        print!(" +{c:03x}",);
    }
    println!();
    for (上限, 名, 转储) in 样本.iter() {
        print!("{:<44}", format!("{} ({})", 名, 上限));
        for c in 候选 {
            let u = u32::from_le_bytes([转储[c], 转储[c + 1], 转储[c + 2], 转储[c + 3]]);
            print!(" {:>3}/{:<8}", 转储[c], u);
        }
        println!();
    }

    println!("\n候选列里「本体=3、其余≤2」的就是稀有度；如果有哪列在护卫上也是 3，那是词缀计数。");
    let 本体 = &样本[0];
    for c in 候选 {
        let 本体值 = 本体.2[c];
        let 其余: Vec<u8> = 样本[1..].iter().map(|s| s.2[c]).collect();
        if 本体值 == 3 && 其余.iter().all(|v| *v <= 2) {
            println!("  ✅ 偏移 {c:#x}：本体=3，其余={其余:?}");
        }
    }
}
