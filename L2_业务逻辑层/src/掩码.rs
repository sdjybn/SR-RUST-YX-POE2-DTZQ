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

/// 把「可走判定」画成等距位图。
/// **反查**：遍历输出像素，反算格坐标再采样。
/// 正着算是「每个格算一个像素」，等距投影下相邻格只差 0.6~0.8 像素，
/// 取整后会在实心区域里打出一堆规则空洞（用户看到的"白格子"就是这个）。
pub fn 建掩码(
    格宽: i64, 格高: i64, 可走: impl Fn(i64, i64) -> bool, 内部色: u32, 边缘色: u32, 墙色: u32
) -> 掩码图 {
    let 投影 = 投影::新建(格宽, 格高);
    let 宽 = 投影.宽;
    let 高 = 投影.高;
    let mut 像素 = vec![抠底品红; (宽 as usize) * (高 as usize)];
    for py in 0..高 {
        for px in 0..宽 {
            let (gx, gy) = 投影.格坐标(px, py);
            let x = gx.round() as i64;
            let y = gy.round() as i64;
            if x < 0 || y < 0 || x >= 格宽 || y >= 格高 {
                continue;
            }
            let 色 = if !可走(x, y) {
                墙色
            } else if !可走(x - 1, y) || !可走(x + 1, y) || !可走(x, y - 1) || !可走(x, y + 1) {
                边缘色
            } else {
                内部色
            };
            像素[(py as usize) * (宽 as usize) + (px as usize)] = 色;
        }
    }
    掩码图 { 投影, 像素 }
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
        let 倍 = crate::等距投影::每格像素 as f64;
        let yf = self.翻y - y;
        let u = (x + yf) as f64 * self.余弦;
        let v = (yf - x) as f64 * self.余弦;
        (
            ((u - self.左偏) * 倍).round() as i32,
            ((v - self.上偏) * 倍).round() as i32,
        )
    }

    /// 反查：像素 → 格坐标（小数）
    pub fn 格坐标(&self, px: i32, py: i32) -> (f64, f64) {
        let 倍 = crate::等距投影::每格像素 as f64;
        let u = (px as f64 / 倍 + self.左偏) / self.余弦;
        let v = (py as f64 / 倍 + self.上偏) / self.余弦;
        let yf = (u + v) / 2.0;
        let x = (u - v) / 2.0;
        (x, self.翻y as f64 - yf)
    }
}

pub struct 整图掩码 {
    pub 投影: 整图变换,
    pub 像素: Vec<u32>,
    pub 宽: i32,
    pub 高: i32,
}

/// 把可走网格画成「整图」：上下翻转 → 逆时针 45°，按可走格包围盒裁边，同样用反查避免空洞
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
    let 临时 = 整图变换 { 余弦: 反余弦, 左偏: 0.0, 上偏: 0.0, 翻y: 最大y };
    let (mut 最小u, mut 最大u, mut 最小v, mut 最大v) =
        (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
    for y in 最小y..=最大y {
        for x in 最小x..=最大x {
            let (u, v) = 临时.像素(x, y);
            最小u = 最小u.min(u);
            最大u = 最大u.max(u);
            最小v = 最小v.min(v);
            最大v = 最大v.max(v);
        }
    }
    // 左偏/上偏 存「未缩放」的单位，像素() 里再乘倍率
    let 倍 = crate::等距投影::每格像素 as f64;
    let 投影 = 整图变换 {
        余弦: 反余弦,
        左偏: 最小u as f64 / 倍,
        上偏: 最小v as f64 / 倍,
        翻y: 最大y,
    };
    let 宽 = (最大u - 最小u + 3 * crate::等距投影::每格像素).max(1);
    let 高 = (最大v - 最小v + 3 * crate::等距投影::每格像素).max(1);
    let mut 像素 = vec![抠底品红; (宽 as usize) * (高 as usize)];
    for py in 0..高 {
        for px in 0..宽 {
            let (xf, yf) = 投影.格坐标(px, py);
            let x = xf.round() as i64;
            let y = yf.round() as i64;
            if x < 最小x || x > 最大x || y < 最小y || y > 最大y {
                continue;
            }
            let 色 = if !可走(x, y) {
                墙色
            } else if !可走(x - 1, y) || !可走(x + 1, y) || !可走(x, y - 1) || !可走(x, y + 1) {
                边缘色
            } else {
                内部色
            };
            像素[(py as usize) * (宽 as usize) + (px as usize)] = 色;
        }
    }
    整图掩码 { 投影, 像素, 宽, 高 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 实心区域内部没有空洞() {
        // 32x32 全可走：位图中心那片菱形里不该出现抠底色（=洞）
        let 图 = 建掩码(32, 32, |_, _| true, 0x0011_2233, 0x0044_5566, 0x0000_0000);
        let (cx, cy) = (图.宽() / 2, 图.高() / 2);
        let mut 洞 = 0;
        for y in (cy - 5)..(cy + 5) {
            for x in (cx - 5)..(cx + 5) {
                if 图.像素[(y as usize) * (图.宽() as usize) + (x as usize)] == 抠底品红 {
                    洞 += 1;
                }
            }
        }
        assert_eq!(洞, 0, "中心区域出现 {洞} 个空洞");
    }

    #[test]
    fn 全阻挡时只有墙色和抠底色() {
        let 图 = 建掩码(8, 8, |_, _| false, 0x0011_2233, 0x0044_5566, 0x0000_0000);
        assert!(图.像素.iter().all(|p| *p == 0 || *p == 抠底品红));
    }

    #[test]
    fn 整图中心也没有空洞() {
        let 图 = 建整图(32, 32, |_, _| true, 0x0011_2233, 0x0044_5566, 0x0000_0000);
        let (cx, cy) = (图.宽 / 2, 图.高 / 2);
        let mut 洞 = 0;
        for y in (cy - 5)..(cy + 5) {
            for x in (cx - 5)..(cx + 5) {
                if 图.像素[(y as usize) * (图.宽 as usize) + (x as usize)] == 抠底品红 {
                    洞 += 1;
                }
            }
        }
        assert_eq!(洞, 0, "中心区域出现 {洞} 个空洞");
    }
}