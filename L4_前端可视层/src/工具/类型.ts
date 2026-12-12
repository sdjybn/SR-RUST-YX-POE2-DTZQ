export interface 窗口条目 {
  标题: string;
  pid: number;
  hwnd: number;
}

export interface 目标窗口 {
  标题: string;
  进程名: string;
  pid: number;
  hwnd: number;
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
  目标有效: boolean;
  透明度: number;
}
export interface 颜色组 {
  道路: string;
  墙体: string;
  玩家: string;
  怪物: string;
  稀有: string;
  传奇: string;
  尸体: string;
}

export const 默认颜色: 颜色组 = {
  道路: "#b0b0b0",
  墙体: "#404040",
  玩家: "#66ff33",
  怪物: "#ff4040",
  稀有: "#ff8c1a",
  传奇: "#ffaa00",
  尸体: "#606060",
};
