#![allow(non_snake_case)]

use crate::等距投影::投影;

/// 与覆盖层抠底色一致的品红：位图里等于这个值的像素在窗口上镂空
pub const 抠底品红: u32 = 0x00FF_00FF;

pub struct 掩码图 {
    pub 投影: 投影,
    pub 像素: Vec<u32>,
}

impl 掩码图 {
    pub fn 宽(&self) -> i32 {
        self.投影.宽
    }

    pub fn 高(&self) -> i32 {
        self.投影.高
    }
}

/// 把「可走判定」画成等距位图，1 格 = 1 像素。
/// 边缘格（四邻里有一个不可走）用 边缘色，其余用 内部色 —— 这样放大后看到的是轮廓，
/// 不是一整坨实心色块。
pub fn 建掩码(
    格宽: i64, 格高: i64, 可走: impl Fn(i64, i64) -> bool, 内部色: u32, 边缘色: u32
) -> 掩码图 {
    let 投影 = 投影::新建(格宽, 格高);
    let 总 = (投影.宽 as usize) * (投影.高 as usize);
    let mut 像素 = vec![抠底品红; 总];
    let 图宽 = 投影.宽;
    for y in 0..格高 {
        for x in 0..格宽 {
            if !可走(x, y) {
                continue;
            }
            let 是边缘 = !可走(x - 1, y) || !可走(x + 1, y) || !可走(x, y - 1) || !可走(x, y + 1);
            let (px, py) = 投影.像素(x as f64, y as f64);
            if px >= 0 && py >= 0 && px < 投影.宽 && py < 投影.高 {
                像素[(py as usize) * (图宽 as usize) + (px as usize)] = if 是边缘 { 边缘色 } else { 内部色 };
            }
        }
    }
    掩码图 { 投影, 像素 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 可走格被染色其余保持抠底色() {
        let 图 = 建掩码(8, 8, |x, y| x == 4 && y == 4, 0x0011_2233, 0x0044_5566);
        let 染色 = 图.像素.iter().filter(|p| **p == 0x0011_2233).count();
        assert_eq!(染色, 1);
        assert_eq!(图.像素.iter().filter(|p| **p == 抠底品红).count(), 图.像素.len() - 1);
    }

    #[test]
    fn 全阻挡时不染色() {
        let 图 = 建掩码(8, 8, |_, _| false, 0x0011_2233, 0x0044_5566);
        assert!(图.像素.iter().all(|p| *p == 抠底品红));
    }
}