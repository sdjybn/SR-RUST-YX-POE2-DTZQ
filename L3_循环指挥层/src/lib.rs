#![allow(non_snake_case)]

#[path = "编排.rs"]
pub mod 编排;
#[path = "热键.rs"]
pub mod 热键;

pub use 编排::{
    一把读取, 取锁, 覆盖快照, 覆盖服务, 共享状态, 视图参数, 视图模式, 默认视图参数, 配色,
    默认窗口类名, 运行, 默认缩放,
};