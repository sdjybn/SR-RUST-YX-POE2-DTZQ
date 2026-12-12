#![allow(non_snake_case)]

#[path = "等距投影.rs"]
pub mod 等距投影;
#[path = "掩码.rs"]
pub mod 掩码;
#[path = "视图框.rs"]
pub mod 视图框;

pub use 掩码::{建整图, 建掩码, 掩码图, 整图掩码, 整图变换};
pub use 等距投影::投影;
pub use 视图框::{算跟随框, 算整图框, 贴图框};
