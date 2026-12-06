import { useState } from "react";
import { Copy, Scissors, ArrowRightLeft } from "lucide-react";
import { analyzeShiftCost } from "../api/tauriBridge";
import type { ShiftCostPoint, ShiftStep, WorkspaceAnalysis } from "../types/hint";
import { CurvesPlot } from "./CurvesPlot";

interface LoopsViewProps {
  analysis: WorkspaceAnalysis;
  onApplyShift: (steps: ShiftStep[], deltaQ: number) => Promise<void>;
}

export function LoopsView({ analysis, onApplyShift }: LoopsViewProps) {
  const { nam, nam_dat, max_tree, loops, paths, document } = analysis;
  const [copied, setCopied] = useState(false);
  const [shiftCurve, setShiftCurve] = useState<ShiftCostPoint[] | null>(null);
  const [shiftCurveTitle, setShiftCurveTitle] = useState("");
  const [pathDq, setPathDq] = useState("20");
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  const handleCopyDat = async () => {
    await navigator.clipboard.writeText(nam_dat);
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  const handlePreviewCost = async (title: string, steps: ShiftStep[], dqStart: number, dqEnd: number) => {
    setShiftCurveTitle(title);
    const pts = await analyzeShiftCost(document, steps, dqStart, dqEnd, 15);
    setShiftCurve(pts);
  };

  const handleShift = async (steps: ShiftStep[], dq: number) => {
    setErrorMsg(null);
    try {
      await onApplyShift(steps, dq);
      setShiftCurve(null);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  return (
    <div className="space-y-6">
      {/* Topology Overview & NAM */}
      <div className="grid gap-5 xl:grid-cols-12">
        <section className="rounded-xl border border-slate-800 bg-slate-900/70 p-4 xl:col-span-5">
          <div className="mb-3 flex items-center justify-between">
            <h3 className="text-sm font-semibold text-slate-100">Топология сети (NAM &amp; Maximum Tree)</h3>
            <button
              onClick={handleCopyDat}
              className="inline-flex items-center gap-1 rounded border border-slate-700 bg-slate-800 px-2 py-1 text-xs text-slate-200 hover:bg-slate-700"
            >
              <Copy className="h-3 w-3" /> {copied ? "Скопировано!" : "Экспорт .dat"}
            </button>
          </div>
          <div className="grid grid-cols-2 gap-2.5 text-xs">
            <div className="rounded-lg border border-slate-800 bg-slate-950/60 p-2.5">
              <div className="text-slate-400">Узлы (V) / ТО (E)</div>
              <div className="mt-0.5 font-mono text-sm font-bold text-slate-100">
                {nam.nodes.length} / {nam.num_exchangers}
              </div>
            </div>
            <div className="rounded-lg border border-slate-800 bg-slate-950/60 p-2.5">
              <div className="text-slate-400">Независимых петель (E−V+C)</div>
              <div className="mt-0.5 font-mono text-sm font-bold text-violet-300">
                {nam.independent_loops_count}
              </div>
            </div>
            <div className="rounded-lg border border-slate-800 bg-slate-950/60 p-2.5">
              <div className="text-slate-400">Остов (Maximum Tree)</div>
              <div className="mt-0.5 font-mono text-xs text-emerald-300">
                {max_tree.tree_exchanger_ids.length > 0
                  ? max_tree.tree_exchanger_ids.map((id) => `#${id}`).join(", ")
                  : "—"}
              </div>
            </div>
            <div className="rounded-lg border border-slate-800 bg-slate-950/60 p-2.5">
              <div className="text-slate-400">Хорды (петли)</div>
              <div className="mt-0.5 font-mono text-xs text-amber-300">
                {max_tree.chord_exchanger_ids.length > 0
                  ? max_tree.chord_exchanger_ids.map((id) => `#${id}`).join(", ")
                  : "—"}
              </div>
            </div>
          </div>
        </section>

        {/* NAM Matrix */}
        <section className="rounded-xl border border-slate-800 bg-slate-900/70 p-4 xl:col-span-7">
          <h3 className="mb-2 text-sm font-semibold text-slate-100">Матрица смежности узлов (NAM)</h3>
          {nam.nodes.length === 0 ? (
            <p className="py-6 text-center text-xs text-slate-500">
              Добавьте теплообменники на вкладке «Сетка ТО», чтобы построить граф сети.
            </p>
          ) : (
            <div className="overflow-x-auto">
              <table className="text-center font-mono text-[11px]">
                <thead>
                  <tr className="text-slate-400">
                    <th className="px-2 py-1 text-left">Узел</th>
                    {nam.labels.map((lbl, i) => (
                      <th key={i} className="px-2 py-1">
                        {lbl.split(" ")[0]}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-800/60">
                  {nam.matrix.map((row, r) => (
                    <tr key={r}>
                      <td className="px-2 py-1 text-left text-slate-300">{nam.labels[r]}</td>
                      {row.map((val, c) => (
                        <td
                          key={c}
                          className={`px-2 py-1 ${
                            val > 0 ? "font-bold text-violet-300" : "text-slate-600"
                          }`}
                        >
                          {val}
                        </td>
                      ))}
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </section>
      </div>

      {errorMsg && (
        <div className="rounded-lg border border-rose-500/40 bg-rose-500/10 px-3 py-2 text-xs text-rose-300">
          {errorMsg}
        </div>
      )}

      {/* Loops & Paths Lists */}
      <div className="grid gap-5 xl:grid-cols-2">
        <section className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
          <h3 className="mb-3 text-sm font-semibold text-slate-100">
            Тепловые петли ({loops.length})
          </h3>
          {loops.length === 0 ? (
            <p className="text-xs text-slate-500">В текущей сети нет замкнутых петель.</p>
          ) : (
            <div className="space-y-2.5 text-xs">
              {loops.map((lp, idx) => (
                <div key={idx} className="rounded-lg border border-slate-800 bg-slate-950/60 p-3">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="font-mono text-slate-200">
                      Петля #{idx + 1}:{" "}
                      {lp.steps.map((s) => `${s.sign > 0 ? "+" : "−"}E${s.exchanger_id}`).join(" → ")}
                    </div>
                    <div className="flex items-center gap-1.5">
                      <button
                        onClick={() =>
                          handlePreviewCost(
                            `Петля #${idx + 1} Cost Analysis`,
                            lp.steps,
                            -lp.max_shift_negative,
                            lp.max_shift_positive
                          )
                        }
                        className="rounded border border-slate-700 bg-slate-800 px-2 py-1 text-slate-200 hover:bg-slate-700"
                      >
                        График TAC
                      </button>
                      <button
                        onClick={() => handleShift(lp.steps, lp.max_shift_positive)}
                        className="inline-flex items-center gap-1 rounded bg-amber-600 px-2.5 py-1 font-medium text-white hover:bg-amber-500"
                        title={`Удалить E${lp.breaks_exchanger_positive} (ΔQ = +${lp.max_shift_positive.toFixed(1)} кВт)`}
                      >
                        <Scissors className="h-3 w-3" /> Разорвать (убрать E{lp.breaks_exchanger_positive})
                      </button>
                    </div>
                  </div>
                </div>
              ))}
            </div>
          )}
        </section>

        <section className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
          <div className="mb-3 flex items-center justify-between">
            <h3 className="text-sm font-semibold text-slate-100">Тепловые пути ({paths.length})</h3>
            <div className="flex items-center gap-1.5 text-xs">
              <span className="text-slate-400">Сдвиг ΔQ (кВт):</span>
              <input
                type="number"
                value={pathDq}
                onChange={(e) => setPathDq(e.target.value)}
                className="w-20 rounded border border-slate-700 bg-slate-950 px-2 py-1 font-mono text-slate-100"
              />
            </div>
          </div>
          {paths.length === 0 ? (
            <p className="text-xs text-slate-500">
              Путей от горячей до холодной утилиты не найдено.
            </p>
          ) : (
            <div className="space-y-2.5 text-xs">
              {paths.map((p, idx) => (
                <div key={idx} className="rounded-lg border border-slate-800 bg-slate-950/60 p-3">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="font-mono text-slate-200">
                      Путь #{idx + 1} (U{p.hot_utility_id}→U{p.cold_utility_id}):{" "}
                      {p.steps.map((s) => `${s.sign > 0 ? "+" : "−"}E${s.exchanger_id}`).join(" → ")}
                    </div>
                    <div className="flex items-center gap-1.5">
                      <button
                        onClick={() =>
                          handlePreviewCost(
                            `Путь #${idx + 1} Cost Analysis`,
                            p.steps,
                            0,
                            Math.max(10, p.max_shift_positive * 0.9)
                          )
                        }
                        className="rounded border border-slate-700 bg-slate-800 px-2 py-1 text-slate-200 hover:bg-slate-700"
                      >
                        График TAC
                      </button>
                      <button
                        onClick={() => handleShift(p.steps, Number(pathDq) || 0)}
                        className="inline-flex items-center gap-1 rounded bg-sky-600 px-2.5 py-1 font-medium text-white hover:bg-sky-500"
                      >
                        <ArrowRightLeft className="h-3 w-3" /> Сдвинуть ΔQ
                      </button>
                    </div>
                  </div>
                </div>
              ))}
            </div>
          )}
        </section>
      </div>

      {/* Cost Analysis Plot */}
      {shiftCurve && shiftCurve.length > 0 && (
        <CurvesPlot
          title={shiftCurveTitle}
          xLabel="Сдвиг нагрузки ΔQ (кВт)"
          yLabel="Годовые затраты TAC ($/год)"
          height={250}
          series={[
            {
              label: "Суммарные затраты (TAC)",
              color: "#10b981",
              points: shiftCurve.map((c) => ({ x: c.delta_q, y: c.total_annual_cost })),
            },
            {
              label: "OPEX ($/год)",
              color: "#f43f5e",
              dashed: true,
              points: shiftCurve.map((c) => ({ x: c.delta_q, y: c.operating_cost })),
            },
          ]}
        />
      )}
    </div>
  );
}
