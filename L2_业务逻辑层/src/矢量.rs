#![allow(non_snake_case)]

//! 矢量地图：格 → 屏幕投影 + 可走区轮廓段生成。
//!
//! 取代原先「把整张图烘焙成 4 px/格 位图再放大贴屏」的路线：
//! 位图路线在实机上要 317 ms 建图、48.7 MB 内存，放大后线宽还有 6~8 px。
//! 这里只生成线段，线宽由画笔决定，与缩放无关。

/// 只做 45° 旋转：横纵同尺度，没有任何「纵向缩放」步骤。
/// （曾按相机仰角引入过纵向压缩 sin(38.7°)≈0.625，实机表现为地图被压扁，已删除。）
pub const 斜: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// 可走掩码：字节 0 = 可走（与 poe-current 的「可走层」口径一致）。
#[derive(Clone)]
pub struct 可走掩码 {
    pub 宽: i64,
    pub 高: i64,
    pub 位: Vec<u8>,
}

impl 可走掩码 {
    pub fn 新建(宽: i64, 高: i64, 位: Vec<u8>) -> Self {
        let 期望 = (宽.max(0) * 高.max(0)) as usize;
        let mut 位 = 位;
        位.resize(期望, 1);
        Self { 宽, 高, 位 }
    }

    /// 越界一律视为不可走（轮廓因此会在边界处闭合）
    pub fn 可走(&self, x: i64, y: i64) -> bool {
        if x < 0 || y < 0 || x >= self.宽 || y >= self.高 {
            return false;
        }
        self.位[(y * self.宽 + x) as usize] == 0
    }

    /// 掩码自身占用内存（字节）
    pub fn 字节数(&self) -> usize {
        self.位.len()
    }
}

/// 等距视图：格 → 屏幕的唯一换算入口。
#[derive(Clone, Copy, Debug)]
pub struct 视图 {
    /// 锚格落在屏幕上的位置（跟随模式=玩家；整图=地图中心）
    pub 锚点: (f64, f64),
    pub 锚格: (f64, f64),
    pub 每格像素: f64,
}

impl 视图 {
    pub fn 新建(锚点: (f64, f64), 锚格: (f64, f64), 每格像素: f64) -> Self {
        Self {
            锚点,
            锚格,
            每格像素: 每格像素.max(0.01),
        }
    }

    pub fn 像素(&self, 格x: f64, 格y: f64) -> (f64, f64) {
        let dx = 格x - self.锚格.0;
        let dy = 格y - self.锚格.1;
        let u = (dx - dy) * 斜;
        let v = (dx + dy) * 斜;
        (
            self.锚点.0 + u * self.每格像素,
            self.锚点.1 - v * self.每格像素,
        )
    }

    /// 屏幕 → 格（小数），用于反算可见范围
    pub fn 反解(&self, px: f64, py: f64) -> (f64, f64) {
        let u = (px - self.锚点.0) / self.每格像素 / 斜;
        let v = (self.锚点.1 - py) / self.每格像素 / 斜;
        (self.锚格.0 + (u + v) / 2.0, self.锚格.1 + (v - u) / 2.0)
    }

    /// 窗口里可能看到的格范围（含 2 格余量），返回 (x0, y0, x1, y1) 闭区间
    pub fn 可见格(&self, 窗宽: i32, 窗高: i32) -> (i64, i64, i64, i64) {
        let 宽 = 窗宽.max(1) as f64;
        let 高 = 窗高.max(1) as f64;
        let 角 = [
            self.反解(0.0, 0.0),
            self.反解(宽, 0.0),
            self.反解(0.0, 高),
            self.反解(宽, 高),
        ];
        let 最小x = 角.iter().map(|(x, _)| *x).fold(f64::INFINITY, f64::min);
        let 最大x = 角.iter().map(|(x, _)| *x).fold(f64::NEG_INFINITY, f64::max);
        let 最小y = 角.iter().map(|(_, y)| *y).fold(f64::INFINITY, f64::min);
        let 最大y = 角.iter().map(|(_, y)| *y).fold(f64::NEG_INFINITY, f64::max);
        (
            (最小x.floor() as i64) - 2,
            (最小y.floor() as i64) - 2,
            (最大x.ceil() as i64) + 2,
            (最大y.ceil() as i64) + 2,
        )
    }
}

