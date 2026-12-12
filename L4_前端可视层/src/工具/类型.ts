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