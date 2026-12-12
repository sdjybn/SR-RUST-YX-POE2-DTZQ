#![allow(non_snake_case)]

/// 相机角 38.7°，与游戏内视角、前端 等距投影.ts 一致
pub const 相机角: f64 = 0.675_442_45;

/// 源图每格栅格化成几个像素。
/// 取 1 时每格不足 1 像素（0.78/0.63），会把 1.3~1.6 个格合并进一个像素 —— 形状失真。
pub const 每格像素: i32 = 4;

/// 格坐标 → 等距图像素。位图与玩家点共用一套参数，避免两次换算不一致。
#[derive(Clone, Copy, Debug)]
pub struct 投影 {
    pub 余弦: f64,
    pub 正弦: f64,
    pub 左偏: f64,
    pub 下偏: f64,
    pub 宽: i32,
    pub 高: i32,
}

impl 投影 {
    pub fn 新建(格宽: i64, 格高: i64) -> Self {
        let 余弦 = 相机角.cos();
        let 正弦 = 相机角.sin();
        let 横 = (格宽.max(1) as f64) - 1.0;
        let 纵 = (格高.max(1) as f64) - 1.0;
        let 左偏 = -纵 * 余弦;
        let 下偏 = (横 + 纵) * 正弦;
        let 倍 = 每格像素 as f64;
        let 宽 = ((横 * 余弦 - 左偏) * 倍).ceil() as i32 + 倍 as i32;
        let 高 = (下偏 * 倍).ceil() as i32 + 倍 as i32;
        Self {
            余弦,
            正弦,
            左偏,
            下偏,
            宽,
            高,
        }
    }

    pub fn 像素(&self, 格x: f64, 格y: f64) -> (i32, i32) {
        let 倍 = 每格像素 as f64;
        let u = (格x - 格y) * self.余弦;
        let v = (格x + 格y) * self.正弦;
        (
            ((u - self.左偏) * 倍).round() as i32,
            ((self.下偏 - v) * 倍).round() as i32,
        )
    }

    /// 反查：像素 → 格坐标（小数）
    pub fn 格坐标(&self, px: i32, py: i32) -> (f64, f64) {
        let 倍 = 每格像素 as f64;
        let u = px as f64 / 倍 + self.左偏;
        let v = self.下偏 - py as f64 / 倍;
        let s = v / self.正弦;
        let d = u / self.余弦;
        ((s + d) / 2.0, (s - d) / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 四角投影落在图像范围内() {
        let 投影 = 投影::新建(100, 80);
        for (x, y) in [(0.0, 0.0), (99.0, 0.0), (0.0, 79.0), (99.0, 79.0)] {
            let (px, py) = 投影.像素(x, y);
            assert!(px >= 0 && py >= 0, "({x},{y}) -> ({px},{py}) 越界");
            assert!(
                px < 投影.宽 && py < 投影.高,
                "({x},{y}) -> ({px},{py}) 越界"
            );
        }
    }

    #[test]
    fn 相邻格至少隔一个像素() {
        // 每格 4 像素后，相邻格在横纵方向上都不该落在同一个像素
        let 投影 = 投影::新建(200, 200);
        let (ax, ay) = 投影.像素(50.0, 50.0);
        let (bx, _) = 投影.像素(51.0, 50.0);
        let (_, cy) = 投影.像素(50.0, 51.0);
        assert!((bx - ax).abs() >= 3, "横向步进太小: {ax} -> {bx}");
        assert!((cy - ay).abs() >= 2, "纵向步进太小: {ay} -> {cy}");
    }

    #[test]
    fn 反查与正算互逆() {
        let 投影 = 投影::新建(100, 100);
        let (px, py) = 投影.像素(37.0, 21.0);
        let (x, y) = 投影.格坐标(px, py);
        assert!(
            (x - 37.0).abs() < 0.5 && (y - 21.0).abs() < 0.5,
            "反查偏差过大: {x},{y}"
        );
    }
}