/// 可走区填充块：把每行里**连续可走**的格子合并成一个平行四边形 `[x0,y0,...,x3,y3]`。
///
/// 为什么按行合并：低缩放（10%）下一屏有几十万个格子，逐格填会产生几十万个多边形，
/// 直接卡死；合并后通常只剩几千个，画面完全一样。
pub fn 收集填充块(
    掩码: &可走掩码, 视图: &视图, 范围: (i64, i64, i64, i64)
) -> Vec<[i32; 8]> {
    let (x0, y0, x1, y1) = 范围;
    let 起x = x0.max(0);
    let 起y = y0.max(0);
    let 止x = x1.min(掩码.宽 - 1);
    let 止y = y1.min(掩码.高 - 1);
    if 止x < 起x || 止y < 起y {
        return Vec::new();
    }
    let mut 块 = Vec::with_capacity(1024);
    for gy in 起y..=止y {
        let mut gx = 起x;
        while gx <= 止x {
            if !掩码.可走(gx, gy) {
                gx += 1;
                continue;
            }
            let 起 = gx;
            while gx <= 止x && 掩码.可走(gx, gy) {
                gx += 1;
            }
            let (ax, bx) = (起 as f64, gx as f64);
            let ay = gy as f64;
            let 角 = [
                视图.像素(ax, ay),
                视图.像素(bx, ay),
                视图.像素(bx, ay + 1.0),
                视图.像素(ax, ay + 1.0),
            ];
            块.push([
                角[0].0.round() as i32,
                角[0].1.round() as i32,
                角[1].0.round() as i32,
                角[1].1.round() as i32,
                角[2].0.round() as i32,
                角[2].1.round() as i32,
                角[3].0.round() as i32,
                角[3].1.round() as i32,
            ]);
        }
    }
    块
}

/// 可走区轮廓：把「可走格 ↔ 不可走邻格」之间的边投影成线段 `[x0,y0,x1,y1]`。
///
/// 相邻两个可走格之间的边不会产生线段（内部分隔线），所以画出来就是一圈闭合轮廓。
pub fn 收集轮廓段(
    掩码: &可走掩码, 视图: &视图, 范围: (i64, i64, i64, i64)
) -> Vec<[i32; 4]> {
    let (x0, y0, x1, y1) = 范围;
    let 起x = x0.max(0);
    let 起y = y0.max(0);
    let 止x = x1.min(掩码.宽 - 1);
    let 止y = y1.min(掩码.高 - 1);
    if 止x < 起x || 止y < 起y {
        return Vec::new();
    }
    // 粗估：每格最多 4 段，实际约 10~20% 是边界
    let mut 段 = Vec::with_capacity(((止x - 起x + 1) * (止y - 起y + 1) / 8) as usize + 16);
    for gy in 起y..=止y {
        for gx in 起x..=止x {
            if !掩码.可走(gx, gy) {
                continue;
            }
            let fx = gx as f64;
            let fy = gy as f64;
            if !掩码.可走(gx, gy - 1) {
                推段(&mut 段, 视图, (fx, fy), (fx + 1.0, fy));
            }
            if !掩码.可走(gx, gy + 1) {
                推段(&mut 段, 视图, (fx, fy + 1.0), (fx + 1.0, fy + 1.0));
            }
            if !掩码.可走(gx - 1, gy) {
                推段(&mut 段, 视图, (fx, fy), (fx, fy + 1.0));
            }
            if !掩码.可走(gx + 1, gy) {
                推段(&mut 段, 视图, (fx + 1.0, fy), (fx + 1.0, fy + 1.0));
            }
        }
    }
    段
}

