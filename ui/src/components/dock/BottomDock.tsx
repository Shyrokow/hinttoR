import React, { useState } from "react";
import {
  AlertTriangle,
  ClipboardPaste,
  Download,
  Flame,
  Plus,
  Scissors,
  Snowflake,
  Trash2,
} from "lucide-react";
import { saveExportedText } from "../../api/tauriBridge";
import {
  defaultPhysicalProps,
  streamDh,
  streamKind,
  streamMcp,
  streamTs,
  streamTt,
  type HeatLoadLoop,
  type HeatLoadPath,
  type ShiftStep,
  type Stream,
  type WorkspaceAnalysis,
  type WorkspaceDocument,
} from "../../types/hint";
import type { SelectedEntity } from "../grid/GridDiagramCanvas";

type BottomTab = "streams" | "exchangers" | "utilities" | "diagnostics" | "rpa" | "loops";

interface BottomDockProps {
  analysis: WorkspaceAnalysis;
  selected: SelectedEntity;
  onSelect: (e: SelectedEntity) => void;
  onUpdateDocument: (updater: (doc: WorkspaceDocument) => WorkspaceDocument) => void;
  onRemoveExchanger: (id: number) => Promise<void>;
  onHighlightLoop: (loop: HeatLoadLoop) => void;
  onHighlightPath: (path: HeatLoadPath) => void;
  onApplyShift: (steps: ShiftStep[], deltaQ: number) => Promise<void>;
}

