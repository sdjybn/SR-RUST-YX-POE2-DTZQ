import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { toast } from "sonner";
import { 自绘标题栏 } from "./自绘标题栏";
import { 选择目标窗口 } from "./选择目标窗口";
import type { 覆盖状态, 默认配置, 颜色组, 图层组, 透明度组 } from "../工具/类型";
import { 默认颜色, 默认图层, 默认透明度 } from "../工具/类型";

type 行键 = keyof 图层组;

const 图层清单: { 键: 行键; 名: string }[] = [
  { 键: "道路", 名: "道路" },
  { 键: "墙体", 名: "墙体" },
  { 键: "玩家", 名: "玩家" },
  { 键: "怪物", 名: "普通怪物" },
  { 键: "稀有", 名: "稀有怪物" },
  { 键: "传奇", 名: "传奇怪物" },
  { 键: "尸体", 名: "怪物尸体" },
  { 键: "宝箱", 名: "宝箱" },
  { 键: "其他实体", 名: "事件 / 门 / 传送点 / NPC" },
];

export function 应用壳() {
  const [置顶, set置顶] = useState(true);
  const [选择中, set选择中] = useState(false);
  const [状态, set状态] = useState<覆盖状态 | null>(null);
  const [忙, set忙] = useState(false);
  const [颜色, set颜色] = useState<颜色组>(默认颜色);
  const [图层, set图层] = useState<图层组>(默认图层);
  const [透明度, set透明度] = useState<透明度组>(默认透明度);
  const [百分比, set百分比] = useState(100);
  const [范围, set范围] = useState<[number, number]>([30, 250]);
  // 纵向压缩比：1.0 = 不压缩（看着纵向拉长）；实机可调
  const [纵向压缩, set纵向压缩] = useState(0.625);

  const 拉一次 = useCallback(async () => {
    try {
      set状态(await invoke<覆盖状态>("读取覆盖状态"));
    } catch {
      /* 后端还没起来 */
    }
  }, []);

  // 初值一律问后端要（Rust 是唯一真源）；拿到后回推，保证界面显示=实际渲染
  useEffect(() => {
    void (async () => {
      try {
        const 默认 = await invoke<默认配置>("读取默认配置");
        set颜色(默认.配色);
        set图层(默认.图层);
        set透明度(默认.透明度表);
        set百分比(默认.百分比);
        set范围([默认.最小百分比, 默认.最大百分比]);
        set纵向压缩(默认.纵向压缩);
        void invoke("设置配色", { 颜色: 默认.配色 }).catch(() => {});
        void invoke("设置图层", { 图层: 默认.图层 }).catch(() => {});
        void invoke("设置透明度表", { 表: 默认.透明度表 }).catch(() => {});
        void invoke("设置百分比", { percent: 默认.百分比 }).catch(() => {});
        void invoke("设置纵向压缩", { 压缩: 默认.纵向压缩 }).catch(() => {});
      } catch {
        /* 后端未就绪：保留首帧兜底值 */
      }
    })();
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

  const 调百分比 = async (值: number) => {
    set百分比(值);
    try {
      await invoke("设置百分比", { percent: 值 });
    } catch (错误) {
      toast.error(String(错误));
    }
  };

  const 调纵向 = async (值: number) => {
    set纵向压缩(值);
    try {
      await invoke("设置纵向压缩", { 压缩: 值 });
    } catch (错误) {
      toast.error(String(错误));
    }
  };

  const 切图层 = async (键: 行键) => {
    const 新 = { ...图层, [键]: !图层[键] };
    set图层(新);
    try {
      await invoke("设置图层", { 图层: 新 });
    } catch (错误) {
      toast.error(String(错误));
    }
  };

  const 改颜色 = async (键: 行键, 值: string) => {
    const 新 = { ...颜色, [键]: 值 };
    set颜色(新);
    try {
      await invoke("设置配色", { 颜色: 新 });
    } catch (错误) {
      toast.error(String(错误));
    }
  };

  const 改透明度 = async (键: 行键, 值: number) => {
    const 夹 = Math.max(0, Math.min(255, Math.round(值)));
    const 新 = { ...透明度, [键]: 夹 };
    set透明度(新);
    try {
      await invoke("设置透明度表", { 表: 新 });
    } catch (错误) {
      toast.error(String(错误));
    }
  };

  const 已绑定 = Boolean(状态?.目标进程号);
  const 运行中 = Boolean(状态?.运行中);

  return (
    <div className="app-shell">
      <自绘标题栏 title="POE2地图增强" 置顶={置顶} on置顶={set置顶} />
      <选择目标窗口 打开={选择中} on关闭={() => set选择中(false)} />

      <div className="shell-content">
        <div className="console-row">
          <button
            type="button"
            className={"console-tile" + (已绑定 ? " is-bound" : "")}
            onClick={() => set选择中(true)}
          >
            <span className="tile-label">选择程序</span>
            <span className="tile-sub">{状态?.目标标题 || "未选择"}</span>
          </button>
          <button
            type="button"
            className={"console-tile" + (运行中 ? " is-running" : "")}
            disabled={忙 || (!已绑定 && !运行中)}
            onClick={() => void (运行中 ? 停止() : 启动())}
          >
            <span className="tile-label">{运行中 ? "停止覆盖" : "启动覆盖层"}</span>
            <span className="tile-sub">
              {状态?.已连接 ? "已连接" : 运行中 ? "连接中" : "未启动"}
            </span>
          </button>
        </div>

        <section className="panel">
          <div className="panel-head">
            <span className="panel-title">显示内容</span>
          </div>
          <div className="layer-header">
            <span className="col-color">颜色</span>
            <span className="col-name">内容</span>
            <span className="col-alpha">透明度</span>
            <span className="col-switch">显示</span>
          </div>
          <ul className="layer-list">
            {图层清单.map(({ 键, 名 }) => (
              <li key={键} className={"layer-row" + (图层[键] ? "" : " is-off")}>
                <input
                  type="color"
                  className="layer-color"
                  value={颜色[键]}
                  onChange={(事件) => void 改颜色(键, 事件.target.value)}
                  title="颜色"
                />
                <span className="layer-name">{名}</span>
                <input
                  type="number"
                  className="layer-alpha"
                  min={0}
                  max={255}
                  value={透明度[键]}
                  onChange={(事件) => void 改透明度(键, Number(事件.target.value))}
                  title="透明度 0-255"
                />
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
            min={范围[0]}
            max={范围[1]}
            step={5}
            value={百分比}
            onChange={(事件) => void 调百分比(Number(事件.target.value))}
          />
          <div className="panel-head" style={{ marginTop: 8 }}>
            <span className="panel-title">纵向比例</span>
            <span className="panel-hint">{(纵向压缩 * 100).toFixed(0)}%</span>
          </div>
          <input
            type="range"
            className="opacity-range"
            min={40}
            max={100}
            step={1}
            value={Math.round(纵向压缩 * 100)}
            onChange={(事件) => void 调纵向(Number(事件.target.value) / 100)}
          />
          <div className="kv-line">
            <span>玩家格</span>
            <span className="is-muted">
              {状态?.玩家格 ? "(" + 状态.玩家格[0] + ", " + 状态.玩家格[1] + ")" : "—"}
            </span>
            <span>地形</span>
            <span className="is-muted">
              {状态 && 状态.格宽 ? 状态.格宽 + "×" + 状态.格高 : "—"}
            </span>
          </div>
          <div className="hotkey-hint">
            PageUp / PageDown 缩放 · 方向键微调 · Home 复位 · Ctrl+Tab 整图
          </div>
        </section>
      </div>
    </div>
  );
}