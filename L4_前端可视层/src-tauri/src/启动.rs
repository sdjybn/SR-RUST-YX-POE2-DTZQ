#![allow(non_snake_case)]

use std::path::PathBuf;
use std::time::Duration;

use tauri::Manager;

use crate::状态::应用状态;

fn 配置路径(app: &tauri::AppHandle) -> PathBuf {
    app.path()
        .app_config_dir()
        .map(|目录| 目录.join("目标程序.json"))
        .unwrap_or_else(|_| PathBuf::from("目标程序.json"))
}

pub fn 构建应用() -> tauri::Builder<tauri::Wry> {
    tauri::Builder::default()
        .setup(|app| {
            let 配置路径 = 配置路径(app.handle());
            app.manage(应用状态::新建(配置路径));

            let 窗口 = tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::App("index.html".into()),
            )
            .title("POE2地图增强")
            .inner_size(720.0, 460.0)
            .min_inner_size(680.0, 420.0)
            .decorations(false)
            .always_on_top(true)
            .visible(true)
            .devtools(false)
            .build()?;

            // 启动器拉起时可能一起步就被最小化，补一次还原 + 显示
            let _ = 窗口.unminimize();
            let _ = 窗口.show();
            let _ = 窗口.set_focus();
            {
                let 窗口 = 窗口.clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(Duration::from_millis(600)).await;
                    let _ = 窗口.unminimize();
                    let _ = 窗口.show();
                });
            }

            Ok(())
        })
        .invoke_handler(crate::命令::构建处理器())
}
