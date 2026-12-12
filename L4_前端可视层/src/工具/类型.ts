export interface 窗口条目 {
  标题: string;
  pid: number;
  hwnd: number;
}

export interface 目标窗口 {
  标题: string;
  pid: number;
  hwnd: number;
}

/// 后端下发的默认配置（唯一真源在 Rust；这里的常量只是首帧兜底）
export interface 默认配置 {
  配色: 颜色组;
  图层: 图层组;
  透明度表: 透明度组;
  百分比: number;
  最小百分比: number;
  最大百分比: number;
}

export interface 覆盖状态 {
  运行中: boolean;
  已连接: boolean;
  说明: string;
  格宽: number;
  格高: number;
  玩家格: [number, number] | null;
  目标标题: string;
  目标进程号: number;
}
export interface 颜色组 {
  道路: string;
  墙体: string;
  玩家: string;
  怪物: string;
  稀有: string;
  传奇: string;
  尸体: string;
  宝箱: string;
  事件: string;
  门: string;
  传送点: string;
  NPC: string;
  其他实体: string;
}

export const 默认颜色: 颜色组 = {
  道路: "#b0b0b0",
  墙体: "#66ff99",
  玩家: "#66ff33",
  怪物: "#ff4040",
  稀有: "#ff8c1a",
  传奇: "#ffaa00",
  尸体: "#606060",
  宝箱: "#ffff40",
  事件: "#c060ff",
  门: "#c08040",
  传送点: "#40c0ff",
  NPC: "#80ff80",
  其他实体: "#ff33cc",
};

export interface 透明度组 {
  道路: number;
  墙体: number;
  玩家: number;
  怪物: number;
  稀有: number;
  传奇: number;
  尸体: number;
  宝箱: number;
  事件: number;
  门: number;
  传送点: number;
  NPC: number;
  其他实体: number;
}

export const 默认透明度: 透明度组 = {
  道路: 90,
  墙体: 200,
  玩家: 255,
  怪物: 255,
  稀有: 255,
  传奇: 255,
  尸体: 170,
  宝箱: 255,
  事件: 255,
  门: 255,
  传送点: 255,
  NPC: 255,
  其他实体: 235,
};
export interface 图层组 {
  道路: boolean;
  墙体: boolean;
  玩家: boolean;
  怪物: boolean;
  稀有: boolean;
  传奇: boolean;
  尸体: boolean;
  宝箱: boolean;
  事件: boolean;
  门: boolean;
  传送点: boolean;
  NPC: boolean;
  其他实体: boolean;
}

export const 默认图层: 图层组 = {
  道路: false,
  墙体: true,
  玩家: true,
  怪物: true,
  稀有: true,
  传奇: true,
  尸体: true,
  宝箱: true,
  事件: true,
  门: true,
  传送点: true,
  NPC: true,
  其他实体: true,
};