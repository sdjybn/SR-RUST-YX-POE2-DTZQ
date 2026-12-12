import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { toast } from "sonner";
import { 自绘标题栏 } from "./自绘标题栏";
import { 选择目标窗口 } from "./选择目标窗口";
import type { 覆盖状态, 颜色组 } from "../工具/类型";
import { 默认颜色 } from "../工具/类型";

export function 应用壳() {
  const [置顶, set置顶] = useState(true);
  const [选择中, set选择中] = useState(false);
  const [状态, set状态] = useState<覆盖状态 | null>(null);
  const [忙, set忙] = useState(false);
  const [颜色, set颜色] = useState<颜色组>(默认颜色);
  const [缩放, set缩放] = useState(4);

  const 拉一次 = useCallback(async () => {
    try {
      set状态(await invoke<覆盖状态>("读取覆盖状态"));
    } catch {
      /* 后端还没起来 */
    }
  }, []);

  useEffect(() => {
    void 拉一次();
    const 定时 = window.setInterval(() => void 拉一次(), 300);
    return () => window.clearInterval(定时);
  }, [拉一次]);

  const 启动 = async () => {
    set忙(true);
    try {
      await invoke("启动覆盖层");
      toast.success("覆盖层已启动");
    } catch (错误) {
      toast.error(String(错误));
    } finally {
      set忙(false);
      await 拉一次();
    }
  };

  const 停止 = async () => {
    set忙(true);
    try {
      await invoke("停止覆盖层");
      toast.success("覆盖层已停止");
    } catch (错误) {
      toast.error(String(错误));
    } finally {
      set忙(false);
      await 拉一次();
    }
  };

  const 调透明度 = async (值: number) => {
    set状态((旧) => (旧 ? { ...旧, 透明度: 值 } : 旧));
    try {
      await invoke("设置透明度", { alpha: 值 });
    } catch (错误) {
      toast.error(String(错误));
    }
  };

  const 调缩放 = async (值: number) => {
    set缩放(值);
    try {
      await invoke("设置缩放", { level: 值 });
    } catch (错误) {
      toast.error(String(错误));
    }
  };

  const 改颜色 = async (键: keyof 颜色组, 值: string) => {
    const 新 = { ...颜色, [键]: 值 };
    set颜色(新);
    try {
      await invoke("设置配色", { 颜色: 新 });
    } catch (错误) {
      toast.error(String(错误));
    }
  };

  const 已绑定 = Boolean(状态?.目标进程号);
  const 运行中 = Boolean(状态?.运行中);
  const 地形 = 状态 && 状态.格宽 ? 状态.格宽 + " × " + 状态.格高 + " 格" : "—";
  const 玩家 = 状态?.玩家格 ? "(" + 状态.玩家格[0] + ", " + 状态.玩家格[1] + ")" : "—";
  const 目标meta = 已绑定
    ? "pid " + 状态?.目标进程号 + (状态?.目标有效 ? "" : " · 窗口已关闭")
    : "覆盖层会铺在你选中的那个游戏窗口上";

  return (
    <div className="app-shell">
      <自绘标题栏
        title="POE2地图增强"
        置顶={置顶}
        on置顶={set置顶}
        状态={状态}
        on选择目标={() => set选择中(true)}
      />
      <选择目标窗口 打开={选择中} on关闭={() => set选择中(false)} />

      <div className="shell-content">
        <section className="panel">
          <div className="panel-head">
            <span className="panel-title">目标程序</span>
            <span className="panel-hint">先选游戏窗口，再点启动</span>
          </div>
          <div className="target-row">
            <div className="target-info">
              <div className={"target-title" + (已绑定 ? "" : " is-empty")}>
                {状态?.目标标题 || "尚未选择"}
              </div>
              <div className="target-meta">{目标meta}</div>
            </div>
            <button type="button" className="btn btn-ghost" onClick={() => set选择中(true)}>
              选择
            </button>
          </div>
        </section>

        <button
          type="button"
          className={"launch" + (运行中 ? " is-stop" : "")}
          disabled={忙 || (!已绑定 && !运行中)}
          onClick={() => void (运行中 ? 停止() : 启动())}
        >
          {运行中 ? "停止覆盖层" : "启动覆盖层"}
        </button>

        <section className="panel">
          <div className="panel-head">
            <span className="panel-title">运行状态</span>
            <span className={"status-pill" + (状态?.已连接 ? " is-ok" : " is-idle")}>
              {状态?.已连接 ? "已连接" : 状态?.运行中 ? "连接中" : "未启动"}
            </span>
          </div>
          <dl className="kv">
            <dt>地形</dt>
            <dd>{地形}</dd>
            <dt>玩家格</dt>
            <dd>{玩家}</dd>
            <dt>说明</dt>
            <dd className="is-muted">{状态?.说明 || "—"}</dd>
          </dl>
        </section>

        <section className="panel">
          <div className="panel-head">
            <span className="panel-title">缩放</span>
            <span className="panel-hint">{缩放.toFixed(0)} 像素/格</span>
          </div>
          <input
            type="range"
            className="opacity-range"
            min={1}
            max={40}
            step={1}
            value={缩放}
            onChange={(事件) => void 调缩放(Number(事件.target.value))}
          />
        </section>

        <section className="panel">
          <div className="panel-head">
            <span className="panel-title">覆盖层透明度</span>
            <span className="panel-hint">{状态?.透明度 ?? 190} / 255</span>
          </div>
          <input
            type="range"
            className="opacity-range"
            min={30}
            max={255}
            step={5}
            value={状态?.透明度 ?? 190}
            onChange={(事件) => void 调透明度(Number(事件.target.value))}
          />
        </section>

        <section className="panel">
          <div className="panel-head">
            <span className="panel-title">覆盖层配色</span>
            <span className="panel-hint">改完立即生效</span>
          </div>
          <div className="color-grid">
            {(
              [
                ["道路", "道路"],
                ["墙体", "墙体"],
                ["玩家", "玩家"],
                ["怪物", "怪物"],
                ["稀有", "稀有怪物"],
                ["传奇", "传奇怪物"],
                ["尸体", "怪物尸体"],
              ] as [keyof 颜色组, string][]
            ).map(([键, 名]) => (
              <label className="color-item" key={键}>
                <input
                  type="color"
                  value={颜色[键]}
                  onChange={(事件) => void 改颜色(键, 事件.target.value)}
                />
                <span>{名}</span>
              </label>
            ))}
          </div>
        </section>

        <div className="hotkey-hint">
          热键：PageUp / PageDown 缩放 · 方向键微调锚点 · Home 复位 · Ctrl+Tab 整图对照
        </div>
      </div>
    </div>
  );
}