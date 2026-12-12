import { getCurrentWindow } from "@tauri-apps/api/window";
import type { 覆盖状态 } from "../工具/类型";

export function 自绘标题栏({
  title,
  置顶,
  on置顶,
  状态,
  on选择目标,
}: {
  title: string;
  置顶: boolean;
  on置顶: (值: boolean) => void;
  状态: 覆盖状态 | null;
  on选择目标: () => void;
}) {
  const 窗口 = getCurrentWindow();

  const 拖拽 = (事件: React.MouseEvent) => {
    if (事件.button !== 0) return;
    const 目标 = 事件.target as HTMLElement;
    if (目标.closest(".picker") || 目标.closest("button")) return;
    void 窗口.startDragging();
  };

  const 切换置顶 = async () => {
    const 下一值 = !置顶;
    await 窗口.setAlwaysOnTop(下一值).catch(() => {});
    on置顶(下一值);
  };

  return (
    <div className="titlebar" onMouseDown={拖拽}>
      <span className="titlebar-title">{title}</span>
      <span className="titlebar-version">v0.1.0</span>
      <button
        type="button"
        className={"titlebar-target" + (状态?.目标进程号 ? " is-bound" : "")}
        title="点击选择目标程序"
        onMouseDown={(事件) => 事件.stopPropagation()}
        onClick={on选择目标}
      >
        {状态?.目标标题 || "选择目标程序"}
      </button>
      <span className="titlebar-spacer" />
      <span className={"status-pill" + (状态?.已连接 ? " is-ok" : " is-idle")}>
        {状态?.已连接 ? "已连接" : "未连接"}
      </span>
      <span className={"status-pill" + (状态?.运行中 ? " is-ok" : " is-warn")}>
        {状态?.运行中 ? "覆盖层运行中" : "覆盖层已停止"}
      </span>
      <span className="titlebar-actions" onMouseDown={(事件) => 事件.stopPropagation()}>
        <button
          type="button"
          className={"titlebar-button" + (置顶 ? " is-pinned" : "")}
          title="置顶"
          onClick={切换置顶}
        >
          ⌖
        </button>
        <button type="button" className="titlebar-button" title="最小化" onClick={() => void 窗口.minimize()}>
          ─
        </button>
        <button type="button" className="titlebar-button" title="最大化" onClick={() => void 窗口.toggleMaximize()}>
          □
        </button>
        <button type="button" className="titlebar-button close" title="关闭" onClick={() => void 窗口.close()}>
          ✕
        </button>
      </span>
    </div>
  );
}
