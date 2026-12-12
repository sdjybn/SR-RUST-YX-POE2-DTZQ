import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { toast } from "sonner";
import type { 窗口条目, 目标窗口 } from "../工具/类型";

export function 选择目标窗口({
  打开,
  on关闭,
}: {
  打开: boolean;
  on关闭: () => void;
}) {
  const [列表, set列表] = useState<窗口条目[]>([]);
  const [载入中, set载入中] = useState(false);

  const 刷新 = useCallback(async () => {
    set载入中(true);
    try {
      set列表(await invoke<窗口条目[]>("列举窗口"));
    } catch (错误) {
      toast.error("列举窗口失败：" + String(错误));
      set列表([]);
    } finally {
      set载入中(false);
    }
  }, []);

  useEffect(() => {
    if (打开) void 刷新();
  }, [打开, 刷新]);

  const 选 = async (条目: 窗口条目) => {
    try {
      const 目标 = await invoke<目标窗口>("设置目标窗口", { 窗口句柄: 条目.hwnd });
      toast.success("已绑定：" + 目标.标题);
      on关闭();
    } catch (错误) {
      toast.error(String(错误));
    }
  };

  if (!打开) return null;

  return (
    <div
      className="picker-mask"
      onMouseDown={(事件) => 事件.stopPropagation()}
      onClick={on关闭}
    >
      <div className="picker" onClick={(事件) => 事件.stopPropagation()}>
        <div className="picker-head">
          <span className="picker-title-bar">选择目标程序</span>
          <span className="picker-gap" />
          <button type="button" className="btn btn-ghost" onClick={() => void 刷新()} disabled={载入中}>
            {载入中 ? "刷新中…" : "刷新"}
          </button>
          <button type="button" className="btn btn-ghost" onClick={on关闭}>
            关闭
          </button>
        </div>
        <div className="picker-list">
          {列表.length === 0 ? (
            <div className="picker-empty">没有可选的窗口</div>
          ) : (
            列表.map((条目) => (
              <button
                type="button"
                key={条目.hwnd}
                className="picker-row"
                onClick={() => void 选(条目)}
                title={`句柄 ${条目.hwnd} · pid ${条目.pid}`}
              >
                <span className="picker-item-title">{条目.标题}</span>
                <span className="picker-pid">pid {条目.pid}</span>
              </button>
            ))
          )}
        </div>
      </div>
    </div>
  );
}