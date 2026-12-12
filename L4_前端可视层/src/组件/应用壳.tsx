import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { toast } from "sonner";
import { 自绘标题栏 } from "./自绘标题栏";
import { 选择目标窗口 } from "./选择目标窗口";
import type { 覆盖状态, 颜色组, 图层组 } from "../工具/类型";
import { 默认颜色, 默认图层 } from "../工具/类型";

const 图层清单: [keyof 图层组, string][] = [
  ["道路", "道路"],
  ["墙体", "墙体"],
  ["玩家", "玩家"],
  ["怪物", "普通怪物"],
  ["稀有", "稀有怪物"],
  ["传奇", "传奇怪物"],
  ["尸体", "怪物尸体"],
  ["宝箱", "宝箱（走过去即隐藏）"],
  ["其他实体", "事件 / 门 / 传送点 / NPC"],
];

export function 应用壳() {
  const [置顶, set置顶] = useState(true);
  const [选择中, set选择中] = useState(false);
  const [状态, set状态] = useState<覆盖状态 | null>(null);
  const [忙, set忙] = useState(false);
  const [颜色, set颜色] = useState<颜色组>(默认颜色);
  const [图层, set图层] = useState<图层组>(默认图层);
  const [百分比, set百分比] = useState(100);

  const 拉一次 = useCallback(async () => {
    try {
      set状态(await invoke<覆盖状态>("读取覆盖状态"));
    } catch {
      /* 后端还没起来 */
    }
  }, []);

  useEffect(() => {
    void 拉一次();
    const 定时 = window.setInterval(() => void 拉一次(), 400);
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

  const 调百分比 = async (值: number) => {
    set百分比(值);
    try {
      await invoke("设置百分比", { percent: 值 });
    } catch (错误) {
      toast.error(String(错误));
    }
  };

  const 切图层 = async (键: keyof 图层组) => {
    const 新 = { ...图层, [键]: !图层[键] };
    set图层(新);
    try {
      await invoke("设置图层", { 图层: 新 });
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
            <span className={"status-pill" + (状态?.已连接 ? " is-ok" : " is-idle")}>
              {状态?.已连接 ? "已连接" : 状态?.运行中 ? "连接中" : "未启动"}
            </span>
          </div>
          <div className="target-row">
            <div className="target-info">
              <div className={"target-title" + (已绑定 ? "" : " is-empty")}>
                {状态?.目标标题 || "尚未选择"}
              </div>
              <div className="target-meta">
                {已绑定
                  ? "pid " + 状态?.目标进程号 + (状态?.目标有效 ? "" : " · 窗口已关闭")
                  : "先选游戏窗口再启动"}
              </div>
            </div>
            <button type="button" className="btn btn-ghost" onClick={() => set选择中(true)}>
              选择
            </button>
          </div>
          <button
            type="button"
            className={"launch" + (运行中 ? " is-stop" : "")}
            disabled={忙 || (!已绑定 && !运行中)}
            onClick={() => void (运行中 ? 停止() : 启动())}
          >
            {运行中 ? "停止覆盖层" : "启动覆盖层"}
          </button>
        </section>

        <section className="panel">
          <div className="panel-head">
            <span className="panel-title">显示内容</span>
            <span className="panel-hint">勾选即时生效</span>
          </div>
          <ul className="layer-list">
            {图层清单.map(([键, 名]) => (
              <li key={键} className="layer-row">
                <span className="layer-name">{名}</span>
                <button
                  type="button"
                  className={"switch" + (图层[键] ? " is-on" : "")}
                  onClick={() => void 切图层(键)}
                  aria-pressed={图层[键]}
                >
                  <span className="switch-dot" />
                </button>
              </li>
            ))}
          </ul>
        </section>

        <section className="panel">
          <div className="panel-head">
            <span className="panel-title">缩放</span>
            <span className="panel-hint">{百分比.toFixed(0)}%</span>
          </div>
          <input
            type="range"
            className="opacity-range"
            min={20}
            max={400}
            step={5}
            value={百分比}
            onChange={(事件) => void 调百分比(Number(事件.target.value))}
          />
        </section>

        <section className="panel">
          <div className="panel-head">
            <span className="panel-title">透明度</span>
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
            <span className="panel-title">配色</span>
            <span className="panel-hint">改完立即生效</span>
          </div>
          <div className="color-grid">
            {(
              [
                ["道路", "道路"],
                ["墙体", "墙体"],
                ["玩家", "玩家"],
                ["怪物", "怪物"],
                ["稀有", "稀有"],
                ["传奇", "传奇"],
                ["尸体", "尸体"],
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

        <section className="panel">
          <dl className="kv">
            <dt>地形</dt>
            <dd>{状态 && 状态.格宽 ? 状态.格宽 + " × " + 状态.格高 + " 格" : "—"}</dd>
            <dt>玩家格</dt>
            <dd>{状态?.玩家格 ? "(" + 状态.玩家格[0] + ", " + 状态.玩家格[1] + ")" : "—"}</dd>
            <dt>说明</dt>
            <dd className="is-muted">{状态?.说明 || "—"}</dd>
          </dl>
          <div className="hotkey-hint">
            热键：PageUp / PageDown 缩放 · 方向键微调 · Home 复位 · Ctrl+Tab 整图对照
          </div>
        </section>
      </div>
    </div>
  );
}
