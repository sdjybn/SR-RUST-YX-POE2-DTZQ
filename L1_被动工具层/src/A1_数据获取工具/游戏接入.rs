#![allow(non_snake_case)]

use poe_current::{游戏世界, 进程};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
};

/// 必须持有游戏进程对象本身：句柄随该对象销毁而关闭，
/// 只留下 isize 的话后续所有 ReadProcessMemory 都会静默失败。
pub struct 游戏连接 {
    内部: 进程::游戏进程,
}

impl 游戏连接 {
    pub fn 进程ID(&self) -> u32 {
        self.内部.进程ID
    }

    pub fn 句柄(&self) -> isize {
        self.内部.句柄.0 as isize
    }
}

pub fn 查找游戏进程() -> Result<游戏连接, String> {
    Ok(游戏连接 {
        内部: 进程::查找进程(None)?,
    })
}

pub fn 找游戏主窗口(进程号: u32) -> Option<isize> {
    struct 载体 {
        进程号: u32,
        结果: isize,
    }
    unsafe extern "system" fn 回调(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
        let 载体 = unsafe { &mut *(lparam.0 as *mut 载体) };
        let mut pid = 0u32;
        let _ = unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        if pid != 载体.进程号 || !unsafe { IsWindowVisible(hwnd) }.as_bool() {
            return windows::core::BOOL(1);
        }
        let mut 缓冲 = [0u16; 256];
        let 长 = unsafe { GetClassNameW(hwnd, &mut 缓冲) };
        let 类名 = String::from_utf16_lossy(&缓冲[..长.max(0) as usize]);
        if 类名.to_uppercase().contains("POE") {
            载体.结果 = hwnd.0 as isize;
            return windows::core::BOOL(0);
        }
        windows::core::BOOL(1)
    }

    let mut 载体 = 载体 {
        进程号, 结果: 0
    };
    unsafe {
        let _ = EnumWindows(Some(回调), LPARAM(&mut 载体 as *mut 载体 as isize));
    }
    (载体.结果 != 0).then_some(载体.结果)
}

pub fn 客户区矩形(
    窗口句柄: isize
) -> Option<dicengku::覆盖层::覆盖窗口::覆盖矩形> {
    dicengku::窗口::获取客户区矩形(窗口句柄)
        .ok()
        .map(|r| dicengku::覆盖层::覆盖窗口::覆盖矩形::新建(r.左, r.上, r.右, r.下))
}

pub fn 读地形(句柄: isize) -> Result<游戏世界::地形, String> {
    游戏世界::读地形精简(句柄)
}

pub fn 读玩家世界坐标(句柄: isize) -> Result<(f32, f32, f32), String> {
    游戏世界::读玩家世界坐标(句柄)
}

pub fn 读玩家格(句柄: isize, 地形: &游戏世界::地形) -> Result<(i64, i64), String> {
    let (wx, wy, _) = 读玩家世界坐标(句柄)?;
    Ok(地形.格位(wx, wy))
}
/// 区域诊断：定位链路是否通、区域实例是否过校验、可走层长度与宽高是否自洽
pub fn 诊断区域(句柄: isize) -> String {
    let 句柄值 = windows::Win32::Foundation::HANDLE(句柄 as *mut _);
    let mut 出 = String::new();
    match 游戏世界::定位全局状态快(句柄) {
        Ok(状态) => 出.push_str(&format!(
            "定位全局状态快: 区域={:#x} 世界数据={:#x} 界面根={:#x} 方式={}\n",
            状态.区域实例, 状态.世界数据, 状态.界面根, 状态.定位方式
        )),
        Err(e) => 出.push_str(&format!("定位全局状态快 失败: {e}\n")),
    }
    let 区域 = match 游戏世界::找区域实例(句柄) {
        Ok(a) => {
            出.push_str(&format!("找区域实例: {a:#x}\n"));
            a
        }
        Err(e) => {
            出.push_str(&format!("找区域实例 失败: {e}\n"));
            return 出;
        }
    };
    let 宽 =
        poe_current::内存读::读值::<i32>(句柄值, 区域 + poe_current::偏移表::区域_地形宽())
            .unwrap_or(0);
    let 高 =
        poe_current::内存读::读值::<i32>(句柄值, 区域 + poe_current::偏移表::区域_地形高())
            .unwrap_or(0);
    let 层偏 = poe_current::偏移表::区域_可走层();
    let 层起 = poe_current::ui树::u64at(句柄值, 区域 + 层偏);
    let 层止 = poe_current::ui树::u64at(句柄值, 区域 + 层偏 + 8);
    let 期望 = (宽.max(0) as u64) * (高.max(0) as u64);
    出.push_str(&format!(
        "宽={宽} 高={高} 期望={期望} 可走层 {层起:#x}..{层止:#x} 长={} 校验={}\n",
        层止.saturating_sub(层起),
        游戏世界::校验区域实例(句柄, 区域)
    ));
    出
}
pub fn 读地图信息(句柄: isize) -> Result<游戏世界::地图信息, String> {
    游戏世界::读地图信息(句柄)
}
/// 可选的目标窗口（给界面「选择目标程序」用）
#[derive(Clone, Debug)]
pub struct 窗口条目 {
    pub 标题: String,
    pub pid: u32,
    pub hwnd: isize,
}

