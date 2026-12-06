import { useEffect, useState } from "react";
import { CheckCircle2, AlertTriangle, Sparkles } from "lucide-react";
import { sweepDtMin } from "../api/tauriBridge";
import type { DtMinSweepResponse, WorkspaceAnalysis } from "../types/hint";
import { CurvesPlot, curveToSeriesPoints } from "./CurvesPlot";

interface PinchViewProps {
  analysis: WorkspaceAnalysis;
  onApplyDtMin: (dtMin: number) => void;
}

export function PinchView({ analysis, onApplyDtMin }: PinchViewProps) {
  const [dtStart, setDtStart] = useState(4);
  const [dtEnd, setDtEnd] = useState(40);
  const [sweep, setSweep] = useState<DtMinSweepResponse | null>(null);

  const { pinch, targets, process_area, feasibility, document } = analysis;

  useEffect(() => {
    let active = true;
    sweepDtMin(document.project.streams, dtStart, dtEnd, 25, document.cost_model)
      .then((res) => {
        if (active) setSweep(res);
      })
      .catch(() => {
        if (active) setSweep(null);
      });
    return () => {
      active = false;
    };
  }, [document.project.streams, document.cost_model, dtStart, dtEnd]);

  const primaryPinchShifted = pinch.pinch_temperatures_shifted[0] ?? null;

  return (
    <div className="space-y-6">
      {/* KPI Cards */}
      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-5">
        <KpiCard
          label="Мин. горячие утилиты (QH,min)"
          value={`${pinch.q_hot_min.toFixed(2)} кВт`}
          accent="text-rose-400"
        />
        <KpiCard
          label="Мин. холодные утилиты (QC,min)"
          value={`${pinch.q_cold_min.toFixed(2)} кВт`}
          accent="text-sky-400"
        />
        <KpiCard
          label="Температура пинча (Hot / Cold)"
          value={
            targets.t_pinch_hot !== null && targets.t_pinch_cold !== null
              ? `${targets.t_pinch_hot.toFixed(1)}° / ${targets.t_pinch_cold.toFixed(1)}°`
              : "Пороговая"
          }
          sub={primaryPinchShifted !== null ? `T* = ${primaryPinchShifted.toFixed(2)}°` : undefined}
          accent="text-amber-400"
        />
        <KpiCard
          label="Целевая площадь (Bath)"
          value={`${targets.area_min.toFixed(1)} м²`}
          sub={`Рекуперация: ${process_area.total_area.toFixed(1)} м²`}
          accent="text-emerald-400"
        />
        <KpiCard
          label="Мин. число ТО (MER / Общ.)"
          value={`${targets.units.n_min_mer} / ${targets.units.n_min_overall}`}
          sub={`Выше: ${targets.units.n_min_above} | Ниже: ${targets.units.n_min_below}`}
          accent="text-violet-400"
        />
      </div>

      {/* Composite Curves & Grand Composite Curve */}
      <div className="grid gap-5 xl:grid-cols-2">
        <CurvesPlot
          title="Composite Curves (Составные кривые)"
          xLabel="Энтальпия H (кВт)"
          yLabel="Температура T (°C)"
          series={[
            {
              label: "Горячая кривая (HCC)",
              color: "#f97316",
              points: curveToSeriesPoints(pinch.hot_composite_curve),
            },
            {
              label: "Холодная кривая (CCC)",
              color: "#38bdf8",
              points: curveToSeriesPoints(pinch.cold_composite_curve),
            },
          ]}
          horizontalMarkers={
            targets.t_pinch_hot !== null && targets.t_pinch_cold !== null
              ? [
                  { y: targets.t_pinch_hot, label: `Pinch Hot ${targets.t_pinch_hot.toFixed(1)}°`, color: "#fb923c" },
                  { y: targets.t_pinch_cold, label: `Pinch Cold ${targets.t_pinch_cold.toFixed(1)}°`, color: "#38bdf8" },
                ]
              : undefined
          }
        />

        <CurvesPlot
          title="Grand Composite Curve (Большая составная кривая)"
          xLabel="Чистый поток тепла H_net (кВт)"
          yLabel="Смещённая T* (°C)"
          series={[
            {
              label: "GCC (Тепловой каскад)",
              color: "#a855f7",
              points: curveToSeriesPoints(pinch.grand_composite_curve),
            },
          ]}
          horizontalMarkers={
            primaryPinchShifted !== null
              ? [{ y: primaryPinchShifted, label: `Pinch T* = ${primaryPinchShifted.toFixed(2)}°`, color: "#f59e0b" }]
              : undefined
          }
        />
      </div>

      {/* ΔT_min Sweep & Optimizer */}
      <section className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
        <div className="mb-3 flex flex-wrap items-center justify-between gap-3">
          <div>
            <h3 className="text-sm font-semibold text-slate-100">
              Анализ и оптимизация ΔT_min (CAPEX vs OPEX)
            </h3>
            <p className="text-xs text-slate-400">
              Зависимость суммарных годовых затрат (TAC), энергопотребления и площади от ΔT_min.
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-2 text-xs">
            <span className="text-slate-400">Диапазон ΔT_min:</span>
            <input
              type="number"
              value={dtStart}
              onChange={(e) => setDtStart(Math.max(1, Number(e.target.value)))}
              className="w-16 rounded border border-slate-700 bg-slate-950 px-2 py-1 font-mono text-slate-100"
            />
            <span className="text-slate-500">—</span>
            <input
              type="number"
              value={dtEnd}
              onChange={(e) => setDtEnd(Math.max(dtStart + 1, Number(e.target.value)))}
              className="w-16 rounded border border-slate-700 bg-slate-950 px-2 py-1 font-mono text-slate-100"
            />
            {sweep && (
              <button
                onClick={() => onApplyDtMin(Number(sweep.optimum.dt_min.toFixed(2)))}
                className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 px-3 py-1.5 font-medium text-white hover:bg-emerald-500"
              >
                <Sparkles className="h-3.5 w-3.5" />
                Применить оптимум ({sweep.optimum.dt_min.toFixed(2)} K)
              </button>
            )}
          </div>
        </div>

        {sweep && (
          <div className="grid gap-4 xl:grid-cols-2">
            <CurvesPlot
              title="Годовые затраты ($/год) vs ΔT_min"
              xLabel="ΔT_min (K)"
              yLabel="Затраты ($/год)"
              height={250}
              series={[
                {
                  label: "Суммарные (TAC)",
                  color: "#10b981",
                  points: sweep.points.map((p) => ({ x: p.dt_min, y: p.total_annual_cost })),
                },
                {
                  label: "Эксплуатационные (OPEX)",
                  color: "#f43f5e",
                  dashed: true,
                  points: sweep.points.map((p) => ({ x: p.dt_min, y: p.operating_cost })),
                },
                {
                  label: "Капитальные годовые",
                  color: "#38bdf8",
                  dashed: true,
                  points: sweep.points.map((p) => ({ x: p.dt_min, y: p.capital_cost_annual })),
                },
              ]}
              verticalMarker={{
                x: sweep.optimum.dt_min,
                label: `Opt ${sweep.optimum.dt_min.toFixed(1)} K`,
              }}
            />

            <CurvesPlot
              title="Энергия (QH,min) и Площадь (A_min) vs ΔT_min"
              xLabel="ΔT_min (K)"
              yLabel="кВт / м²"
              height={250}
              series={[
                {
                  label: "QH,min (кВт)",
                  color: "#f97316",
                  points: sweep.points.map((p) => ({ x: p.dt_min, y: p.q_hot_min })),
                },
                {
                  label: "A_min (м²)",
                  color: "#a855f7",
                  points: sweep.points.map((p) => ({ x: p.dt_min, y: p.area_min })),
                },
              ]}
              verticalMarker={{
                x: document.project.dt_min,
                label: `Текущ. ${document.project.dt_min} K`,
                color: "#f59e0b",
              }}
            />
          </div>
        )}
      </section>

      {/* Heat Cascade & Feasibility */}
      <div className="grid gap-5 xl:grid-cols-2">
        {/* Visual Heat Cascade (replaces Cascada.ocx!) */}
        <section className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
          <h3 className="mb-2 text-sm font-semibold text-slate-100">
            Тепловой каскад (Problem Table / замена Cascada.ocx)
          </h3>
          <div className="max-h-72 overflow-y-auto">
            <table className="w-full text-left text-xs">
              <thead>
                <tr className="border-b border-slate-800 text-slate-400">
                  <th className="px-2 py-1.5">T*_high</th>
                  <th className="px-2 py-1.5">T*_low</th>
                  <th className="px-2 py-1.5 text-right">ΣCP_hot</th>
                  <th className="px-2 py-1.5 text-right">ΣCP_cold</th>
                  <th className="px-2 py-1.5 text-right">ΔH_интерв (кВт)</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-slate-800/60 font-mono">
                {pinch.intervals.map((iv, idx) => (
                  <tr key={idx} className="hover:bg-slate-800/40">
                    <td className="px-2 py-1 text-slate-200">{iv.t_high_shifted.toFixed(2)}</td>
                    <td className="px-2 py-1 text-slate-200">{iv.t_low_shifted.toFixed(2)}</td>
                    <td className="px-2 py-1 text-right text-orange-300">{iv.sum_cp_hot.toFixed(3)}</td>
                    <td className="px-2 py-1 text-right text-sky-300">{iv.sum_cp_cold.toFixed(3)}</td>
                    <td
                      className={`px-2 py-1 text-right font-semibold ${
                        iv.delta_h >= 0 ? "text-emerald-400" : "text-rose-400"
                      }`}
                    >
                      {iv.delta_h >= 0 ? "+" : ""}
                      {iv.delta_h.toFixed(2)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>

        {/* Pinch Feasibility Criteria */}
        <section className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
          <h3 className="mb-3 text-sm font-semibold text-slate-100">
            Критерии реализуемости у пинча (Feasibility)
          </h3>
          <div className="space-y-4 text-xs">
            {[
              { title: "Выше пинча (N_H ≤ N_C, CP_H ≤ CP_C)", side: feasibility.above },
              { title: "Ниже пинча (N_H ≥ N_C, CP_H ≥ CP_C)", side: feasibility.below },
            ].map(({ title, side }) => (
              <div key={title} className="rounded-lg border border-slate-800 bg-slate-950/60 p-3">
                <div className="mb-2 flex items-center justify-between">
                  <span className="font-semibold text-slate-200">{title}</span>
                  {side.count_criterion_met ? (
                    <span className="inline-flex items-center gap-1 text-emerald-400">
                      <CheckCircle2 className="h-3.5 w-3.5" /> N_H={side.hot_streams_at_pinch.length}, N_C=
                      {side.cold_streams_at_pinch.length}
                    </span>
                  ) : (
                    <span className="inline-flex items-center gap-1 text-amber-400">
                      <AlertTriangle className="h-3.5 w-3.5" /> N_H={side.hot_streams_at_pinch.length}, N_C=
                      {side.cold_streams_at_pinch.length} (нужен Split!)
                    </span>
                  )}
                </div>
                {side.matches.length === 0 ? (
                  <p className="text-slate-500">Нет пар потоков, касающихся пинча с этой стороны.</p>
                ) : (
                  <div className="space-y-1">
                    {side.matches.map((m, i) => (
                      <div key={i} className="flex items-center justify-between gap-2">
                        <span className="font-mono text-slate-300">
                          H{m.hot_stream_id} ({m.hot_mcp?.toFixed(2) ?? "∞"}) × C{m.cold_stream_id} (
                          {m.cold_mcp?.toFixed(2) ?? "∞"})
                        </span>
                        <span className={m.feasible ? "text-emerald-400" : "text-amber-400"}>
                          {m.feasible ? "Допустимо" : "Нарушение CP"}
                        </span>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            ))}
          </div>
        </section>
      </div>
    </div>
  );
}

function KpiCard({
  label,
  value,
  sub,
  accent,
}: {
  label: string;
  value: string;
  sub?: string;
  accent: string;
}) {
  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/75 p-3.5">
      <div className="text-[11px] text-slate-400">{label}</div>
      <div className={`mt-1 font-mono text-lg font-bold ${accent}`}>{value}</div>
      {sub && <div className="mt-0.5 text-[11px] text-slate-400">{sub}</div>}
    </div>
  );
}
