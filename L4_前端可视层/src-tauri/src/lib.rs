#![allow(non_snake_case)]

#[path = "命令.rs"]
pub mod 命令;
#[path = "启动.rs"]
pub mod 启动;
#[path = "状态.rs"]
pub mod 状态;

pub fn 运行() {
    启动::构建应用()
        .run(tauri::generate_context!())
        .expect("启动 POE2地图增强 失败");
}