pub fn 列举窗口() -> Vec<窗口条目> {
    struct 载体 {
        结果: Vec<窗口条目>,
    }
    unsafe extern "system" fn 回调(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
        let 载体 = unsafe { &mut *(lparam.0 as *mut 载体) };
        if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
            return windows::core::BOOL(1);
        }
        let mut pid = 0u32;
        let _ = unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        if pid == 0 {
            return windows::core::BOOL(1);
        }
        let mut 标题缓冲 = [0u16; 512];
        let 长 = unsafe { GetWindowTextW(hwnd, &mut 标题缓冲) };
        let 标题 = String::from_utf16_lossy(&标题缓冲[..长.max(0) as usize])
            .trim()
            .to_string();
        if 标题.is_empty() {
            return windows::core::BOOL(1);
        }
        let mut 类名缓冲 = [0u16; 256];
        let 类长 = unsafe { GetClassNameW(hwnd, &mut 类名缓冲) };
        let 类名 = String::from_utf16_lossy(&类名缓冲[..类长.max(0) as usize]);
        // 过滤掉本产品自己的覆盖窗与界面窗
        if 类名.contains("DTZQ") || 类名.contains("OVERLAY") {
            return windows::core::BOOL(1);
        }
        载体.结果.push(窗口条目 {
            标题,
            pid,
            hwnd: hwnd.0 as isize,
        });
        windows::core::BOOL(1)
    }

    let mut 载体 = 载体 { 结果: Vec::new() };
    unsafe {
        let _ = EnumWindows(Some(回调), LPARAM(&mut 载体 as *mut 载体 as isize));
    }
    载体.结果.sort_by(|a, b| a.标题.cmp(&b.标题));
    载体.结果
}

/// 按进程号连接（界面选中的目标可能不是第一个客户端）
pub fn 连接进程(进程号: u32) -> Result<游戏连接, String> {
    let 进程 = 进程::列出游戏进程(None)
        .into_iter()
        .find(|p| p.进程ID == 进程号)
        .ok_or_else(|| format!("找不到进程 {进程号}"))?;
    Ok(游戏连接 { 内部: 进程 })
}

pub fn 窗口是否有效(句柄: isize) -> bool {
    unsafe {
        windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(HWND(句柄 as *mut _))).as_bool()
    }
}
/// 当前前台窗口是不是目标窗口（只在目标程序置顶/激活时才画）
pub fn 是前台(窗口句柄: isize) -> bool {
    unsafe {
        let 前台 = windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow();
        前台.0 as isize == 窗口句柄 && 窗口句柄 != 0
    }
}

pub fn 前台窗口() -> isize {
    unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow().0 as isize }
}
/// 「读组件」的成本半径（格）。
///
/// 只影响「稀有度 / 生命 / 名字」这些需要额外读内存的**细节**：
/// 全区域可能有几千个实体，逐个读组件要几百毫秒。
/// 显示本身**没有任何距离限制**（远处的实体照样标，只是细节按默认值）。
pub const 细节半径格: f64 = 160.0;

/// 地图上要标的实体类别
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum 实体类 {
    Boss = 0,
    稀有 = 1,
    怪物 = 2,
    事件 = 3,
    门 = 4,
    传送点 = 5,
    宝箱 = 6,
    NPC = 7,
    其他 = 8,
}

#[derive(Clone, Debug)]
pub struct 地图标记 {
    pub 格: (i64, i64),
    pub 类: 实体类,
    /// 怪物：生命 > 0 视为活着；非怪物恒为 true
    pub 存活: bool,
    /// NPC 的显示名（取自元数据最后一段；本地化名字需要数据面补字段）
    pub 名字: String,
}

fn 是事件类(分类: &str, 元数据: &str) -> bool {
    matches!(
        分类,
        "Expedition" | "Ritual" | "Breach" | "Monolith" | "Shrine" | "AbyssChest"
    ) || [
        "Ritual",
        "Breach",
        "Expedition",
        "Strongbox",
        "Shrine",
        "Trial",
        "Ultimatum",
        "Monolith",
    ]
    .iter()
    .any(|针| 元数据.contains(针))
}

