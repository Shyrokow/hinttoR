import React, { useState } from "react";
import {
  ChevronDown,
  ChevronRight,
  CircleDot,
  Flame,
  GitFork,
  Layers,
  Repeat,
  Snowflake,
  SquareStack,
} from "lucide-react";
import {
  streamKind,
  streamTt,
  streamTs,
  type HeatLoadLoop,
  type HeatLoadPath,
  type WorkspaceAnalysis,
} from "../../types/hint";
import type { SelectedEntity } from "../grid/GridDiagramCanvas";

interface ProjectExplorerProps {
  analysis: WorkspaceAnalysis;
  selected: SelectedEntity;
  onSelect: (e: SelectedEntity) => void;
  onHighlightLoop: (loop: HeatLoadLoop) => void;
  onHighlightPath: (path: HeatLoadPath) => void;
  onToggleIntegrityArea: (areaId: number) => void;
}

export const ProjectExplorer: React.FC<ProjectExplorerProps> = ({
  analysis,
  selected,
  onSelect,
  onHighlightLoop,
  onHighlightPath,
  onToggleIntegrityArea,
}) => {
  const [openSec, setOpenSec] = useState<Record<string, boolean>>({
    streams: true,
    utilities: true,
    exchangers: true,
    loops: false,
    areas: false,
  });

  const toggle = (k: string) => setOpenSec((p) => ({ ...p, [k]: !p[k] }));
  const { document: doc, pinch, targets, loops, paths, hen_eval } = analysis;
  const uT = doc.project.temperature_scale === "Kelvin" ? "K" : "°C";

  return (
    <div
      className="flex flex-col h-full border-r overflow-hidden"
      style={{ background: "var(--bg-panel)", borderColor: "var(--border)" }}
    >
      <div
        className="px-2.5 py-1.5 border-b font-semibold text-[11px] uppercase tracking-wide flex items-center justify-between"
        style={{ background: "var(--bg-header)", borderColor: "var(--border)", color: "var(--text-secondary)" }}
      >
        <span>Проводник проекта</span>
        <span className="num text-[10px]" style={{ color: "var(--text-muted)" }}>
          {doc.project.streams.length}S · {doc.exchangers.length}E
        </span>
      </div>

      {/* Tree Content */}
      <div className="flex-1 overflow-auto py-1 text-[11.5px]">
        {/* Streams */}
        <div>
          <button
            className="w-full flex items-center gap-1 px-2 py-1 font-semibold hover:bg-[var(--bg-hover)]"
            onClick={() => toggle("streams")}
          >
            {openSec.streams ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
            <span>Потоки ({doc.project.streams.length})</span>
          </button>
          {openSec.streams && (
            <div className="pl-3 pr-1 space-y-0.5">
              {doc.project.streams.map((s) => {
                const isHot = streamKind(s) === "Hot";
                const isSel = selected.kind === "stream" && selected.id === s.id;
                const hasSplit = doc.splits.some((sp) => sp.stream_id === s.id);
                const st = hen_eval.streams.find((x) => x.stream_id === s.id);
                return (
                  <button
                    key={s.id}
                    onClick={() => onSelect({ kind: "stream", id: s.id })}
                    className="w-full flex items-center justify-between gap-1 px-1.5 py-0.5 rounded-xs text-left"
                    style={{
                      background: isSel ? "var(--bg-selected)" : "transparent",
                    }}
                  >
                    <span className="flex items-center gap-1 min-w-0">
                      <span
                        className="w-2 h-2 rounded-full shrink-0"
                        style={{ background: isHot ? "var(--hot)" : "var(--cold)" }}
                      />
                      <span className="num font-semibold shrink-0">
                        {isHot ? "H" : "C"}
                        {s.id}
                      </span>
                      <span className="truncate" style={{ color: "var(--text-secondary)" }}>
                        {s.name || `${streamTs(s).toFixed(0)}→${streamTt(s).toFixed(0)}`}
                      </span>
                      {hasSplit && <GitFork size={10} style={{ color: "var(--accent)" }} />}
                    </span>
                    <span
                      className="num text-[10px] shrink-0"
                      style={{ color: st?.is_complete ? "var(--recovery)" : "var(--text-muted)" }}
                    >
                      {st?.is_complete ? "✓" : `${streamTs(s).toFixed(0)}→${streamTt(s).toFixed(0)}`}
                    </span>
                  </button>
                );
              })}
            </div>
          )}
        </div>

        {/* Utilities */}
        <div className="mt-1">
          <button
            className="w-full flex items-center gap-1 px-2 py-1 font-semibold hover:bg-[var(--bg-hover)]"
            onClick={() => toggle("utilities")}
          >
            {openSec.utilities ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
            <Layers size={12} />
            <span>Утилиты ({doc.utilities.length})</span>
          </button>
          {openSec.utilities && (
            <div className="pl-3 pr-1 space-y-0.5">
              {doc.utilities.map((u) => {
                const isSel = selected.kind === "utility" && selected.id === u.id;
                return (
                  <button
                    key={u.id}
                    onClick={() => onSelect({ kind: "utility", id: u.id })}
                    className="w-full flex items-center justify-between gap-1 px-1.5 py-0.5 rounded-xs text-left"
                    style={{ background: isSel ? "var(--bg-selected)" : "transparent" }}
                  >
                    <span className="flex items-center gap-1 min-w-0">
                      {u.kind === "Hot" ? (
                        <Flame size={11} style={{ color: "var(--hot)" }} />
                      ) : (
                        <Snowflake size={11} style={{ color: "var(--cold)" }} />
                      )}
                      <span className="truncate">{u.name}</span>
                    </span>
                    <span className="num text-[10px]" style={{ color: "var(--text-muted)" }}>
                      {u.t_supply.toFixed(0)}
                      {uT}
                    </span>
                  </button>
                );
              })}
            </div>
          )}
        </div>

        {/* Heat Exchangers */}
        <div className="mt-1">
          <button
            className="w-full flex items-center gap-1 px-2 py-1 font-semibold hover:bg-[var(--bg-hover)]"
            onClick={() => toggle("exchangers")}
          >
            {openSec.exchangers ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
            <CircleDot size={12} />
            <span>Теплообменники ({doc.exchangers.length})</span>
          </button>
          {openSec.exchangers && (
            <div className="pl-3 pr-1 space-y-0.5">
              {doc.exchangers.length === 0 && (
                <div className="px-2 py-0.5 text-[10.5px]" style={{ color: "var(--text-muted)" }}>
                  Нет установленных ТО
                </div>
              )}
              {doc.exchangers.map((hx) => {
                const isSel = selected.kind === "exchanger" && selected.id === hx.id;
                const res = hen_eval.exchangers.find((r) => r.exchanger_id === hx.id);
                const bad = res?.issues.some((i) => i.severity === "Error");
                const cross = (res?.cross_pinch_heat ?? 0) > 1e-3;
                return (
                  <button
                    key={hx.id}
                    onClick={() => onSelect({ kind: "exchanger", id: hx.id })}
                    className="w-full flex items-center justify-between gap-1 px-1.5 py-0.5 rounded-xs text-left"
                    style={{ background: isSel ? "var(--bg-selected)" : "transparent" }}
                  >
                    <span className="truncate font-medium">
                      <span
                        className="num font-bold mr-1"
                        style={{
                          color: bad ? "var(--danger)" : cross ? "var(--pinch)" : "var(--recovery)",
                        }}
                      >
                        E{hx.id}
                      </span>
                      {hx.name}
                    </span>
                    <span className="num text-[10px]" style={{ color: "var(--text-muted)" }}>
                      {hx.duty.toFixed(0)} кВт
                    </span>
                  </button>
                );
              })}
            </div>
          )}
        </div>

        {/* Loops & Paths */}
        <div className="mt-1">
          <button
            className="w-full flex items-center gap-1 px-2 py-1 font-semibold hover:bg-[var(--bg-hover)]"
            onClick={() => toggle("loops")}
          >
            {openSec.loops ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
            <Repeat size={12} />
            <span>
              Петли ({loops.length}) и Пути ({paths.length})
            </span>
          </button>
          {openSec.loops && (
            <div className="pl-3 pr-1 space-y-0.5">
              {loops.map((lp, idx) => (
                <button
                  key={`lp-${idx}`}
                  onClick={() => onHighlightLoop(lp)}
                  className="w-full text-left px-1.5 py-0.5 rounded-xs hover:bg-[var(--bg-hover)] num text-[10.5px]"
                >
                  Петля #{idx + 1}: {lp.steps.map((s) => `E${s.exchanger_id}`).join("–")}
                </button>
              ))}
              {paths.map((pt, idx) => (
                <button
                  key={`pt-${idx}`}
                  onClick={() => onHighlightPath(pt)}
                  className="w-full text-left px-1.5 py-0.5 rounded-xs hover:bg-[var(--bg-hover)] num text-[10.5px]"
                  style={{ color: "var(--accent)" }}
                >
                  Путь #{idx + 1}: {pt.steps.map((s) => `E${s.exchanger_id}`).join("→")}
                </button>
              ))}
            </div>
          )}
        </div>

        {/* Integrity Areas */}
        {doc.integrity_areas.length > 0 && (
          <div className="mt-1">
            <button
              className="w-full flex items-center gap-1 px-2 py-1 font-semibold hover:bg-[var(--bg-hover)]"
              onClick={() => toggle("areas")}
            >
              {openSec.areas ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
              <SquareStack size={12} />
              <span>Зоны целостности ({doc.integrity_areas.length})</span>
            </button>
            {openSec.areas && (
              <div className="pl-4 pr-2 space-y-1">
                {doc.integrity_areas.map((a) => {
                  const active = doc.active_integrity_area_ids.includes(a.id);
                  return (
                    <label key={a.id} className="flex items-center gap-1.5 text-[11px] cursor-pointer">
                      <input
                        type="checkbox"
                        checked={active}
                        onChange={() => onToggleIntegrityArea(a.id)}
                      />
                      <span className="w-2.5 h-2.5 rounded-xs" style={{ background: a.color }} />
                      <span className="truncate">{a.name}</span>
                    </label>
                  );
                })}
              </div>
            )}
          </div>
        )}
      </div>

      {/* Pinned Compact Target KPI Summary */}
      <div
        className="border-t p-2.5 space-y-1 text-[11px] shrink-0"
        style={{ background: "var(--bg-paper)", borderColor: "var(--border)" }}
      >
        <div className="font-semibold text-[10.5px] uppercase tracking-wide mb-1" style={{ color: "var(--text-muted)" }}>
          Целевые показатели
        </div>
        <div className="flex justify-between">
          <span style={{ color: "var(--text-muted)" }}>Пинч (Гор/Хол):</span>
          <span className="num font-bold" style={{ color: "var(--pinch)" }}>
            {targets.t_pinch_hot !== null && targets.t_pinch_cold !== null
              ? `${targets.t_pinch_hot.toFixed(1)} / ${targets.t_pinch_cold.toFixed(1)} ${uT}`
              : "Порог"}
          </span>
        </div>
        <div className="flex justify-between">
          <span style={{ color: "var(--text-muted)" }}>Q_H,min:</span>
          <span className="num font-bold" style={{ color: "var(--hot)" }}>
            {pinch.q_hot_min.toFixed(1)} кВт
          </span>
        </div>
        <div className="flex justify-between">
          <span style={{ color: "var(--text-muted)" }}>Q_C,min:</span>
          <span className="num font-bold" style={{ color: "var(--cold)" }}>
            {pinch.q_cold_min.toFixed(1)} кВт
          </span>
        </div>
        <div className="flex justify-between">
          <span style={{ color: "var(--text-muted)" }}>A_min (1–1 / 1–2):</span>
          <span className="num font-semibold">
            {targets.area_min.toFixed(0)} / {targets.area_1_2.toFixed(0)} м²
          </span>
        </div>
        <div className="flex justify-between">
          <span style={{ color: "var(--text-muted)" }}>N_min / Секции:</span>
          <span className="num font-semibold">
            {targets.units.n_min_mer} / {targets.shells_total}
          </span>
        </div>
        <div className="flex justify-between border-t pt-1 mt-1" style={{ borderColor: "var(--border-subtle)" }}>
          <span style={{ color: "var(--text-muted)" }}>Полн. затраты TAC:</span>
          <span className="num font-bold" style={{ color: "var(--accent)" }}>
            {targets.total_annual_cost.toFixed(0)} $/год
          </span>
        </div>
      </div>
    </div>
  );
};
