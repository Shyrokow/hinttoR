import { useState } from "react";
import { Plus, Trash2, AlertTriangle, CheckCircle2, Split } from "lucide-react";
import {
  type ExchangerSide,
  type ExchangerSpec,
  type PlaceExchangerRequest,
  type PlacementMode,
  type WorkspaceAnalysis,
  streamKind,
} from "../types/hint";
import { GridDiagram } from "./GridDiagram";

interface HenViewProps {
  analysis: WorkspaceAnalysis;
  onPlaceExchanger: (req: PlaceExchangerRequest) => Promise<void>;
  onRemoveExchanger: (id: number) => Promise<void>;
  onSetSplit: (streamId: number, fractions: number[]) => Promise<void>;
}

type UiHxKind = "Recuperative" | "Heater" | "Cooler";
type UiSpecKind = "TickOff" | "Duty" | "HotOutletTemp" | "ColdOutletTemp";

export function HenView({
  analysis,
  onPlaceExchanger,
  onRemoveExchanger,
  onSetSplit,
}: HenViewProps) {
  const { document, hen_eval, remaining_problem, targets } = analysis;
  const streams = document.project.streams;
  const hotStreams = streams.filter((s) => streamKind(s) === "Hot");
  const coldStreams = streams.filter((s) => streamKind(s) === "Cold");
  const hotUtilities = document.utilities.filter((u) => u.kind === "Hot");
  const coldUtilities = document.utilities.filter((u) => u.kind === "Cold");

  const [selectedHxId, setSelectedHxId] = useState<number | null>(null);
  const [hxKind, setHxKind] = useState<UiHxKind>("Recuperative");
  const [mode, setMode] = useState<PlacementMode>("AbovePinch");
  const [name, setName] = useState("");
  const [hotStreamId, setHotStreamId] = useState<number>(hotStreams[0]?.id ?? 1);
  const [coldStreamId, setColdStreamId] = useState<number>(coldStreams[0]?.id ?? 1);
  const [hotUtilId, setHotUtilId] = useState<number>(hotUtilities[0]?.id ?? 1);
  const [coldUtilId, setColdUtilId] = useState<number>(coldUtilities[0]?.id ?? 2);
  const [specKind, setSpecKind] = useState<UiSpecKind>("TickOff");
  const [specVal, setSpecVal] = useState("100");
  const [tHotAnchor, setTHotAnchor] = useState("");
  const [tColdAnchor, setTColdAnchor] = useState("");
  const [shells, setShells] = useState(0);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  // Split controls
  const [splitStreamId, setSplitStreamId] = useState<number>(coldStreams[0]?.id ?? streams[0]?.id ?? 1);
  const [splitText, setSplitText] = useState("0.5, 0.5");

  const handlePlace = async () => {
    setErrorMsg(null);
    const hot: ExchangerSide =
      hxKind === "Heater"
        ? { Utility: { utility_id: hotUtilId } }
        : { ProcessStream: { stream_id: hotStreamId, branch: null } };
    const cold: ExchangerSide =
      hxKind === "Cooler"
        ? { Utility: { utility_id: coldUtilId } }
        : { ProcessStream: { stream_id: coldStreamId, branch: null } };

    const v = Number(specVal);
    let spec: ExchangerSpec = "TickOff";
    if (specKind === "Duty") spec = { Duty: v };
    else if (specKind === "HotOutletTemp") spec = { HotOutletTemp: v };
    else if (specKind === "ColdOutletTemp") spec = { ColdOutletTemp: v };

    const defaultLabel =
      hxKind === "Recuperative"
        ? `E${document.exchangers.length + 1}`
        : hxKind === "Heater"
        ? `H${document.exchangers.length + 1}`
        : `C${document.exchangers.length + 1}`;

    try {
      await onPlaceExchanger({
        name: name.trim() || defaultLabel,
        mode,
        hot,
        cold,
        t_hot_anchor: tHotAnchor.trim() === "" ? null : Number(tHotAnchor),
        t_cold_anchor: tColdAnchor.trim() === "" ? null : Number(tColdAnchor),
        spec,
        shells,
      });
      setName("");
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleApplySplit = async () => {
    setErrorMsg(null);
    const parts = splitText
      .split(/[,;\s]+/)
      .map((s) => Number(s.trim()))
      .filter((n) => Number.isFinite(n));
    try {
      await onSetSplit(splitStreamId, parts);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  return (
    <div className="space-y-5">
      {/* Main Grid Diagram */}
      <GridDiagram
        streams={streams}
        streamStatuses={hen_eval.streams}
        exchangers={document.exchangers}
        exchangerResults={hen_eval.exchangers}
        tPinchHot={targets.t_pinch_hot}
        tPinchCold={targets.t_pinch_cold}
        selectedExchangerId={selectedHxId}
        onSelectExchanger={setSelectedHxId}
      />

      {/* Composer + Remaining Problem Analysis */}
      <div className="grid gap-5 xl:grid-cols-12">
        {/* Left: Place Exchanger Panel (HINT Specifications dialog!) */}
        <section className="rounded-xl border border-slate-800 bg-slate-900/75 p-4 xl:col-span-7">
          <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
            <h3 className="text-sm font-semibold text-slate-100">
              Поставить теплообменник (как в HINT)
            </h3>
            <div className="flex rounded-lg border border-slate-800 bg-slate-950 p-0.5 text-xs">
              {(
                [
                  ["Recuperative", "Рекуперативный"],
                  ["Heater", "Нагреватель (HU)"],
                  ["Cooler", "Холодильник (CU)"],
                ] as const
              ).map(([k, lbl]) => (
                <button
                  key={k}
                  onClick={() => setHxKind(k)}
                  className={`rounded-md px-2.5 py-1 font-medium transition ${
                    hxKind === k ? "bg-violet-600 text-white" : "text-slate-400 hover:text-slate-200"
                  }`}
                >
                  {lbl}
                </button>
              ))}
            </div>
          </div>

          <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3 text-xs">
            <label className="flex flex-col gap-1">
              <span className="text-slate-400">Зона постановки</span>
              <select
                value={mode}
                onChange={(e) => setMode(e.target.value as PlacementMode)}
                className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-slate-100"
              >
                <option value="AbovePinch">Выше пинча (от пинча ↑)</option>
                <option value="BelowPinch">Ниже пинча (от пинча ↓)</option>
                <option value="FromInlets">От входов потоков</option>
              </select>
            </label>

            <label className="flex flex-col gap-1">
              <span className="text-orange-300">
                {hxKind === "Heater" ? "Горячая утилита" : "Горячий поток"}
              </span>
              {hxKind === "Heater" ? (
                <select
                  value={hotUtilId}
                  onChange={(e) => setHotUtilId(Number(e.target.value))}
                  className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-slate-100"
                >
                  {hotUtilities.map((u) => (
                    <option key={u.id} value={u.id}>
                      U{u.id}: {u.name} ({u.t_supply}°)
                    </option>
                  ))}
                </select>
              ) : (
                <select
                  value={hotStreamId}
                  onChange={(e) => setHotStreamId(Number(e.target.value))}
                  className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-slate-100"
                >
                  {hotStreams.map((s) => {
                    const st = hen_eval.streams.find((x) => x.stream_id === s.id);
                    return (
                      <option key={s.id} value={s.id}>
                        #{s.id} {s.name || "Горячий"} (ост. {st?.remaining_duty.toFixed(0)} кВт)
                      </option>
                    );
                  })}
                </select>
              )}
            </label>

            <label className="flex flex-col gap-1">
              <span className="text-sky-300">
                {hxKind === "Cooler" ? "Холодная утилита" : "Холодный поток"}
              </span>
              {hxKind === "Cooler" ? (
                <select
                  value={coldUtilId}
                  onChange={(e) => setColdUtilId(Number(e.target.value))}
                  className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-slate-100"
                >
                  {coldUtilities.map((u) => (
                    <option key={u.id} value={u.id}>
                      U{u.id}: {u.name} ({u.t_supply}→{u.t_target}°)
                    </option>
                  ))}
                </select>
              ) : (
                <select
                  value={coldStreamId}
                  onChange={(e) => setColdStreamId(Number(e.target.value))}
                  className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-slate-100"
                >
                  {coldStreams.map((s) => {
                    const st = hen_eval.streams.find((x) => x.stream_id === s.id);
                    return (
                      <option key={s.id} value={s.id}>
                        #{s.id} {s.name || "Холодный"} (ост. {st?.remaining_duty.toFixed(0)} кВт)
                      </option>
                    );
                  })}
                </select>
              )}
            </label>

            <label className="flex flex-col gap-1">
              <span className="text-slate-400">Спецификация</span>
              <select
                value={specKind}
                onChange={(e) => setSpecKind(e.target.value as UiSpecKind)}
                className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-slate-100"
              >
                <option value="TickOff">Tick-Off (макс. до закрытия)</option>
                <option value="Duty">Мощность Q (кВт)</option>
                <option value="HotOutletTemp">Выход горячего T_h,out (°C)</option>
                <option value="ColdOutletTemp">Выход холодного T_c,out (°C)</option>
              </select>
            </label>

            {specKind !== "TickOff" && (
              <label className="flex flex-col gap-1">
                <span className="text-slate-400">Значение ({specKind === "Duty" ? "кВт" : "°C"})</span>
                <input
                  type="number"
                  step="0.1"
                  value={specVal}
                  onChange={(e) => setSpecVal(e.target.value)}
                  className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100"
                />
              </label>
            )}

            <label className="flex flex-col gap-1">
              <span className="text-slate-400">Название (опц.)</span>
              <input
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="Напр. Корпус II"
                className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-slate-100"
              />
            </label>

            <label className="flex flex-col gap-1">
              <span className="text-slate-400">Якорь T_hot (опц.)</span>
              <input
                type="number"
                step="0.1"
                value={tHotAnchor}
                onChange={(e) => setTHotAnchor(e.target.value)}
                placeholder="Авто"
                className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100"
              />
            </label>

            <label className="flex flex-col gap-1">
              <span className="text-slate-400">Якорь T_cold (опц.)</span>
              <input
                type="number"
                step="0.1"
                value={tColdAnchor}
                onChange={(e) => setTColdAnchor(e.target.value)}
                placeholder="Авто"
                className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100"
              />
            </label>

            <label className="flex flex-col gap-1">
              <span className="text-slate-400">Корпусов 1-2 (0 = противоток)</span>
              <input
                type="number"
                min={0}
                max={10}
                value={shells}
                onChange={(e) => setShells(Math.max(0, Number(e.target.value)))}
                className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100"
              />
            </label>
          </div>

          {errorMsg && (
            <div className="mt-3 rounded-lg border border-rose-500/40 bg-rose-500/10 px-3 py-2 text-xs text-rose-300">
              {errorMsg}
            </div>
          )}

          <div className="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-slate-800 pt-3">
            <button
              onClick={handlePlace}
              className="inline-flex items-center gap-1.5 rounded-lg bg-violet-600 px-4 py-2 text-xs font-semibold text-white hover:bg-violet-500"
            >
              <Plus className="h-4 w-4" /> Добавить теплообменник
            </button>

            {/* Quick Stream Split control */}
            <div className="flex flex-wrap items-center gap-2 text-xs">
              <Split className="h-3.5 w-3.5 text-slate-400" />
              <select
                value={splitStreamId}
                onChange={(e) => setSplitStreamId(Number(e.target.value))}
                className="rounded border border-slate-700 bg-slate-950 px-2 py-1 text-slate-200"
              >
                {streams.map((s) => (
                  <option key={s.id} value={s.id}>
                    Split #{s.id}
                  </option>
                ))}
              </select>
              <input
                value={splitText}
                onChange={(e) => setSplitText(e.target.value)}
                placeholder="0.5, 0.5"
                className="w-24 rounded border border-slate-700 bg-slate-950 px-2 py-1 font-mono text-slate-100"
              />
              <button
                onClick={handleApplySplit}
                className="rounded border border-slate-700 bg-slate-800 px-2.5 py-1 text-slate-200 hover:bg-slate-700"
              >
                Разбить
              </button>
            </div>
          </div>
        </section>

        {/* Right: Remaining Problem Analysis & Diagnostics */}
        <section className="rounded-xl border border-slate-800 bg-slate-900/75 p-4 xl:col-span-5">
          <h3 className="mb-3 text-sm font-semibold text-slate-100">
            Диагностика сети &amp; Remaining Problem Analysis
          </h3>

          <div className="grid grid-cols-2 gap-2.5 text-xs">
            <div className="rounded-lg border border-slate-800 bg-slate-950/60 p-2.5">
              <div className="text-slate-400">Рекуперация</div>
              <div className="mt-0.5 font-mono text-sm font-bold text-violet-300">
                {hen_eval.total_recuperated_duty.toFixed(1)} кВт
              </div>
            </div>
            <div className="rounded-lg border border-slate-800 bg-slate-950/60 p-2.5">
              <div className="text-slate-400">Штраф пинча (Cross + Util)</div>
              <div
                className={`mt-0.5 font-mono text-sm font-bold ${
                  hen_eval.total_pinch_penalty > 0.01 ? "text-amber-400" : "text-emerald-400"
                }`}
              >
                {hen_eval.total_pinch_penalty.toFixed(2)} кВт
              </div>
            </div>
            <div className="rounded-lg border border-slate-800 bg-slate-950/60 p-2.5">
              <div className="text-slate-400">RPA Прогноз QH / QC</div>
              <div className="mt-0.5 font-mono text-xs font-semibold text-slate-200">
                {remaining_problem.projected_q_hot.toFixed(1)} / {remaining_problem.projected_q_cold.toFixed(1)} кВт
              </div>
            </div>
            <div className="rounded-lg border border-slate-800 bg-slate-950/60 p-2.5">
              <div className="text-slate-400">RPA Штраф энергии / площади</div>
              <div
                className={`mt-0.5 font-mono text-xs font-semibold ${
                  remaining_problem.energy_penalty_kw > 0.1 ? "text-amber-400" : "text-emerald-400"
                }`}
              >
                +{remaining_problem.energy_penalty_kw.toFixed(2)} кВт |{" "}
                {remaining_problem.area_penalty_m2 >= 0 ? "+" : ""}
                {remaining_problem.area_penalty_m2.toFixed(1)} м²
              </div>
            </div>
          </div>

          <div className="mt-3 max-h-40 space-y-1.5 overflow-y-auto text-xs">
            {hen_eval.issues.length === 0 ? (
              <div className="flex items-center gap-2 rounded-lg border border-emerald-500/30 bg-emerald-500/10 px-3 py-2 text-emerald-300">
                <CheckCircle2 className="h-4 w-4 shrink-0" />
                Нарушений правил пинча и 2-го начала не обнаружено!
              </div>
            ) : (
              hen_eval.issues.map((iss, idx) => (
                <div
                  key={idx}
                  className={`flex items-start gap-2 rounded-lg border px-2.5 py-1.5 ${
                    iss.severity === "Error"
                      ? "border-rose-500/40 bg-rose-500/10 text-rose-300"
                      : "border-amber-500/40 bg-amber-500/10 text-amber-300"
                  }`}
                >
                  <AlertTriangle className="mt-0.5 h-3.5 w-3.5 shrink-0" />
                  <div>
                    <span className="font-mono font-semibold">[{iss.code}]</span> {iss.message}
                  </div>
                </div>
              ))
            )}
          </div>
        </section>
      </div>

      {/* Heat Exchangers Results Table */}
      <section className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
        <div className="mb-2 flex items-center justify-between">
          <h3 className="text-sm font-semibold text-slate-100">
            Установленные теплообменники ({document.exchangers.length})
          </h3>
          <div className="font-mono text-xs text-slate-400">
            Площадь: <b className="text-slate-200">{hen_eval.total_area.toFixed(1)} м²</b> | CAPEX:{" "}
            <b className="text-slate-200">${hen_eval.total_capital_cost.toFixed(0)}</b> | OPEX:{" "}
            <b className="text-slate-200">${hen_eval.total_operating_cost.toFixed(0)}/год</b>
          </div>
        </div>

        {document.exchangers.length === 0 ? (
          <p className="py-4 text-center text-xs text-slate-500">
            Теплообменников пока нет — выберите горячий и холодный потоки (или утилиту) выше и нажмите «Добавить теплообменник».
          </p>
        ) : (
          <div className="overflow-x-auto">
            <table className="w-full text-left text-xs">
              <thead>
                <tr className="border-b border-slate-800 text-slate-400">
                  <th className="px-2 py-2">#</th>
                  <th className="px-2 py-2">Название</th>
                  <th className="px-2 py-2">Тип</th>
                  <th className="px-2 py-2 text-right">Q (кВт)</th>
                  <th className="px-2 py-2 text-right">Hot (in→out)</th>
                  <th className="px-2 py-2 text-right">Cold (in→out)</th>
                  <th className="px-2 py-2 text-right">ΔT_LM</th>
                  <th className="px-2 py-2 text-right">A (м²)</th>
                  <th className="px-2 py-2 text-right">CAPEX ($)</th>
                  <th className="px-2 py-2 text-center">Удалить</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-slate-800/70 font-mono">
                {document.exchangers.map((hx) => {
                  const res = hen_eval.exchangers.find((r) => r.exchanger_id === hx.id);
                  return (
                    <tr
                      key={hx.id}
                      onClick={() => setSelectedHxId(hx.id)}
                      className={`cursor-pointer hover:bg-slate-800/40 ${
                        selectedHxId === hx.id ? "bg-violet-500/10" : ""
                      }`}
                    >
                      <td className="px-2 py-1.5 font-semibold text-slate-300">{hx.id}</td>
                      <td className="px-2 py-1.5 font-sans text-slate-100">{hx.name}</td>
                      <td className="px-2 py-1.5 font-sans text-slate-300">{res?.kind}</td>
                      <td className="px-2 py-1.5 text-right text-slate-100">{hx.duty.toFixed(1)}</td>
                      <td className="px-2 py-1.5 text-right text-orange-300">
                        {hx.t_hot_in.toFixed(1)}→{hx.t_hot_out.toFixed(1)}
                      </td>
                      <td className="px-2 py-1.5 text-right text-sky-300">
                        {hx.t_cold_in.toFixed(1)}→{hx.t_cold_out.toFixed(1)}
                      </td>
                      <td className="px-2 py-1.5 text-right text-slate-300">
                        {res?.dt_lm != null ? res.dt_lm.toFixed(2) : "ERR"}
                      </td>
                      <td className="px-2 py-1.5 text-right text-emerald-300">
                        {res?.area != null ? res.area.toFixed(2) : "—"}
                      </td>
                      <td className="px-2 py-1.5 text-right text-slate-300">
                        {res ? `$${res.capital_cost.toFixed(0)}` : "—"}
                      </td>
                      <td className="px-2 py-1.5 text-center">
                        <button
                          onClick={(e) => {
                            e.stopPropagation();
                            onRemoveExchanger(hx.id);
                          }}
                          className="rounded p-1 text-slate-400 hover:bg-rose-500/20 hover:text-rose-400"
                        >
                          <Trash2 className="h-3.5 w-3.5" />
                        </button>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </div>
  );
}