/// ObjectMagicProperties 里词缀向量的条数（+0x20 begin / +0x28 end）
pub fn 读词缀条数(句柄: windows::Win32::Foundation::HANDLE, 实体: u64) -> Option<i64> {
    let omp = poe_current::游戏世界::读组件(句柄, 实体, "ObjectMagicProperties");
    if omp == 0 {
        return None;
    }
    let 读 = |偏移: u64| poe_current::内存读::读值::<u64>(句柄, omp + 偏移).ok();
    let 起 = 读(0x20)?;
    let 止 = 读(0x28)?;
    if 止 < 起 || 起 == 0 {
        return Some(0);
    }
    let 条 = (止 - 起) / 8;
    Some(条.min(99) as i64)
}

/// 从元数据路径判断稀有度：0 普通 / 1 稀有 / 2 传奇。
///
/// 实机证据（2026-12-13 稀有度探针）：传奇怪 `TwilightOrderGuardBoss@52` 只有 **2 条词缀**，
/// 而旧判据要求「词缀 ≥8 才算传奇」→ 必然把传奇判成普通。真正的标志在路径里：
/// 传奇带 Boss/Unique，稀有时带 Rare。词缀条数只作为兜底（见 读稀有度）。
pub fn 元数据稀有度(元数据: &str) -> u8 {
    let 小 = 元数据.to_ascii_lowercase();
    if 小.contains("boss") || 小.contains("unique") {
        2
    } else if 小.contains("rare") {
        1
    } else {
        0
    }
}

