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
    格宽: i64, 格高: i64, 可走: impl Fn(i64, i64) -> bool, 内部色: u32, 边缘色: u32, 墙色: u32
) -> 掩码图 {
    let 投影 = 投影::新建(格宽, 格高);
    let 总 = (投影.宽 as usize) * (投影.高 as usize);
    let mut 像素 = vec![抠底品红; 总];
    let 图宽 = 投影.宽;
    for y in 0..格高 {
        for x in 0..格宽 {
            let 是边缘 = !可走(x - 1, y) || !可走(x + 1, y) || !可走(x, y - 1) || !可走(x, y + 1);
            let (px, py) = 投影.像素(x as f64, y as f64);
            if px >= 0 && py >= 0 && px < 投影.宽 && py < 投影.高 {
                像素[(py as usize) * (图宽 as usize) + (px as usize)] = if !可走(x, y) {
                    墙色
                } else if 是边缘 {
                    边缘色
                } else {
                    内部色
                };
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
        let 图 = 建掩码(8, 8, |x, y| x == 4 && y == 4, 0x0011_2233, 0x0044_5566, 0x0000_0000);
        let 染色 = 图.像素.iter().filter(|p| **p == 0x0011_2233).count();
        assert_eq!(染色, 1);
        assert_eq!(图.像素.iter().filter(|p| **p == 抠底品红).count(), 图.像素.len() - 1);
    }

    #[test]
    fn 全阻挡时不染色() {
        let 图 = 建掩码(8, 8, |_, _| false, 0x0011_2233, 0x0044_5566, 0x0000_0000);
        assert!(图.像素.iter().all(|p| *p == 抠底品红));
    }
}
/// 整图展示用的变换：上下翻转 + 逆时针旋转 45°
/// （口径见技能 内存与坐标 · 数据面参考 §十「显示朝向」：先上下翻转，再逆时针 45°）
#[derive(Clone, Copy, Debug)]
pub struct 整图变换 {
    余弦: f64,
    左偏: f64,
    上偏: f64,
    翻y: i64,
}

impl 整图变换 {
    pub fn 像素(&self, x: i64, y: i64) -> (i32, i32) {
        let yf = self.翻y - y;
        let u = (x + yf) as f64 * self.余弦;
        let v = (yf - x) as f64 * self.余弦;
        ((u - self.左偏).round() as i32, (v - self.上偏).round() as i32)
    }
}

pub struct 整图掩码 {
    pub 投影: 整图变换,
    pub 像素: Vec<u32>,
    pub 宽: i32,
    pub 高: i32,
}

/// 把可走网格画成「整图」：上下翻转 → 逆时针 45°，并按可走格的包围盒裁边
pub fn 建整图(
    格宽: i64, 格高: i64, 可走: impl Fn(i64, i64) -> bool, 内部色: u32, 边缘色: u32, 墙色: u32
) -> 整图掩码 {
    const 反余弦: f64 = 0.707_106_78;
    let (mut 最小x, mut 最大x, mut 最小y, mut 最大y) = (i64::MAX, i64::MIN, i64::MAX, i64::MIN);
    for y in 0..格高 {
        for x in 0..格宽 {
            if 可走(x, y) {
                最小x = 最小x.min(x);
                最大x = 最大x.max(x);
                最小y = 最小y.min(y);
                最大y = 最大y.max(y);
            }
        }
    }
    if 最小x > 最大x {
        return 整图掩码 {
            投影: 整图变换 { 余弦: 反余弦, 左偏: 0.0, 上偏: 0.0, 翻y: 0 },
            像素: vec![抠底品红],
            宽: 1,
            高: 1,
        };
    }
    let 投影0 = 整图变换 { 余弦: 反余弦, 左偏: 0.0, 上偏: 0.0, 翻y: 最大y };
    let (mut 最小u, mut 最大u, mut 最小v, mut 最大v) =
        (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
    for y in 最小y..=最大y {
        for x in 最小x..=最大x {
            let (u, v) = 投影0.像素(x, y);
            最小u = 最小u.min(u);
            最大u = 最大u.max(u);
            最小v = 最小v.min(v);
            最大v = 最大v.max(v);
        }
    }
    let 投影 = 整图变换 {
        余弦: 反余弦,
        左偏: 最小u as f64,
        上偏: 最小v as f64,
        翻y: 最大y,
    };
    let 宽 = (最大u - 最小u + 3).max(1);
    let 高 = (最大v - 最小v + 3).max(1);
    let mut 像素 = vec![抠底品红; (宽 as usize) * (高 as usize)];
    for y in 最小y..=最大y {
        for x in 最小x..=最大x {
            let 是边缘 = !可走(x - 1, y) || !可走(x + 1, y) || !可走(x, y - 1) || !可走(x, y + 1);
            let (px, py) = 投影.像素(x, y);
            let 色 = if !可走(x, y) {
                墙色
            } else if 是边缘 {
                边缘色
            } else {
                内部色
            };
            for dy in 0..2 {
                for dx in 0..2 {
                    let ix = px + dx;
                    let iy = py + dy;
                    if ix >= 0 && iy >= 0 && ix < 宽 && iy < 高 {
                        像素[(iy as usize) * (宽 as usize) + (ix as usize)] = 色;
                    }
                }
            }
        }
    }
    整图掩码 { 投影, 像素, 宽, 高 }
}