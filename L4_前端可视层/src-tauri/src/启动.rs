#![allow(non_snake_case)]

use std::path::PathBuf;

use tauri::Manager;

use crate::状态::应用状态;

fn 配置路径(app: &tauri::AppHandle) -> PathBuf {
    目录(app).join("目标程序.json")
}

/// 设置文件与 目标程序.json 同目录（%APPDATA%\<标识>\）
fn 设置路径(app: &tauri::AppHandle) -> PathBuf {
    目录(app).join("覆盖设置.json")
}

fn 目录(app: &tauri::AppHandle) -> PathBuf {
    app.path()
        .app_config_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
}

pub fn 构建应用() -> tauri::Builder<tauri::Wry> {
    tauri::Builder::default()
        .setup(|app| {
            // 任何线程 panic 都落盘，避免"线程静默死掉"这种不可诊断状态
            let 默认钩子 = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |信息| {
                l1_tools::诊断一行(format!("PANIC: {信息}"));
                默认钩子(信息);
            }));
            let 配置路径 = 配置路径(app.handle());
            let 设置路径 = 设置路径(app.handle());
            app.manage(应用状态::新建(配置路径, 设置路径));

            let 窗口 = tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::App("index.html".into()),
            )
            .title("POE2地图增强")
            .inner_size(430.0, 840.0)
            .min_inner_size(400.0, 600.0)
            .decorations(false)
            .always_on_top(true)
            .visible(true)
            .devtools(false)
            .build()?;

            // 启动器拉起时可能一起步就被最小化，补一次还原 + 显示
            let _ = 窗口.unminimize();
            let _ = 窗口.show();
            let _ = 窗口.set_focus();

            Ok(())
        })
        .invoke_handler(crate::命令::构建处理器())
}