/// 稀有度兜底：0 普通 / 1 稀有 / 2 传奇（按词缀条数猜，只在元数据没线索时用）
/// 判据 = 词缀条数（POE2 稀有怪 3~7 条、传奇/首领 ≥8 条）
pub fn 读稀有度(句柄: windows::Win32::Foundation::HANDLE, 实体: u64) -> u8 {
    match 读词缀条数(句柄, 实体) {
        Some(条) if 条 >= 8 => 2,
        Some(条) if 条 >= 3 => 1,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::元数据稀有度;

    #[test]
    fn 装饰物一律排除() {
        use super::是装饰物;
        assert!(是装饰物(
            "Metadata/MiscellaneousObjects/DoodadNoBlocking/Rock"
        ));
        assert!(是装饰物("Metadata/MiscellaneousObjects/Doodad/Crate"));
        assert!(是装饰物(
            "Metadata/MiscellaneousObjects/Environment/WaveSprayEmitterPoint"
        ));
        assert!(是装饰物("Metadata/Critters/Seagull/SeagullNew"));
        // 真门/任务门不是装饰物
        assert!(!是装饰物(
            "Metadata/MiscellaneousObjects/AreaTransition_Animate"
        ));
        assert!(!是装饰物(
            "Metadata/Terrain/Gallows/Act4/4_8b/Objects/ChurchBackDoor"
        ));
    }

    #[test]
    fn 门只认区域通道() {
        use super::实体类;
        use super::归类;
        assert_eq!(
            归类(
                "AreaTransition",
                "Metadata/MiscellaneousObjects/AreaTransition_Animate"
            ),
            Some(实体类::门)
        );
        // 力场门与地形门都不是跨区域通道 → 不进门图层
        assert_ne!(
            归类("Misc", "Metadata/MiscellaneousObjects/BossForceFieldDoor"),
            Some(实体类::门)
        );
        assert_ne!(
            归类(
                "QuestObject",
                "Metadata/Terrain/Gallows/Act4/4_8b/Objects/ChurchBackDoor"
            ),
            Some(实体类::门)
        );
    }

    #[test]
    fn 传奇怪按元数据识别() {
        // 实机样本：传奇boss只有 2 条词缀，靠路径里的 Boss 才能认出来
        assert_eq!(
            元数据稀有度("Metadata/Monsters/TwilightOrder/TwilightOrderGuardBoss@52"),
            2
        );
        assert_eq!(元数据稀有度("Metadata/Monsters/SomeUniqueThing"), 2);
        assert_eq!(元数据稀有度("Metadata/Monsters/RareMonster/Thing"), 1);
        assert_eq!(元数据稀有度("Metadata/Monsters/ShockwaveTotem@24"), 0);
    }
}

/// 公开的归类入口：产品与诊断共用同一套判据（None 一律归「其他」，绝不丢弃）。
pub fn 归类为(分类: &str, 元数据: &str) -> 实体类 {
    归类(分类, 元数据).unwrap_or(实体类::其他)
}

/// 装饰物：永不显示（不是图层开关，读的时候就丢掉）。
///
/// 实机取证（examples/分类构成，一个区域共 10125 个可定位实体）：
///   MiscellaneousObjects/DoodadNoBlocking          7579
///   MiscellaneousObjects/Doodad                     1864
///   MiscellaneousObjects/Environment/…EmitterPoint   521
///   TileUpperDoodad_ExtendDistance                    80
///   Doodad_Distant_Max                                45
///   Metadata/Critters/**（海鸥/老鼠/鸡）              15
/// 这些占 99% 以上，而且全是场景摆件/特效/小动物，标在地图上只会糊成一片。
pub fn 是装饰物(元数据: &str) -> bool {
    元数据.contains("Doodad")
        || 元数据.contains("EmitterPoint")
        || 元数据.starts_with("Metadata/Critters/")
        || 元数据.starts_with("Metadata/Effects/")
        || 元数据.starts_with("Metadata/Terrain/") && !元数据.contains("/Objects/")
}

fn 归类(分类: &str, 元数据: &str) -> Option<实体类> {
    // 「门」= 跨区域通道，只认数据面的 AreaTransition 分类。
    // 实机证据（examples/门探针）：
    //   AreaTransition（MiscellaneousObjects/AreaTransition_Animate）带小地图图标，区域里一直存在 → 真门；
    //   MiscellaneousObjects/BossForceFieldDoor 是 Boss 力场门（分类 Misc），不跨区域；
    //   Terrain/.../Objects/ChurchBackDoor 是地形里的门（分类 QuestObject），也不跨区域。
    // 早先按「路径含 Door」判门，把这三种混成了一个图层，已改掉。
    if 分类 == "AreaTransition" {
        return Some(实体类::门);
    }
    if matches!(分类, "Waypoint" | "Portal") {
        return Some(实体类::传送点);
    }
    if matches!(分类, "Stash" | "Locker" | "Chest" | "Strongbox") {
        return Some(实体类::宝箱);
    }
    if 是事件类(分类, 元数据) {
        return Some(实体类::事件);
    }
    if 分类 == "NPC" {
        return Some(实体类::NPC);
    }
    if 分类 == "Monster" {
        return Some(实体类::怪物);
    }
    if matches!(
        分类,
        "QuestObject" | "Checkpoint" | "Well" | "TerrainObject"
    ) {
        return Some(实体类::其他);
    }
    None
}

/// 一个实体表头：节点地址、自报数量、头节点原始字节。
pub type 实体表头 = (u64, u64, Vec<u8>);

/// 从某个实体表头出发，按「左/父/右」做中序遍历，返回前 上限 个节点 (节点地址, 前 0x30 字节)。
///
/// 诊断用：用来比对「醒着树」与「睡眠树」的节点布局是否一致。
pub fn 遍历树转储(句柄: isize, 头: u64, 上限: usize) -> Vec<(u64, Vec<u8>)> {
    use poe_current::{偏移表, 内存读};
    let 句柄值 = windows::Win32::Foundation::HANDLE(句柄 as *mut _);
    let 读 = |地址: u64| 内存读::读值::<u64>(句柄值, 地址).unwrap_or(0);
    let mut 出 = Vec::new();
    if 头 == 0 {
        return 出;
    }
    let 左偏 = 偏移表::实体节点_左();
    let 右偏 = 偏移表::实体节点_右();
    let 父偏 = 偏移表::实体节点_父();
    let mut 节点 = 读(头 + 左偏);
    let mut 已见 = std::collections::HashSet::new();
    while 节点 != 0 && 节点 != 头 && 出.len() < 上限 {
        if !已见.insert(节点) {
            break;
        }
        let 块 = 内存读::读字节(句柄值, 节点, 0x30).unwrap_or_default();
        出.push((节点, 块));
        // 中序下一节点
        let 右 = 读(节点 + 右偏);
        if 右 != 头 && 右 != 0 {
            let mut n = 右;
            loop {
                let 左 = 读(n + 左偏);
                if 左 == 头 || 左 == 0 {
                    break;
                }
                n = 左;
            }
            节点 = n;
            continue;
        }
        let mut 上 = 读(节点 + 父偏);
        let mut 当前 = 节点;
        let mut 下一个 = 0u64;
        while 上 != 头 && 上 != 0 {
            if 读(上 + 左偏) == 当前 {
                下一个 = 上;
                break;
            }
            当前 = 上;
            上 = 读(上 + 父偏);
        }
        节点 = 下一个;
    }
    出
}

/// 实体表两个表头（醒着头, 睡眠头）前 `长度` 字节的原始转储 + 各自自报数量。
/// 用来判断「睡眠树」到底是不是和醒着树同一种容器结构。
pub fn 实体表头转储(句柄: isize, 长度: usize) -> Option<(实体表头, 实体表头)> {
    use poe_current::内存读;
    let 句柄值 = windows::Win32::Foundation::HANDLE(句柄 as *mut _);
    let 实例 = poe_current::游戏世界::找区域实例(句柄).ok()?;
    let 列表基 = 实例 + poe_current::偏移表::区域_实体列表();
    let 读头 = |头偏移: u64, 数偏移: u64| {
        let 头 = 内存读::读值::<u64>(句柄值, 列表基 + 头偏移).unwrap_or(0);
        let 数 = 内存读::读值::<u32>(句柄值, 列表基 + 数偏移).unwrap_or(0) as u64;
        let 块 = if 头 == 0 {
            Vec::new()
        } else {
            内存读::读字节(句柄值, 头, 长度).unwrap_or_default()
        };
        (头, 数, 块)
    };
    Some((
        读头(
            poe_current::偏移表::实体表_醒着头(),
            poe_current::偏移表::实体表_醒着数(),
        ),
        读头(
            poe_current::偏移表::实体表_睡眠头(),
            poe_current::偏移表::实体表_睡眠数(),
        ),
    ))
}

/// 区域自报的实体数量（醒着, 睡眠）。用来核对 读实体表 有没有被遍历上限截断。
pub fn 读实体自报数(句柄: isize) -> Option<(u32, u32)> {
    let 句柄值 = windows::Win32::Foundation::HANDLE(句柄 as *mut _);
    let 实例 = poe_current::游戏世界::找区域实例(句柄).ok()?;
    let 列表基 = 实例 + poe_current::偏移表::区域_实体列表();
    let 醒着 = poe_current::内存读::读值::<u32>(
        句柄值,
        列表基 + poe_current::偏移表::实体表_醒着数(),
    )
    .unwrap_or(0);
    let 睡眠 = poe_current::内存读::读值::<u32>(
        句柄值,
        列表基 + poe_current::偏移表::实体表_睡眠数(),
    )
    .unwrap_or(0);
    Some((醒着, 睡眠))
}

/// 取组件指针（诊断用；找不到返回 0）
pub fn 取组件(句柄: isize, 实体: u64, 名: &str) -> u64 {
    poe_current::游戏世界::读组件(
        windows::Win32::Foundation::HANDLE(句柄 as *mut _),
        实体,
        名,
    )
}

/// 读一段原始字节（诊断用）
pub fn 读原始(句柄: isize, 地址: u64, 长度: usize) -> Vec<u8> {
    poe_current::内存读::读字节(
        windows::Win32::Foundation::HANDLE(句柄 as *mut _),
        地址,
        长度,
    )
    .unwrap_or_default()
}

/// 列出某个实体的全部组件名（诊断用）。
///
/// 需要它的原因：读实体坐标 只从 `Render` 组件取位置，而地形地标
/// （如 .../Objects/HallLandmarkRoomMinimapIcon）没有 Render，位置就丢了。
/// 先看清它到底带哪些组件，才能决定坐标该从哪儿读。
pub fn 列组件名(句柄: isize, 实体: u64) -> Vec<String> {
    use poe_current::{ui树, 偏移表, 内存读};
    let 句柄值 = windows::Win32::Foundation::HANDLE(句柄 as *mut _);
    let mut 出 = Vec::new();
    let 详情 = ui树::u64at(句柄值, 实体 + 偏移表::实体_详情());
    let 查表 = ui树::u64at(句柄值, 详情 + 偏移表::详情_查表());
    let 表起 = ui树::u64at(句柄值, 查表 + 偏移表::查表_桶起());
    let 表止 = ui树::u64at(句柄值, 查表 + 偏移表::查表_桶止());
    let 组件起 = ui树::u64at(句柄值, 实体 + 偏移表::实体_组件起());
    let 组件止 = ui树::u64at(句柄值, 实体 + 偏移表::实体_组件止());
    if 表止 <= 表起 || 组件止 <= 组件起 {
        return 出;
    }
    let 步长 = 偏移表::桶_结构步长();
    let mut 表长 = 表止 - 表起;
    if 表长 > 128 * 步长 {
        表长 = 128 * 步长;
    }
    表长 -= 表长 % 步长;
    let Ok(表) = 内存读::读字节(句柄值, 表起, 表长 as usize) else {
        return 出;
    };
    let 组件数 = (组件止 - 组件起) / 8;
    let Ok(组件块) = 内存读::读字节(句柄值, 组件起, (组件数 * 8) as usize) else {
        return 出;
    };
    let 名字偏移 = 偏移表::桶_名字() as usize;
    let 索引偏移 = 偏移表::桶_索引() as usize;
    let mut 偏移 = 0usize;
    while 偏移 + 步长 as usize <= 表.len() {
        let 基 = 偏移 + 名字偏移;
        let 索 = 偏移 + 索引偏移;
        if 基 + 8 > 表.len() || 索 + 4 > 表.len() {
            break;
        }
        let 名字指针 = u64::from_le_bytes(表[基..基 + 8].try_into().unwrap_or([0; 8]));
        let 索引 = u32::from_le_bytes(表[索..索 + 4].try_into().unwrap_or([0; 4])) as usize;
        偏移 += 步长 as usize;
        if 索引 >= 组件数 as usize {
            continue;
        }
        // 组件数组里对应槽位是否真的有指针
        let 槽 = 索引 * 8;
        let 指针 = u64::from_le_bytes(组件块[槽..槽 + 8].try_into().unwrap_or([0; 8]));
        let 原始 = 内存读::读字节(句柄值, 名字指针, 64).unwrap_or_default();
        let 结束 = 原始.iter().position(|b| *b == 0).unwrap_or(0);
        let 名 = String::from_utf8_lossy(&原始[..结束]).to_string();
        if 名.is_empty() {
            continue;
        }
        出.push(if 指针 != 0 {
            format!("{} = {:#x}", 名, 指针)
        } else {
            format!("{名} = (空)")
        });
    }
    出
}

/// 全量实体带地址（诊断用）：(地址, 分类, 元数据)
pub fn 读实体全量地址(句柄: isize, 含睡眠: bool) -> Vec<(u64, String, String)> {
    let 实体们 = match poe_current::游戏世界::读实体表(句柄, 含睡眠) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    实体们
        .into_iter()
        .map(|e| (e.地址, e.分类.to_string(), e.元数据))
        .collect()
}

/// 全量实体（含**没有世界坐标**的）：只给诊断用。
/// 读实体行 会丢掉没有坐标的实体，而「读不到坐标的通道」恰恰可能藏在那里。
pub fn 读实体全量(句柄: isize, 含睡眠: bool) -> Vec<(String, String, bool)> {
    let 实体们 = match poe_current::游戏世界::读实体表(句柄, 含睡眠) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    实体们
        .into_iter()
        .map(|e| (e.分类.to_string(), e.元数据, e.世界.is_some()))
        .collect()
}

/// 普查用的一行实体（分类 / 是否带 MinimapIcon / 格坐标）。
///
/// 只给诊断与自检用；产品逻辑走 读地图标记。
#[derive(Clone, Debug)]
pub struct 实体行 {
    pub 地址: u64,
    pub 分类: String,
    /// 完整元数据路径（诊断用；产品逻辑只用 元数据尾）
    pub 元数据: String,
    /// 实体带 MinimapIcon 组件（= 游戏自己小地图上会给它图标）
    pub 有图标: bool,
    pub 格: (i64, i64),
    pub 元数据尾: String,
}

/// 实体生命 (当前, 上限)；读不到返回 None（探针用）
pub fn 读实体生命(
    句柄: windows::Win32::Foundation::HANDLE, 实体: u64
) -> Option<(u32, u32)> {
    poe_current::游戏世界::读实体生命资源(句柄, 实体).map(|l| (l.生命当前, l.生命上限))
}

/// ObjectMagicProperties 组件前 `长度` 字节的原始转储（稀有度探针用）。
///
/// 找稀有度字段时不要猜偏移：拿真机上的传奇/稀有/普通各打一份，比出「只有它变」的那一列。
pub fn 魔法属性转储(
    句柄: windows::Win32::Foundation::HANDLE,
    实体: u64,
    长度: usize,
) -> Vec<u8> {
    let omp = poe_current::游戏世界::读组件(句柄, 实体, "ObjectMagicProperties");
    if omp == 0 {
        return Vec::new();
    }
    poe_current::内存读::读字节(句柄, omp, 长度).unwrap_or_default()
}

/// 读实体表并换算成格；`含睡眠=true` 会把「离得远、已卸载」的那棵树也读出来。
pub fn 读实体行(
    句柄: isize,
    地形: &poe_current::游戏世界::地形,
    含睡眠: bool,
) -> Vec<实体行> {
    let 实体们 = match poe_current::游戏世界::读实体表(句柄, 含睡眠) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    实体们
        .into_iter()
        .filter_map(|e| {
            let (wx, wy, _) = e.世界?;
            Some(实体行 {
                地址: e.地址,
                分类: e.分类.to_string(),
                元数据: e.元数据.clone(),
                有图标: e.有图标,
                格: 地形.格位(wx, wy),
                元数据尾: e.元数据.rsplit('/').next().unwrap_or("").to_string(),
            })
        })
        .collect()
}

/// 读当前区域里值得标在地图上的实体，坐标已换算成格
pub fn 读地图标记(
    句柄: isize,
    地形: &poe_current::游戏世界::地形,
    玩家: Option<(f32, f32, f32)>,
) -> Vec<地图标记> {
    // 含睡眠=true：把「离得远、已卸载」那棵树也读出来 —— 产品要求「只有读不到的，没有不显示的」
    // 装饰物在「读元数据之后、读坐标/组件之前」就被丢掉：一个区域上万条 Doodad，
    // 每条要扫两遍组件，不这么筛的话读一次要 400 ms。
    let 实体们 =
        match poe_current::游戏世界::读实体表过滤(句柄, true, |元数据| !是装饰物(元数据))
        {
            Ok(v) => v,
            Err(_) => return Vec::new(),
        };
    let 句柄值 = windows::Win32::Foundation::HANDLE(句柄 as *mut _);
    let 玩家格 = 玩家.map(|(x, y, _)| 地形.格位(x, y));

    // 预扫「Boss 候选」的血量上限，用来区分传奇本体和它的技能代理/护卫。
    // 实测（稀有度差分探针）：本体 242,933 血，同名护卫/技能代理只有 2,792，占位物件 0。
    // 只对路径里带 Boss/Unique 的实体读血量，数量很少，成本可忽略。
    let mut 候选上限: Vec<u64> = Vec::new();
    for e in &实体们 {
        if 元数据稀有度(&e.元数据) == 2 {
            if let Some(l) = poe_current::游戏世界::读实体生命资源(句柄值, e.地址) {
                候选上限.push(l.生命上限 as u64);
            }
        }
    }
    // 传奇门槛：本体的血量要比「次高候选」高一个量级；只有一只候选时要求绝对值达标。
    //
    // 实测（2026-12-13）：本体 242,933，同名护卫/技能代理 2,792（差 87 倍）。
    // 早期用「最大值的 1/10」在真身不在场时会把最强的护卫推成 Boss，故改为两两差距。
    const 绝对下限: u64 = 20_000;
    候选上限.sort_unstable_by(|a, b| b.cmp(a));
    let 本体门槛 = if 候选上限.len() >= 2 {
        (候选上限[1] * 10).max(绝对下限)
    } else {
        绝对下限
    };

    let mut 出 = Vec::new();
    // 实体表里同一只怪可能出现多条（同坐标同元数据），按「格 + 元数据」去重
    let mut 已见: std::collections::HashSet<(i64, i64, String)> = std::collections::HashSet::new();
    for 实体 in 实体们 {
        // 装饰物直接丢（在读元数据之后、算坐标之前，尽量省后面的活）
        if 是装饰物(&实体.元数据) {
            continue;
        }
        let Some((wx, wy, _)) = 实体.世界 else {
            continue;
        };
        let 格 = 地形.格位(wx, wy);
        if !已见.insert((格.0, 格.1, 实体.元数据.clone())) {
            continue;
        }
        // 无距离限制：远处实体照样标（产品要求「只有读不到的，没有不显示的」）。
        // 「近」只用于决定要不要额外读组件（稀有度/生命/名字），不影响是否显示。
        let 近 = 玩家格
            .map(|(px, py)| {
                let dx = (格.0 - px) as f64;
                let dy = (格.1 - py) as f64;
                dx * dx + dy * dy <= (细节半径格 * 细节半径格)
            })
            .unwrap_or(true);
        // 未知分类也收（归到「其他实体」）：没登记过不等于不该显示
        let mut 类 = 归类为(实体.分类, &实体.元数据);
        // 怪物：用词缀条数判稀有度，再看生命判死活（只在近处读组件，避免上千次内存读）
        let mut 存活 = true;
        if matches!(类, 实体类::怪物) && 近 {
            let 生命 = poe_current::游戏世界::读实体生命资源(句柄值, 实体.地址);
            let 上限 = 生命.map(|l| l.生命上限).unwrap_or(0);
            // 元数据是主判据（Boss/Unique/Rare），词缀条数只在元数据无线索时兜底
            let 元数据稀有 = 元数据稀有度(&实体.元数据);
            let mut 稀有 = if 元数据稀有 > 0 {
                元数据稀有
            } else {
                读稀有度(句柄值, 实体.地址)
            };
            // 传奇必须同时满足：路径带 Boss/Unique、有生命、血量达到本区域候选最大值的 1/10 以上。
            // 否则就是它的护卫/技能代理（如 ...GuardBossDefence_）或占位物件（GuardBossDescry），
            // 这些实际是普通怪，退回词缀兜底判断。
            if 稀有 == 2 {
                let 达标 = 上限 > 0 && (上限 as u64) >= 本体门槛;
                if !达标 {
                    稀有 = 读稀有度(句柄值, 实体.地址).min(1);
                }
            }
            match 稀有 {
                2 => 类 = 实体类::Boss,
                1 => 类 = 实体类::稀有,
                _ => {}
            }
            if let Some(l) = 生命 {
                存活 = l.生命当前 > 0;
            }
        }
        // NPC 名字：元数据最后一段（如 Metadata/NPC/Town/CaptainFairgraves → CaptainFairgraves），
        // 只在近处取，避免给上千个实体都分配字符串。
        let 名字 = if 类 == 实体类::NPC && 近 {
            实体
                .元数据
                .rsplit('/')
                .next()
                .unwrap_or("")
                .trim_end_matches(".ot")
                .to_string()
        } else {
            String::new()
        };
        出.push(地图标记 {
            格, 类, 存活, 名字
        });
    }
    出
}
/// 取某个窗口相对另一个窗口客户区的矩形（左, 上, 右, 下）；拿不到返回 None
pub fn 相对客户区矩形(
    目标窗口: isize, 基准窗口: isize
) -> Option<(i32, i32, i32, i32)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
    unsafe {
        let 目标 = HWND(目标窗口 as *mut _);
        let 基准 = HWND(基准窗口 as *mut _);
        let mut 目标矩形 = windows::Win32::Foundation::RECT::default();
        let mut 基准矩形 = windows::Win32::Foundation::RECT::default();
        GetWindowRect(目标, &mut 目标矩形).ok()?;
        GetWindowRect(基准, &mut 基准矩形).ok()?;
        let _ = POINT { x: 0, y: 0 };
        Some((
            目标矩形.left - 基准矩形.left,
            目标矩形.top - 基准矩形.top,
            目标矩形.right - 基准矩形.left,
            目标矩形.bottom - 基准矩形.top,
        ))
    }
}
pub fn 前台进程号() -> u32 {
    unsafe {
        let 前台 = windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow();
        let mut pid = 0u32;
        let _ =
            windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(前台, Some(&mut pid));
        pid
    }
}

