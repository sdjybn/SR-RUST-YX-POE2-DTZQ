#![allow(non_snake_case)]

#[path = "掩码.rs"]
pub mod 掩码;
#[path = "等距投影.rs"]
pub mod 等距投影;
#[path = "视图框.rs"]
pub mod 视图框;

pub use 掩码::{建原始, 建整图, 掩码图, 整图变换, 整图掩码};
pub use 等距投影::投影;
pub use 视图框::{算整图框, 算跟随框, 贴图框, 跟随请求};
