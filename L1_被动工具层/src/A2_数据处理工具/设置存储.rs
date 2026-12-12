#![allow(non_snake_case)]

//! 设置持久化：`覆盖设置.json` 的读写。
//!
//! 与「火炬之光-众神所赐」同一套做法：用底层库的 `Json存储黑盒` —— 整值持有、
//! **未知键原样保留**、写入走「临时文件 + rename」原子替换，因此界面新增/删除字段
//! 不会把老用户的设置清掉。
//!
//! 键名用中文并保持稳定（改了等于丢设置）：
//! * `配色`：对象，键 = 图层名，值 = "#rrggbb"
//! * `图层`：对象，键 = 图层名，值 = 是否显示
//! * `透明度表`：对象，键 = 图层名，值 = 0~255
//! * `缩放百分比`：数字

use std::path::PathBuf;

use dicengku::杂类::json存储::Json存储黑盒;
use serde_json::Value;

pub const 键_配色: &str = "配色";
pub const 键_图层: &str = "图层";
pub const 键_透明度表: &str = "透明度表";
pub const 键_缩放百分比: &str = "缩放百分比";

pub struct 设置存储 {
    黑盒: Json存储黑盒,
}

impl 设置存储 {
    /// `默认数据` 用来在首次运行时写出一份完整文件（缺文件时黑盒会立刻落盘）。
    pub fn 新建(路径: PathBuf, 默认数据: Value) -> Self {
        Self {
            黑盒: Json存储黑盒::new(路径, Some(默认数据)),
        }
    }

    pub fn 文件路径(&self) -> PathBuf {
        self.黑盒.文件路径().to_path_buf()
    }

    /// 读一个键；不存在返回 Null（调用方自己回落默认值）。
    pub fn 获取(&self, 键: &str) -> Value {
        self.黑盒.获取(键, None)
    }

    /// 写一个键并立即落盘；失败时黑盒会把内存回滚到旧值。
    ///
    /// 值没变就直接返回：滑杆拖动每秒会触发几十次，无谓刷盘会拖慢界面。
    pub fn 保存(&self, 键: &str, 值: Value) -> Result<(), String> {
        if self.黑盒.获取(键, None) == 值 {
            return Ok(());
        }
        self.黑盒.尝试设置(键, 值, true)
    }

    /// 全部数据（诊断用，包含未知的历史键）。
    pub fn 全部(&self) -> Value {
        self.黑盒.全部数据()
    }
}
