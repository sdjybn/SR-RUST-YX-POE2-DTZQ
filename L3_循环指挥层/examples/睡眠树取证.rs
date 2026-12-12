//! 睡眠树取证：分别从「醒着头」和「睡眠头」各走 6 个节点，把节点字节解出来对比。
//! 目的：找出为什么睡眠树的实体全部被判掉（空标记/编号/实体指针 三处哪一处不合）。
#![allow(non_snake_case)]

fn 解(块: &[u8]) -> String {
    if 块.len() < 0x30 {
        return format!("(只有 {} 字节)", 块.len());
    }
    let u32at = |偏: usize| u32::from_le_bytes([块[偏], 块[偏 + 1], 块[偏 + 2], 块[偏 + 3]]);
    let u64at = |偏: usize| {
        let mut x = [0u8; 8];
        x.copy_from_slice(&块[偏..偏 + 8]);
        u64::from_le_bytes(x)
    };
    format!(
        "空={} 编号={:<10} 实体={:#x} 左={:#x} 父={:#x} 右={:#x}",
        块[0x19],
        u32at(0x20),
        u64at(0x28),
        u64at(0x00),
        u64at(0x08),
        u64at(0x10)
    )
}

fn main() {
    let 游戏 = match l1_tools::查找游戏进程() {
        Ok(g) => g,
        Err(e) => {
            println!("找进程失败: {e}");
            return;
        }
    };
    let 句柄 = 游戏.句柄();
    let 头 = match l1_tools::实体表头转储(句柄, 0x40) {
        Some(v) => v,
        None => {
            println!("读表头失败");
            return;
        }
    };
    let (醒着头, 醒数, _) = 头.0;
    let (睡头, 睡数, _) = 头.1;
    println!("醒着头={醒着头:#x} 自报 {醒数}；睡眠头={睡头:#x} 自报 {睡数}");

    for (名, 表头, 数) in [("醒着", 醒着头, 醒数), ("睡眠", 睡头, 睡数)] {
        println!("\n=== {名}树（自报 {数}）===");
        let 节点们 = l1_tools::遍历树转储(句柄, 表头, 6);
        println!("  遍历到 {} 个节点", 节点们.len());
        for (地址, 块) in &节点们 {
            println!("  {地址:#x}: {}", 解(块));
            let 十六: Vec<String> = 块.iter().take(0x30).map(|b| format!("{b:02x}")).collect();
            println!("        {}", 十六.join(" "));
        }
    }
}
