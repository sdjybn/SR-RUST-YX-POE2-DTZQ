import { getCurrentWindow } from "@tauri-apps/api/window";

export function 自绘标题栏({ title, 置顶, on置顶 }: {
  title: string;
  置顶: boolean;
  on置顶: (值: boolean) => void;
}) {
  const 窗口 = getCurrentWindow();

  const 拖拽 = (事件: React.MouseEvent) => {
    if (事件.button !== 0) return;
    const 目标 = 事件.target as HTMLElement;
    if (目标.closest("button")) return;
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
      <span className="titlebar-spacer" />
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
