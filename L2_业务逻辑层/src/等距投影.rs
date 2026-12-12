#![allow(non_snake_case)]

/// 相机角 38.7°，与游戏内视角、前端 等距投影.ts 一致
pub const 相机角: f64 = 0.675_442_45;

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
        let 宽 = (横 * 余弦 - 左偏).ceil() as i32 + 3;
        let 高 = 下偏.ceil() as i32 + 3;
        Self { 余弦, 正弦, 左偏, 下偏, 宽, 高 }
    }

    pub fn 像素(&self, 格x: f64, 格y: f64) -> (i32, i32) {
        let u = (格x - 格y) * self.余弦;
        let v = (格x + 格y) * self.正弦;
        ((u - self.左偏).round() as i32, (self.下偏 - v).round() as i32)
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
            assert!(px < 投影.宽 && py < 投影.高, "({x},{y}) -> ({px},{py}) 越界");
        }
    }

    /// 轴向约定（与前端 等距投影.ts、渲染工具/地形渲染.py 一致）：
    /// 格 x 增 → 屏幕右移偏上；格 y 增 → 屏幕上移偏左；格 x+y 增 → 屏幕更靠上。
    #[test]
    fn 轴向与既有实现一致() {
        let 投影 = 投影::新建(100, 100);
        // 1 格约 0.6~0.8 像素，取 10 格看趋势，避免取整掩盖方向
        let (x0, y0) = 投影.像素(20.0, 20.0);
        let (x1, y1) = 投影.像素(30.0, 20.0);
        let (x2, y2) = 投影.像素(20.0, 30.0);
        assert!(x1 > x0, "x 增应右移");
        assert!(y1 < y0, "x 增应上移");
        assert!(x2 < x0, "y 增应左移");
        assert!(y2 < y0, "y 增应上移");
    }
}