export const BottomDock: React.FC<BottomDockProps> = ({
  analysis,
  selected,
  onSelect,
  onUpdateDocument,
  onRemoveExchanger,
  onHighlightLoop,
  onHighlightPath,
  onApplyShift,
}) => {
  const [tab, setTab] = useState<BottomTab>("streams");
  const { document: doc, hen_eval, remaining_problem: rpa, loops, paths, nam, nam_dat, utility_placement } = analysis;
  const uT = doc.project.temperature_scale === "Kelvin" ? "K" : "°C";

  const addStream = (isHot: boolean) => {
    onUpdateDocument((d) => {
      const nextId = d.project.streams.reduce((m, s) => Math.max(m, s.id), 0) + 1;
      const newStream: Stream = {
        id: nextId,
        name: isHot ? `Горячий поток H${nextId}` : `Холодный поток C${nextId}`,
        is_phase_change: false,
        h: 2.0,
        cost: d.project.default_cost_1,
        points: isHot
          ? [{ temperature: 160, enthalpy: 0 }, { temperature: 60, enthalpy: -200 }]
          : [{ temperature: 40, enthalpy: 0 }, { temperature: 140, enthalpy: 200 }],
        diagram_rect: { left: 0, top: 0, right: 0, bottom: 0 },
        physical_props: defaultPhysicalProps(),
      };
      return {
        ...d,
        project: { ...d.project, streams: [...d.project.streams, newStream] },
      };
    });
  };

  const handlePasteExcel = async () => {
    try {
      const text = await navigator.clipboard.readText();
      if (!text.trim()) return;
      const rows = text
        .trim()
        .split(/\r?\n/)
        .map((l) => l.split(/\t|;/).map((c) => c.trim()));
      const parsed: Stream[] = [];
      let nextId = doc.project.streams.reduce((m, s) => Math.max(m, s.id), 0) + 1;
      for (const r of rows) {
        if (r.length < 4) continue;
        // Format: Name, T_s, T_t, dH (or CP)
        const ts = Number(r[1].replace(",", "."));
        const tt = Number(r[2].replace(",", "."));
        const dh = Number(r[3].replace(",", "."));
        const h = r[4] ? Number(r[4].replace(",", ".")) || 2.0 : 2.0;
        if (!Number.isFinite(ts) || !Number.isFinite(tt) || !Number.isFinite(dh)) continue;
        parsed.push({
          id: nextId++,
          name: r[0] || `Поток ${nextId}`,
          is_phase_change: Math.abs(ts - tt) < 1e-9,
          h,
          cost: doc.project.default_cost_1,
          points: [
            { temperature: ts, enthalpy: 0 },
            { temperature: tt, enthalpy: dh },
          ],
          diagram_rect: { left: 0, top: 0, right: 0, bottom: 0 },
          physical_props: defaultPhysicalProps(),
        });
      }
      if (parsed.length > 0) {
        onUpdateDocument((d) => ({
          ...d,
          project: { ...d.project, streams: [...d.project.streams, ...parsed] },
        }));
      }
    } catch {
      // Clipboard denied — ignore silently
    }
  };

  const addUtility = (kind: "Hot" | "Cold") => {
    onUpdateDocument((d) => {
      const nextId = d.utilities.reduce((m, u) => Math.max(m, u.id), 0) + 1;
      return {
        ...d,
        utilities: [
          ...d.utilities,
          {
            id: nextId,
            name: kind === "Hot" ? `Пар уровень ${nextId}` : `Хладагент ${nextId}`,
            kind,
            t_supply: kind === "Hot" ? 180 : 15,
            t_target: kind === "Hot" ? 180 : 25,
            h: 2.0,
            unit_cost: kind === "Hot" ? 90 : 18,
            cost: d.project.default_cost_1,
          },
        ],
      };
    });
  };

  const errCount = hen_eval.issues.filter((i) => i.severity === "Error").length;
  const warnCount = hen_eval.issues.filter((i) => i.severity === "Warning").length;

  return (
    <div
      className="flex flex-col h-full border-t overflow-hidden"
      style={{ background: "var(--bg-paper)", borderColor: "var(--border)" }}
    >
      {/* Tab bar + context actions */}
      <div
        className="flex items-center justify-between px-2 border-b shrink-0"
        style={{ background: "var(--bg-header)", borderColor: "var(--border)" }}
      >
        <div className="flex items-center gap-0.5">
          {(
            [
              ["streams", `Таблица потоков (${doc.project.streams.length})`],
              ["exchangers", `Таблица ТО (${doc.exchangers.length})`],
              ["utilities", `Утилиты (${doc.utilities.length})`],
              ["diagnostics", `Диагностика (${errCount} / ${warnCount})`],
              ["rpa", "Остающаяся задача (RPA)"],
              ["loops", `Петли (${loops.length}), Пути (${paths.length}) и NAM`],
            ] as [BottomTab, string][]
          ).map(([k, lbl]) => (
            <button
              key={k}
              onClick={() => setTab(k)}
              className="px-2.5 py-1.5 text-[11px] font-semibold border-b-2 transition-colors cursor-pointer"
              style={{
                borderColor: tab === k ? "var(--accent)" : "transparent",
                background: tab === k ? "var(--bg-paper)" : "transparent",
                color:
                  k === "diagnostics" && errCount > 0
                    ? "var(--danger)"
                    : tab === k
                    ? "var(--accent)"
                    : "var(--text-secondary)",
              }}
            >
              {lbl}
            </button>
          ))}
        </div>

        <div className="flex items-center gap-1 py-0.5">
          {tab === "streams" && (
            <>
              <button className="cad-btn" onClick={() => addStream(true)} style={{ color: "var(--hot)" }}>
                <Plus size={11} /> Горячий
              </button>
              <button className="cad-btn" onClick={() => addStream(false)} style={{ color: "var(--cold)" }}>
                <Plus size={11} /> Холодный
              </button>
              <button
                className="cad-btn"
                onClick={handlePasteExcel}
                title="Вставить строки из Excel (колонки: Имя | T_s | T_t | ΔH | h)"
              >
                <ClipboardPaste size={11} /> Из Excel
              </button>
            </>
          )}
          {tab === "utilities" && (
            <>
              <button className="cad-btn" onClick={() => addUtility("Hot")} style={{ color: "var(--hot)" }}>
                <Flame size={11} /> + Горячая
              </button>
              <button className="cad-btn" onClick={() => addUtility("Cold")} style={{ color: "var(--cold)" }}>
                <Snowflake size={11} /> + Холодная
              </button>
            </>
          )}
          {tab === "loops" && (
            <button
              className="cad-btn"
              onClick={() => saveExportedText("nam_matrix.dat", "NAM Matrix (.dat)", "dat", nam_dat)}
            >
              <Download size={11} /> Экспорт NAM (.dat)
            </button>
          )}
        </div>
      </div>

      {/* Tab Body */}
      <div className="flex-1 overflow-auto">
        {tab === "streams" && (
          <table className="cad-table">
            <thead>
              <tr>
                <th>№</th>
                <th>Название потока</th>
                <th>Тип</th>
                <th className="text-right">T_s ({uT})</th>
                <th className="text-right">T_t ({uT})</th>
                <th className="text-right">ΔH (кВт)</th>
                <th className="text-right">m·cp</th>
                <th className="text-right">h (кВт/м²К)</th>
                <th className="text-right">Непокрыто (кВт)</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {doc.project.streams.map((s) => {
                const isHot = streamKind(s) === "Hot";
                const isSel = selected.kind === "stream" && selected.id === s.id;
                const st = hen_eval.streams.find((x) => x.stream_id === s.id);
                const mcp = streamMcp(s);
                return (
                  <tr
                    key={s.id}
                    className={`cursor-pointer ${isSel ? "selected" : ""}`}
                    onClick={() => onSelect({ kind: "stream", id: s.id })}
                  >
                    <td className="num font-bold" style={{ color: isHot ? "var(--hot)" : "var(--cold)" }}>
                      {isHot ? "H" : "C"}
                      {s.id}
                    </td>
                    <td className="font-medium max-w-[260px] truncate">{s.name || "—"}</td>
                    <td style={{ color: isHot ? "var(--hot)" : "var(--cold)" }}>
                      {isHot ? "Гор." : "Хол."}
                      {s.is_phase_change ? " (фаз.)" : s.points.length > 2 ? ` (${s.points.length} т.)` : ""}
                    </td>
                    <td className="num text-right">{streamTs(s).toFixed(2)}</td>
                    <td className="num text-right">{streamTt(s).toFixed(2)}</td>
                    <td className="num text-right font-semibold">{streamDh(s).toFixed(2)}</td>
                    <td className="num text-right">{mcp !== null ? mcp.toFixed(3) : "∞"}</td>
                    <td className="num text-right">{s.h.toFixed(2)}</td>
                    <td
                      className="num text-right font-semibold"
                      style={{ color: st?.is_complete ? "var(--recovery)" : "var(--pinch)" }}
                    >
                      {st ? (st.is_complete ? "0.0 (OK)" : st.remaining_duty.toFixed(1)) : "—"}
                    </td>
                    <td className="text-right">
                      <button
                        className="cad-btn"
                        onClick={(e) => {
                          e.stopPropagation();
                          onUpdateDocument((d) => ({
                            ...d,
                            project: {
                              ...d.project,
                              streams: d.project.streams.filter((x) => x.id !== s.id),
                            },
                          }));
                        }}
                      >
                        <Trash2 size={10} />
                      </button>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}

        {tab === "exchangers" && (
          <table className="cad-table">
            <thead>
              <tr>
                <th>№</th>
                <th>Аппарат</th>
                <th>Вид</th>
                <th className="text-right">Q (кВт)</th>
                <th className="text-right">Гор. T_in→T_out</th>
                <th className="text-right">Хол. T_in→T_out</th>
                <th className="text-right">ΔT_LM</th>
                <th className="text-right">F_T</th>
                <th className="text-right">Площадь (м²)</th>
                <th className="text-right">CAPEX ($)</th>
                <th className="text-right">Кросс-пинч</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {doc.exchangers.map((hx) => {
                const res = hen_eval.exchangers.find((r) => r.exchanger_id === hx.id);
                const isSel = selected.kind === "exchanger" && selected.id === hx.id;
                return (
                  <tr
                    key={hx.id}
                    className={`cursor-pointer ${isSel ? "selected" : ""}`}
                    onClick={() => onSelect({ kind: "exchanger", id: hx.id })}
                  >
                    <td className="num font-bold">E{hx.id}</td>
                    <td className="font-medium">{hx.name}</td>
                    <td>
                      {res?.kind === "Heater" ? "Нагреватель" : res?.kind === "Cooler" ? "Охладитель" : "Рекуператор"}
                    </td>
                    <td className="num text-right font-semibold">{hx.duty.toFixed(1)}</td>
                    <td className="num text-right" style={{ color: "var(--hot)" }}>
                      {hx.t_hot_in.toFixed(1)}→{hx.t_hot_out.toFixed(1)}
                    </td>
                    <td className="num text-right" style={{ color: "var(--cold)" }}>
                      {hx.t_cold_in.toFixed(1)}→{hx.t_cold_out.toFixed(1)}
                    </td>
                    <td className="num text-right">{res?.dt_lm !== null && res ? res.dt_lm.toFixed(2) : "—"}</td>
                    <td className="num text-right">{res?.ft_factor !== null && res ? res.ft_factor.toFixed(3) : "—"}</td>
                    <td className="num text-right font-semibold">{res?.area !== null && res ? res.area.toFixed(2) : "—"}</td>
                    <td className="num text-right">{res ? res.capital_cost.toFixed(0) : "—"}</td>
                    <td
                      className="num text-right font-semibold"
                      style={{ color: (res?.cross_pinch_heat ?? 0) > 1e-3 ? "var(--pinch)" : "var(--text-muted)" }}
                    >
                      {(res?.cross_pinch_heat ?? 0).toFixed(1)}
                    </td>
                    <td className="text-right">
                      <button
                        className="cad-btn"
                        onClick={(e) => {
                          e.stopPropagation();
                          void onRemoveExchanger(hx.id);
                        }}
                      >
                        <Trash2 size={10} />
                      </button>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}

        {tab === "utilities" && (
          <table className="cad-table">
            <thead>
              <tr>
                <th>№</th>
                <th>Утилита</th>
                <th>Тип</th>
                <th className="text-right">T_s ({uT})</th>
                <th className="text-right">T_t ({uT})</th>
                <th className="text-right">h (кВт/м²К)</th>
                <th className="text-right">Цена ($/кВт·год)</th>
                <th className="text-right">БСК-доля (кВт)</th>
                <th className="text-right">Годовая ($/год)</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {doc.utilities.map((u) => {
                const alloc = utility_placement.allocations.find((a) => a.utility_id === u.id);
                const isSel = selected.kind === "utility" && selected.id === u.id;
                return (
                  <tr
                    key={u.id}
                    className={`cursor-pointer ${isSel ? "selected" : ""}`}
                    onClick={() => onSelect({ kind: "utility", id: u.id })}
                  >
                    <td className="num font-bold">U{u.id}</td>
                    <td className="font-medium">{u.name}</td>
                    <td style={{ color: u.kind === "Hot" ? "var(--hot)" : "var(--cold)" }}>
                      {u.kind === "Hot" ? "Горячая" : "Холодная"}
                    </td>
                    <td className="num text-right">{u.t_supply.toFixed(1)}</td>
                    <td className="num text-right">{u.t_target.toFixed(1)}</td>
                    <td className="num text-right">{u.h.toFixed(2)}</td>
                    <td className="num text-right">{u.unit_cost.toFixed(1)}</td>
                    <td className="num text-right font-semibold">{alloc ? alloc.assigned_duty_kw.toFixed(1) : "0.0"}</td>
                    <td className="num text-right">{alloc ? alloc.annual_cost.toFixed(0) : "0"}</td>
                    <td className="text-right">
                      <button
                        className="cad-btn"
                        onClick={(e) => {
                          e.stopPropagation();
                          onUpdateDocument((d) => ({
                            ...d,
                            utilities: d.utilities.filter((x) => x.id !== u.id),
                          }));
                        }}
                      >
                        <Trash2 size={10} />
                      </button>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}

        {tab === "diagnostics" && (
          <div className="p-2 space-y-1">
            {hen_eval.issues.length === 0 ? (
              <div className="p-2 text-[11.5px] font-semibold" style={{ color: "var(--recovery)" }}>
                ✓ Ошибок и нарушений правил пинч-анализа в сети не обнаружено.
              </div>
            ) : (
              hen_eval.issues.map((iss, i) => (
                <button
                  key={i}
                  onClick={() => {
                    if (iss.exchanger_id !== null) onSelect({ kind: "exchanger", id: iss.exchanger_id });
                    else if (iss.stream_id !== null) onSelect({ kind: "stream", id: iss.stream_id });
                  }}
                  className="w-full text-left flex items-center gap-2 px-2 py-1 rounded-xs border text-[11.5px]"
                  style={{
                    background: iss.severity === "Error" ? "var(--hot-soft)" : "var(--pinch-soft)",
                    borderColor: iss.severity === "Error" ? "var(--danger)" : "var(--pinch)",
                    color: iss.severity === "Error" ? "var(--danger)" : "var(--pinch)",
                  }}
                >
                  <AlertTriangle size={13} className="shrink-0" />
                  <span className="num font-bold shrink-0">[{iss.code}]</span>
                  <span>{iss.message}</span>
                </button>
              ))
            )}
          </div>
        )}

        {tab === "rpa" && (
          <div className="p-2.5 grid grid-cols-1 md:grid-cols-3 gap-3 text-[11.5px]">
            <table className="cad-table md:col-span-2">
              <thead>
                <tr>
                  <th>Показатель</th>
                  <th className="text-right">Минимум (цель)</th>
                  <th className="text-right">Установлено</th>
                  <th className="text-right">Остаётся</th>
                  <th className="text-right">Прогноз (Итого)</th>
                  <th className="text-right">Штраф</th>
                </tr>
              </thead>
              <tbody>
                <tr>
                  <td className="font-semibold">Нагрев Q_H (кВт)</td>
                  <td className="num text-right">{rpa.original_q_hot_min.toFixed(1)}</td>
                  <td className="num text-right">{hen_eval.total_hot_utility.toFixed(1)}</td>
                  <td className="num text-right">{rpa.remaining_pinch.q_hot_min.toFixed(1)}</td>
                  <td className="num text-right font-semibold">{rpa.projected_q_hot.toFixed(1)}</td>
                  <td
                    className="num text-right font-bold"
                    style={{ color: rpa.energy_penalty_kw > 0.1 ? "var(--danger)" : "var(--recovery)" }}
                  >
                    +{rpa.energy_penalty_kw.toFixed(2)}
                  </td>
                </tr>
                <tr>
                  <td className="font-semibold">Охлаждение Q_C (кВт)</td>
                  <td className="num text-right">{rpa.original_q_cold_min.toFixed(1)}</td>
                  <td className="num text-right">{hen_eval.total_cold_utility.toFixed(1)}</td>
                  <td className="num text-right">{rpa.remaining_pinch.q_cold_min.toFixed(1)}</td>
                  <td className="num text-right font-semibold">{rpa.projected_q_cold.toFixed(1)}</td>
                  <td
                    className="num text-right font-bold"
                    style={{ color: rpa.energy_penalty_kw > 0.1 ? "var(--danger)" : "var(--recovery)" }}
                  >
                    +{rpa.energy_penalty_kw.toFixed(2)}
                  </td>
                </tr>
                <tr>
                  <td className="font-semibold">Площадь A (м²)</td>
                  <td className="num text-right">{rpa.original_area_min.toFixed(1)}</td>
                  <td className="num text-right">{hen_eval.total_area.toFixed(1)}</td>
                  <td className="num text-right">{rpa.remaining_area_min.toFixed(1)}</td>
                  <td className="num text-right font-semibold">{rpa.projected_area.toFixed(1)}</td>
                  <td
                    className="num text-right font-bold"
                    style={{ color: rpa.area_penalty_m2 > rpa.original_area_min * 0.1 ? "var(--pinch)" : "var(--recovery)" }}
                  >
                    {rpa.area_penalty_m2 >= 0 ? "+" : ""}
                    {rpa.area_penalty_m2.toFixed(1)}
                  </td>
                </tr>
              </tbody>
            </table>

            <div className="border rounded-xs p-2 space-y-1 text-[11px]" style={{ borderColor: "var(--border)" }}>
              <div className="font-semibold">Оценка качества текущего синтеза</div>
              <div style={{ color: "var(--text-secondary)" }}>
                Анализ остающейся задачи (Смит § 6.3, 6.5.3) сразу показывает, ухудшили ли уже установленные ТО
                глобальный энергетический или площадной оптимум.
              </div>
              <div className="pt-1 num">
                Кросс-пинч: <b>{hen_eval.total_cross_pinch_heat.toFixed(1)} кВт</b> · Штраф утилит:{" "}
                <b>{hen_eval.total_utility_pinch_penalty.toFixed(1)} кВт</b>
              </div>
            </div>
          </div>
        )}

        {tab === "loops" && (
          <div className="p-2 grid grid-cols-1 lg:grid-cols-2 gap-3">
            <div className="space-y-1.5">
              <div className="font-semibold text-[11.5px]">
                Найденные петли ({loops.length}) и пути ({paths.length}) · Независимых петель (Эйлер):{" "}
                <span className="num">{nam.independent_loops_count}</span>
              </div>
              {loops.map((lp, i) => (
                <div
                  key={`l-${i}`}
                  className="flex items-center justify-between gap-2 px-2 py-1 border rounded-xs text-[11px]"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <span className="num">
                    <b>Петля #{i + 1}:</b>{" "}
                    {lp.steps.map((s) => `${s.sign > 0 ? "+" : "−"}E${s.exchanger_id}`).join(" → ")}
                  </span>
                  <div className="flex items-center gap-1">
                    <button className="cad-btn" onClick={() => onHighlightLoop(lp)}>
                      Показать на схеме
                    </button>
                    <button
                      className="cad-btn cad-btn-primary"
                      onClick={() => onApplyShift(lp.steps, lp.max_shift_positive)}
                      title={`Удалить E${lp.breaks_exchanger_positive}`}
                    >
                      <Scissors size={11} /> Разорвать
                    </button>
                  </div>
                </div>
              ))}
              {paths.map((pt, i) => (
                <div
                  key={`p-${i}`}
                  className="flex items-center justify-between gap-2 px-2 py-1 border rounded-xs text-[11px]"
                  style={{ borderColor: "var(--border-subtle)" }}
                >
                  <span className="num">
                    <b>Путь #{i + 1}:</b>{" "}
                    {pt.steps.map((s) => `${s.sign > 0 ? "+" : "−"}E${s.exchanger_id}`).join(" → ")}
                  </span>
                  <button className="cad-btn" onClick={() => onHighlightPath(pt)}>
                    Показать на схеме
                  </button>
                </div>
              ))}
              {loops.length === 0 && paths.length === 0 && (
                <div className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                  Петли и утилитные пути появятся по мере сборки сети теплообменников.
                </div>
              )}
            </div>

            {/* Compact NAM preview */}
            <div className="overflow-auto">
              <div className="font-semibold text-[11.5px] mb-1">
                Матрица смежности узлов (NAM: {nam.nodes.length}×{nam.nodes.length}, компонент: {nam.connected_components})
              </div>
              {nam.nodes.length > 0 && (
                <table className="cad-table">
                  <thead>
                    <tr>
                      <th>Узел</th>
                      {nam.labels.map((l, i) => (
                        <th key={i} className="text-center num">{l.slice(0, 6)}</th>
                      ))}
                    </tr>
                  </thead>
                  <tbody>
                    {nam.matrix.map((row, ri) => (
                      <tr key={ri}>
                        <td className="num font-semibold">{nam.labels[ri].slice(0, 10)}</td>
                        {row.map((val, ci) => (
                          <td
                            key={ci}
                            className="text-center num"
                            style={{ fontWeight: val > 0 ? 700 : 400, color: val > 0 ? "var(--accent)" : "var(--text-muted)" }}
                          >
                            {val}
                          </td>
                        ))}
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </div>
          </div>
        )}
      </div>
    </div>
  );
};
