#![allow(non_snake_case)]

use poe_current::{游戏世界, 进程};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowThreadProcessId, IsWindowVisible,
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

    let mut 载体 = 载体 { 进程号, 结果: 0 };
    unsafe {
        let _ = EnumWindows(Some(回调), LPARAM(&mut 载体 as *mut 载体 as isize));
    }
    (载体.结果 != 0).then_some(载体.结果)
}

pub fn 客户区矩形(窗口句柄: isize) -> Option<dicengku::覆盖层::覆盖窗口::覆盖矩形> {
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
    let 宽 = poe_current::内存读::读值::<i32>(句柄值, 区域 + poe_current::偏移表::区域_地形宽())
        .unwrap_or(0);
    let 高 = poe_current::内存读::读值::<i32>(句柄值, 区域 + poe_current::偏移表::区域_地形高())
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