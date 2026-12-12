#![allow(non_snake_case)]

use crate::编排::{视图参数, 视图模式, 偏移步长, 缩放最大, 缩放最小, 默认缩放};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_DOWN, VK_HOME, VK_LEFT, VK_NEXT, VK_PRIOR, VK_RIGHT, VK_TAB,
    VK_UP,
};

pub struct 键沿 {
    上: bool,
    下: bool,
    左: bool,
    右: bool,
    加: bool,
    减: bool,
    复位: bool,
    切换: bool,
}

impl 键沿 {
    pub fn 新建() -> Self {
        Self {
            上: false,
            下: false,
            左: false,
            右: false,
            加: false,
            减: false,
            复位: false,
            切换: false,
        }
    }
}

fn 按下(键: u16) -> bool {
    unsafe { (GetAsyncKeyState(键 as i32) as u16 & 0x8000) != 0 }
}

fn 边沿(旧: &mut bool, 当前: bool) -> bool {
    let 触发 = 当前 && !*旧;
    *旧 = 当前;
    触发
}

pub fn 处理(沿: &mut 键沿, 参: &mut 视图参数) {
    if 边沿(&mut 沿.加, 按下(VK_PRIOR.0)) {
        参.百分比 = (参.百分比 * 1.15).min(crate::编排::最大百分比);
    }
    if 边沿(&mut 沿.减, 按下(VK_NEXT.0)) {
        参.百分比 = (参.百分比 / 1.15).max(crate::编排::最小百分比);
    }
    if 边沿(&mut 沿.上, 按下(VK_UP.0)) {
        参.偏移Y -= 偏移步长;
    }
    if 边沿(&mut 沿.下, 按下(VK_DOWN.0)) {
        参.偏移Y += 偏移步长;
    }
    if 边沿(&mut 沿.左, 按下(VK_LEFT.0)) {
        参.偏移X -= 偏移步长;
    }
    if 边沿(&mut 沿.右, 按下(VK_RIGHT.0)) {
        参.偏移X += 偏移步长;
    }
    if 边沿(&mut 沿.复位, 按下(VK_HOME.0)) {
        参.百分比 = 100.0;
        参.偏移X = 0;
        参.偏移Y = 0;
    }
    // 整图对照：Ctrl+Tab（Ctrl 按住 + Tab 按下的那一下）
    let 切换键 = 按下(VK_TAB.0) && 按下(VK_CONTROL.0);
    if 边沿(&mut 沿.切换, 切换键) {
        参.模式 = match 参.模式 {
            视图模式::跟随玩家 => 视图模式::整图,
            视图模式::整图 => 视图模式::跟随玩家,
        };
    }
}