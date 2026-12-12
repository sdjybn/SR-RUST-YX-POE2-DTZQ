#![allow(non_snake_case)]

/// 与覆盖层抠底色一致的品红：位图里等于这个值的像素在窗口上镂空
pub const 抠底品红: u32 = 0x00FF_00FF;

/// 原始朝向的掩码：1 格 = 1 像素，行列与数据数组一一对应，不做任何投影
pub struct 掩码图 {
    pub 宽: i32,
    pub 高: i32,
    pub 像素: Vec<u32>,
}

impl 掩码图 {
    pub fn 宽(&self) -> i32 {
        self.宽
    }

    pub fn 高(&self) -> i32 {
        self.高
    }
}

/// 1 格 1 像素直接铺：不合并、不旋转、不取整。
pub fn 建原始(
    格宽: i64,
    格高: i64,
    可走: impl Fn(i64, i64) -> bool,
    内部色: u32,
    边缘色: u32,
    墙色: u32,
) -> 掩码图 {
    let 宽 = 格宽.max(1) as i32;
    let 高 = 格高.max(1) as i32;
    let mut 像素 = vec![抠底品红; (宽 as usize) * (高 as usize)];
    for y in 0..格高 {
        for x in 0..格宽 {
            let 色 = if !可走(x, y) {
                墙色
            } else if !可走(x - 1, y) || !可走(x + 1, y) || !可走(x, y - 1) || !可走(x, y + 1)
            {
                边缘色
            } else {
                内部色
            };
            像素[(y as usize) * (宽 as usize) + (x as usize)] = 色;
        }
    }
    掩码图 { 宽, 高, 像素 }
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
    格宽: i64,
    格高: i64,
    可走: impl Fn(i64, i64) -> bool,
    内部色: u32,
    边缘色: u32,
    墙色: u32,
) -> 整图掩码 {
    const 反余弦: f64 = std::f64::consts::FRAC_1_SQRT_2;
    let 宽格 = 格宽.max(1);
    let 高格 = 格高.max(1);
    // 1) 可走掩码物化一次：后面按像素查表，避免每像素回调 + 边界判断
    let mut 掩 = vec![0u8; (宽格 * 高格) as usize];
    let (mut 最小x, mut 最大x, mut 最小y, mut 最大y) = (i64::MAX, i64::MIN, i64::MAX, i64::MIN);
    for y in 0..高格 {
        let 行基 = (y * 宽格) as usize;
        for x in 0..宽格 {
            if 可走(x, y) {
                掩[行基 + x as usize] = 1;
                最小x = 最小x.min(x);
                最大x = 最大x.max(x);
                最小y = 最小y.min(y);
                最大y = 最大y.max(y);
            }
        }
    }
    if 最小x > 最大x {
        return 整图掩码 {
            投影: 整图变换 {
                余弦: 反余弦,
                左偏: 0.0,
                上偏: 0.0,
                翻y: 0,
            },
            像素: vec![抠底品红],
            宽: 1,
            高: 1,
        };
    }
    // 2) 包围盒解析求：u/v 对 (x,y) 是线性的，取可走包围盒四个角即可
    let 倍0 = crate::等距投影::每格像素 as f64;
    let 翻y = 最大y;
    let uv = |x: i64, y: i64| {
        let yf = (翻y - y) as f64;
        (
            (x as f64 + yf) * 反余弦 * 倍0,
            (yf - x as f64) * 反余弦 * 倍0,
        )
    };
    let 角 = [
        uv(最小x, 最小y),
        uv(最大x, 最小y),
        uv(最小x, 最大y),
        uv(最大x, 最大y),
    ];
    let mut 最小u = i32::MAX;
    let mut 最大u = i32::MIN;
    let mut 最小v = i32::MAX;
    let mut 最大v = i32::MIN;
    for (u, v) in 角 {
        let (ui, vi) = (u.round() as i32, v.round() as i32);
        最小u = 最小u.min(ui);
        最大u = 最大u.max(ui);
        最小v = 最小v.min(vi);
        最大v = 最大v.max(vi);
    }
    let 倍 = crate::等距投影::每格像素 as f64;
    let 左偏 = 最小u as f64;
    let 上偏 = 最小v as f64;
    let 宽 = (最大u - 最小u + 3 * crate::等距投影::每格像素).max(1);
    let 高 = (最大v - 最小v + 3 * crate::等距投影::每格像素).max(1);
    let mut 像素 = vec![抠底品红; (宽 as usize) * (高 as usize)];

    // 3) 反查栅格化：x、y 对 (px,py) 都是仿射的，逐行只做加法，不再每像素两次除法
    //    x = k1*px - k1*py + c1 ; y = (翻y - c2) - k1*px - k1*py
    let k1 = 1.0 / (2.0 * 反余弦 * 倍);
    let c1 = (左偏 - 上偏) / (2.0 * 反余弦 * 倍);
    let c2 = (左偏 + 上偏) / (2.0 * 反余弦 * 倍);
    for py in 0..高 as i64 {
        let 行基 = (py as usize) * (宽 as usize);
        let mut x = c1 - k1 * py as f64;
        let mut y = (翻y as f64 - c2) - k1 * py as f64;
        for px in 0..宽 {
            let xi = x.round() as i64;
            let yi = y.round() as i64;
            x += k1;
            y -= k1;
            if xi < 0 || xi >= 宽格 || yi < 0 || yi >= 高格 {
                continue;
            }
            let 序 = (yi * 宽格 + xi) as usize;
            if 掩[序] == 0 {
                // 墙色通常是抠底色，等于什么都不画
                if 墙色 != 抠底品红 {
                    像素[行基 + px as usize] = 墙色;
                }
                continue;
            }
            let 边 = xi == 0
                || yi == 0
                || xi == 宽格 - 1
                || yi == 高格 - 1
                || 掩[序 - 1] == 0
                || 掩[序 + 1] == 0
                || 掩[序 - 宽格 as usize] == 0
                || 掩[序 + 宽格 as usize] == 0;
            像素[行基 + px as usize] = if 边 { 边缘色 } else { 内部色 };
        }
    }
    整图掩码 {
        投影: 整图变换 {
            余弦: 反余弦,
            左偏: 左偏 / 倍,
            上偏: 上偏 / 倍,
            翻y,
        },
        像素,
        宽,
        高,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 一像素一格且行列对齐() {
        // 3x3 可走块：中心是内部色，四边是边缘色，其余是墙色
        let 图 = 建原始(
            8,
            6,
            |x, y| (2..=4).contains(&x) && (2..=4).contains(&y),
            0x0011_2233,
            0x0044_5566,
            抠底品红,
        );
        assert_eq!(图.宽, 8);
        assert_eq!(图.高, 6);
        assert_eq!(图.像素[3 * 8 + 3], 0x0011_2233, "中心应为内部色");
        assert_eq!(图.像素[2 * 8 + 2], 0x0044_5566, "角应为边缘色");
        assert_eq!(图.像素[0], 抠底品红, "墙应为抠底色");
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