pub fn 本进程号() -> u32 {
    std::process::id()
}
/// 诊断用：玩家附近怪物的稀有度判据探针
pub fn 怪物诊断(句柄: isize, 半径格: f64) -> Result<String, String> {
    use poe_current::游戏世界;
    let 句柄值 = windows::Win32::Foundation::HANDLE(句柄 as *mut _);
    let 玩家 = 游戏世界::读玩家世界坐标(句柄)?;
    let 地形 = 读地形(句柄)?;
    let 玩家格 = 地形.格位(玩家.0, 玩家.1);
    let 实体们 = 游戏世界::读实体表(句柄, false)?;
    let mut 出 = String::new();
    出.push_str(&format!(
        "玩家格({},{}) 实体总数 {}\n",
        玩家格.0,
        玩家格.1,
        实体们.len()
    ));
    let mut 怪物: Vec<_> = 实体们
        .iter()
        .filter(|e| e.分类 == "Monster")
        .filter_map(|e| {
            let (x, y, _z) = e.世界?;
            let 格 = 地形.格位(x, y);
            let dx = (格.0 - 玩家格.0) as f64;
            let dy = (格.1 - 玩家格.1) as f64;
            let 距 = (dx * dx + dy * dy).sqrt();
            if 距 > 半径格 {
                return None;
            }
            Some((距, e, 格))
        })
        .collect();
    怪物.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    出.push_str(&format!("半径 {半径格:.0} 格内怪物 {} 只\n\n", 怪物.len()));
    出.push_str(" 距离  格        生命        词缀 稀有度  OMP           元数据\n");
    for (距, e, 格) in 怪物.iter().take(15) {
        let 生命 = 游戏世界::读实体生命资源(句柄值, e.地址);
        let omp = 游戏世界::读组件(句柄值, e.地址, "ObjectMagicProperties");
        let 词缀 = 读词缀条数(句柄值, e.地址).unwrap_or(-1);
        let 稀有 = match 读稀有度(句柄值, e.地址) {
            2 => "传奇",
            1 => "稀有",
            _ => "普通",
        };
        出.push_str(&format!(
            "{:5.1} ({:4},{:4})  {:>5}/{:<5}  {:4} {:4}  {:#012x} {}\n",
            距,
            格.0,
            格.1,
            生命.map(|l| l.生命当前).unwrap_or(0),
            生命.map(|l| l.生命上限).unwrap_or(0),
            词缀,
            稀有,
            omp,
            e.元数据.rsplit('/').next().unwrap_or("")
        ));
    }
    Ok(出)
}
pub fn 读玩家世界(句柄: isize) -> Result<(f32, f32, f32), String> {
    poe_current::游戏世界::读玩家世界坐标(句柄)
}