fn 推段(段: &mut Vec<[i32; 4]>, 视图: &视图, 起: (f64, f64), 止: (f64, f64)) {
    let (x0, y0) = 视图.像素(起.0, 起.1);
    let (x1, y1) = 视图.像素(止.0, 止.1);
    段.push([
        x0.round() as i32,
        y0.round() as i32,
        x1.round() as i32,
        y1.round() as i32,
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 图(宽: i64, 高: i64, 可走: &[(i64, i64)]) -> 可走掩码 {
        let mut 位 = vec![1u8; (宽 * 高) as usize];
        for (x, y) in 可走 {
            位[(y * 宽 + x) as usize] = 0;
        }
        可走掩码::新建(宽, 高, 位)
    }

    #[test]
    fn 锚格落在锚点() {
        let 视图 = 视图::新建((100.0, 200.0), (7.0, 9.0), 24.0);
        let (px, py) = 视图.像素(7.0, 9.0);
        assert!((px - 100.0).abs() < 1e-9 && (py - 200.0).abs() < 1e-9);
    }

    #[test]
    fn 正解反解互逆() {
        let 视图 = 视图::新建((100.0, 200.0), (7.0, 9.0), 24.0);
        for (gx, gy) in [(3.0, 4.0), (7.0, 9.0), (12.5, 2.25), (0.0, 0.0)] {
            let (px, py) = 视图.像素(gx, gy);
            let (bx, by) = 视图.反解(px, py);
            assert!((bx - gx).abs() < 1e-9, "{gx} -> {bx}");
            assert!((by - gy).abs() < 1e-9, "{gy} -> {by}");
        }
    }

    #[test]
    fn 只做旋转横纵同尺度() {
        // 45° 纯旋转：横向 1 格与纵向 1 格在屏幕上的位移必须一样大（没有任何纵向缩放）
        let 视图 = 视图::新建((0.0, 0.0), (0.0, 0.0), 100.0);
        let (x1, y1) = 视图.像素(1.0, 0.0);
        let (x2, y2) = 视图.像素(0.0, 1.0);
        let 横 = (x1 * x1 + y1 * y1).sqrt();
        let 纵 = (x2 * x2 + y2 * y2).sqrt();
        assert!((横 - 纵).abs() < 1e-9, "横纵步长不等: {横} vs {纵}");
        // 相邻格在屏幕上的位移 = 每格像素（沿对角线走）
        assert!((横 - 100.0).abs() < 1e-9, "每格位移应等于每格像素: {横}");
    }

    #[test]
    fn 越界视为不可走() {
        let 图 = 图(4, 4, &[(1, 1)]);
        assert!(图.可走(1, 1));
        assert!(!图.可走(-1, 1));
        assert!(!图.可走(4, 1));
        assert!(!图.可走(1, 99));
    }

    #[test]
    fn 单格产生四条边() {
        let 图 = 图(3, 3, &[(1, 1)]);
        let 视图 = 视图::新建((0.0, 0.0), (1.5, 1.5), 10.0);
        let 段 = 收集轮廓段(&图, &视图, (0, 0, 2, 2));
        assert_eq!(段.len(), 4, "单格应有 4 条边，实际 {段:?}");
    }

    #[test]
    fn 相邻可走格不产生内部线() {
        let 图 = 图(4, 4, &[(1, 1), (2, 1), (1, 2), (2, 2)]);
        let 视图 = 视图::新建((0.0, 0.0), (2.0, 2.0), 10.0);
        let 段 = 收集轮廓段(&图, &视图, (0, 0, 3, 3));
        // 2x2 方块外圈 = 8 条边；内部那条共享边不应出现
        assert_eq!(
            段.len(),
            8,
            "2x2 方块应为 8 条外边，实际 {len} 条",
            len = 段.len()
        );
    }

    #[test]
    fn 同行连续可走合并成一条() {
        let 图 = 图(6, 3, &[(1, 1), (2, 1), (3, 1), (4, 1)]);
        let 视图 = 视图::新建((0.0, 0.0), (3.0, 1.5), 10.0);
        let 块 = 收集填充块(&图, &视图, (0, 0, 5, 2));
        assert_eq!(块.len(), 1, "4 个连着的可走格应合并成 1 个四边形");
    }

    #[test]
    fn 断开的两段各成一块() {
        let 图 = 图(8, 2, &[(1, 1), (2, 1), (5, 1)]);
        let 视图 = 视图::新建((0.0, 0.0), (4.0, 1.0), 10.0);
        let 块 = 收集填充块(&图, &视图, (0, 0, 7, 1));
        assert_eq!(块.len(), 2, "两段分开的可走格应是 2 块");
    }

    #[test]
    fn 可见格覆盖窗口四角() {
        let 视图 = 视图::新建((960.0, 508.0), (400.0, 500.0), 24.0);
        let (x0, y0, x1, y1) = 视图.可见格(1920, 1017);
        for (px, py) in [(0.0, 0.0), (1920.0, 0.0), (0.0, 1017.0), (1920.0, 1017.0)] {
            let (gx, gy) = 视图.反解(px, py);
            assert!(
                gx >= x0 as f64 && gx <= x1 as f64,
                "x 越界: {gx} 不在 {x0}..{x1}"
            );
            assert!(
                gy >= y0 as f64 && gy <= y1 as f64,
                "y 越界: {gy} 不在 {y0}..{y1}"
            );
        }
    }
}
