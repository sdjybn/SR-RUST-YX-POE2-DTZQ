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
  内部: string;
  边缘: string;
  玩家: string;
  怪物: string;
  尸体: string;
}

export const 默认颜色: 颜色组 = {
  内部: "#4a7a33",
  边缘: "#99ff66",
  玩家: "#ff2b22",
  怪物: "#ff4040",
  尸体: "#404040",
};
