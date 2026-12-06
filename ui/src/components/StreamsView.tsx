import { useState } from "react";
import { Plus, Trash2, Flame, Snowflake } from "lucide-react";
import {
  type Stream,
  type Utility,
  type WorkspaceDocument,
  streamDeltaH,
  streamKind,
  streamMcp,
  streamSupplyT,
  streamTargetT,
} from "../types/hint";

interface StreamsViewProps {
  document: WorkspaceDocument;
  onUpdateDocument: (doc: WorkspaceDocument) => void;
}

export function StreamsView({ document, onUpdateDocument }: StreamsViewProps) {
  const [newName, setNewName] = useState("");
  const [newTs, setNewTs] = useState("150");
  const [newTt, setNewTt] = useState("50");
  const [newDh, setNewDh] = useState("-200");
  const [newH, setNewH] = useState("2.0");

  const [utilName, setUtilName] = useState("");
  const [utilKind, setUtilKind] = useState<"Hot" | "Cold">("Hot");
  const [utilTs, setUtilTs] = useState("160");
  const [utilTt, setUtilTt] = useState("160");
  const [utilH, setUtilH] = useState("2.0");
  const [utilCost, setUtilCost] = useState("80");

  const streams = document.project.streams;

  const updateStreamField = (
    id: number,
    patch: Partial<{ name: string; ts: number; tt: number; dh: number; h: number }>
  ) => {
    const nextStreams: Stream[] = streams.map((s) => {
      if (s.id !== id) return s;
      const ts = patch.ts ?? streamSupplyT(s);
      const tt = patch.tt ?? streamTargetT(s);
      const dh = patch.dh ?? streamDeltaH(s);
      return {
        ...s,
        name: patch.name ?? s.name,
        h: patch.h ?? s.h,
        is_phase_change: Math.abs(ts - tt) < 1e-6,
        points: [
          { temperature: ts, enthalpy: 0 },
          { temperature: tt, enthalpy: dh },
        ],
      };
    });
    onUpdateDocument({
      ...document,
      project: { ...document.project, streams: nextStreams },
    });
  };

  const addStream = () => {
    const ts = Number(newTs);
    const tt = Number(newTt);
    const dh = Number(newDh);
    const h = Number(newH) || 2.0;
    if (!Number.isFinite(ts) || !Number.isFinite(tt) || !Number.isFinite(dh)) return;
    const nextId = streams.reduce((m, s) => Math.max(m, s.id), 0) + 1;
    const created: Stream = {
      id: nextId,
      name: newName.trim() || `Поток ${nextId}`,
      is_phase_change: Math.abs(ts - tt) < 1e-6,
      h,
      cost: document.project.default_cost_1,
      points: [
        { temperature: ts, enthalpy: 0 },
        { temperature: tt, enthalpy: dh },
      ],
      diagram_rect: { left: 0, top: 0, right: 0, bottom: 0 },
    };
    onUpdateDocument({
      ...document,
      project: { ...document.project, streams: [...streams, created] },
    });
    setNewName("");
  };

  const deleteStream = (id: number) => {
    onUpdateDocument({
      ...document,
      project: { ...document.project, streams: streams.filter((s) => s.id !== id) },
      splits: document.splits.filter((sp) => sp.stream_id !== id),
    });
  };

  const addUtility = () => {
    const ts = Number(utilTs);
    const tt = Number(utilTt);
    const h = Number(utilH) || 2.0;
    const unitCost = Number(utilCost) || 0;
    if (!Number.isFinite(ts) || !Number.isFinite(tt)) return;
    const nextId = document.utilities.reduce((m, u) => Math.max(m, u.id), 0) + 1;
    const created: Utility = {
      id: nextId,
      name: utilName.trim() || (utilKind === "Hot" ? `Пар ${nextId}` : `Вода ${nextId}`),
      kind: utilKind,
      t_supply: ts,
      t_target: tt,
      h,
      unit_cost: unitCost,
      cost: document.project.default_cost_1,
    };
    onUpdateDocument({
      ...document,
      utilities: [...document.utilities, created],
    });
    setUtilName("");
  };

  const deleteUtility = (id: number) => {
    onUpdateDocument({
      ...document,
      utilities: document.utilities.filter((u) => u.id !== id),
    });
  };

  const updateCostModel = (
    patch: Partial<{
      a: number;
      b: number;
      c: number;
      interest_rate: number;
      lifetime_years: number;
      lang_factor: number;
    }>
  ) => {
    const cm = document.cost_model;
    onUpdateDocument({
      ...document,
      cost_model: {
        ...cm,
        interest_rate: patch.interest_rate ?? cm.interest_rate,
        lifetime_years: patch.lifetime_years ?? cm.lifetime_years,
        lang_factor: patch.lang_factor ?? cm.lang_factor,
        exchanger_cost: {
          a: patch.a ?? cm.exchanger_cost.a,
          b: patch.b ?? cm.exchanger_cost.b,
          c: patch.c ?? cm.exchanger_cost.c,
        },
      },
    });
  };

  return (
    <div className="space-y-6">
      {/* Process Streams Table */}
      <section className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
        <div className="mb-3 flex items-center justify-between">
          <div>
            <h2 className="text-base font-semibold text-slate-100">
              Технологические потоки ({streams.length})
            </h2>
            <p className="text-xs text-slate-400">
              Отрицательный ΔH — горячий поток (отдаёт тепло), положительный — холодный. Равные T_in и T_out — фазовый переход.
            </p>
          </div>
        </div>

        <div className="overflow-x-auto">
          <table className="w-full text-left text-xs">
            <thead>
              <tr className="border-b border-slate-800 text-slate-400">
                <th className="px-2 py-2">#</th>
                <th className="px-2 py-2">Тип</th>
                <th className="px-2 py-2">Название</th>
                <th className="px-2 py-2 text-right">T_in (°C)</th>
                <th className="px-2 py-2 text-right">T_out (°C)</th>
                <th className="px-2 py-2 text-right">ΔH (кВт)</th>
                <th className="px-2 py-2 text-right">m·cp (кВт/К)</th>
                <th className="px-2 py-2 text-right">h (кВт/м²·К)</th>
                <th className="px-2 py-2 text-center">Удалить</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-800/70">
              {streams.map((s) => {
                const kind = streamKind(s);
                const mcp = streamMcp(s);
                return (
                  <tr key={s.id} className="hover:bg-slate-800/40">
                    <td className="px-2 py-1.5 font-mono font-semibold text-slate-300">{s.id}</td>
                    <td className="px-2 py-1.5">
                      <span
                        className={`inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px] font-medium ${
                          kind === "Hot"
                            ? "bg-orange-500/15 text-orange-300"
                            : "bg-sky-500/15 text-sky-300"
                        }`}
                      >
                        {kind === "Hot" ? <Flame className="h-3 w-3" /> : <Snowflake className="h-3 w-3" />}
                        {kind === "Hot" ? "Горячий" : "Холодный"}
                        {s.is_phase_change && " (ФП)"}
                      </span>
                    </td>
                    <td className="px-2 py-1.5">
                      <input
                        type="text"
                        value={s.name}
                        onChange={(e) => updateStreamField(s.id, { name: e.target.value })}
                        className="w-56 rounded border border-slate-700/80 bg-slate-950/70 px-2 py-1 text-slate-100 focus:border-sky-500 focus:outline-none"
                      />
                    </td>
                    <td className="px-2 py-1.5 text-right">
                      <input
                        type="number"
                        step="0.1"
                        value={streamSupplyT(s)}
                        onChange={(e) => updateStreamField(s.id, { ts: Number(e.target.value) })}
                        className="w-20 rounded border border-slate-700/80 bg-slate-950/70 px-2 py-1 text-right font-mono text-slate-100"
                      />
                    </td>
                    <td className="px-2 py-1.5 text-right">
                      <input
                        type="number"
                        step="0.1"
                        value={streamTargetT(s)}
                        onChange={(e) => updateStreamField(s.id, { tt: Number(e.target.value) })}
                        className="w-20 rounded border border-slate-700/80 bg-slate-950/70 px-2 py-1 text-right font-mono text-slate-100"
                      />
                    </td>
                    <td className="px-2 py-1.5 text-right">
                      <input
                        type="number"
                        step="0.1"
                        value={streamDeltaH(s)}
                        onChange={(e) => updateStreamField(s.id, { dh: Number(e.target.value) })}
                        className="w-24 rounded border border-slate-700/80 bg-slate-950/70 px-2 py-1 text-right font-mono text-slate-100"
                      />
                    </td>
                    <td className="px-2 py-1.5 text-right font-mono text-slate-300">
                      {mcp !== null ? mcp.toFixed(3) : "—"}
                    </td>
                    <td className="px-2 py-1.5 text-right">
                      <input
                        type="number"
                        step="0.1"
                        value={s.h}
                        onChange={(e) => updateStreamField(s.id, { h: Number(e.target.value) })}
                        className="w-16 rounded border border-slate-700/80 bg-slate-950/70 px-2 py-1 text-right font-mono text-slate-100"
                      />
                    </td>
                    <td className="px-2 py-1.5 text-center">
                      <button
                        onClick={() => deleteStream(s.id)}
                        className="rounded p-1 text-slate-400 hover:bg-rose-500/20 hover:text-rose-400"
                        title="Удалить поток"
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

        {/* Add stream row */}
        <div className="mt-4 flex flex-wrap items-end gap-2 border-t border-slate-800 pt-3 text-xs">
          <label className="flex flex-col gap-1">
            <span className="text-slate-400">Название</span>
            <input
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
              placeholder="Новый поток..."
              className="w-44 rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-slate-100"
            />
          </label>
          <label className="flex flex-col gap-1">
            <span className="text-slate-400">T_in</span>
            <input
              type="number"
              value={newTs}
              onChange={(e) => setNewTs(e.target.value)}
              className="w-20 rounded border border-slate-700 bg-slate-950 px-2 py-1.5 font-mono text-slate-100"
            />
          </label>
          <label className="flex flex-col gap-1">
            <span className="text-slate-400">T_out</span>
            <input
              type="number"
              value={newTt}
              onChange={(e) => setNewTt(e.target.value)}
              className="w-20 rounded border border-slate-700 bg-slate-950 px-2 py-1.5 font-mono text-slate-100"
            />
          </label>
          <label className="flex flex-col gap-1">
            <span className="text-slate-400">ΔH (кВт)</span>
            <input
              type="number"
              value={newDh}
              onChange={(e) => setNewDh(e.target.value)}
              className="w-24 rounded border border-slate-700 bg-slate-950 px-2 py-1.5 font-mono text-slate-100"
            />
          </label>
          <label className="flex flex-col gap-1">
            <span className="text-slate-400">h</span>
            <input
              type="number"
              step="0.1"
              value={newH}
              onChange={(e) => setNewH(e.target.value)}
              className="w-16 rounded border border-slate-700 bg-slate-950 px-2 py-1.5 font-mono text-slate-100"
            />
          </label>
          <button
            onClick={addStream}
            className="inline-flex items-center gap-1.5 rounded-lg bg-sky-600 px-3 py-1.5 font-medium text-white hover:bg-sky-500"
          >
            <Plus className="h-4 w-4" /> Добавить поток
          </button>
        </div>
      </section>

      {/* Utilities & Economic Cost Model */}
      <div className="grid gap-6 lg:grid-cols-2">
        <section className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
          <h3 className="mb-3 text-sm font-semibold text-slate-100">
            Утилиты ({document.utilities.length})
          </h3>
          <div className="space-y-2 text-xs">
            {document.utilities.map((u) => (
              <div
                key={u.id}
                className="flex items-center justify-between rounded-lg border border-slate-800 bg-slate-950/60 px-3 py-2"
              >
                <div>
                  <span
                    className={`mr-2 rounded px-1.5 py-0.5 text-[10px] font-semibold ${
                      u.kind === "Hot"
                        ? "bg-rose-500/20 text-rose-300"
                        : "bg-sky-500/20 text-sky-300"
                    }`}
                  >
                    {u.kind === "Hot" ? "HU" : "CU"}
                  </span>
                  <span className="font-medium text-slate-100">{u.name}</span>
                  <span className="ml-2 font-mono text-slate-400">
                    {u.t_supply}° → {u.t_target}° | h={u.h} | ${u.unit_cost}/кВт·год
                  </span>
                </div>
                <button
                  onClick={() => deleteUtility(u.id)}
                  className="rounded p-1 text-slate-400 hover:bg-rose-500/20 hover:text-rose-400"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </button>
              </div>
            ))}
          </div>

          <div className="mt-3 flex flex-wrap items-end gap-2 border-t border-slate-800 pt-3 text-xs">
            <select
              value={utilKind}
              onChange={(e) => setUtilKind(e.target.value as "Hot" | "Cold")}
              className="rounded border border-slate-700 bg-slate-950 px-2 py-1.5 text-slate-100"
            >
              <option value="Hot">Горячая (HU)</option>
              <option value="Cold">Холодная (CU)</option>
            </select>
            <input
              value={utilName}
              onChange={(e) => setUtilName(e.target.value)}
              placeholder="Название..."
              className="w-32 rounded border border-slate-700 bg-slate-950 px-2 py-1.5 text-slate-100"
            />
            <input
              type="number"
              value={utilTs}
              onChange={(e) => setUtilTs(e.target.value)}
              placeholder="T_in"
              className="w-16 rounded border border-slate-700 bg-slate-950 px-2 py-1.5 font-mono text-slate-100"
            />
            <input
              type="number"
              value={utilTt}
              onChange={(e) => setUtilTt(e.target.value)}
              placeholder="T_out"
              className="w-16 rounded border border-slate-700 bg-slate-950 px-2 py-1.5 font-mono text-slate-100"
            />
            <input
              type="number"
              value={utilH}
              onChange={(e) => setUtilH(e.target.value)}
              placeholder="h"
              className="w-14 rounded border border-slate-700 bg-slate-950 px-2 py-1.5 font-mono text-slate-100"
            />
            <input
              type="number"
              value={utilCost}
              onChange={(e) => setUtilCost(e.target.value)}
              placeholder="$/кВт"
              className="w-16 rounded border border-slate-700 bg-slate-950 px-2 py-1.5 font-mono text-slate-100"
            />
            <button
              onClick={addUtility}
              className="inline-flex items-center gap-1 rounded-lg bg-emerald-600 px-2.5 py-1.5 font-medium text-white hover:bg-emerald-500"
            >
              <Plus className="h-3.5 w-3.5" /> Добавить
            </button>
          </div>
        </section>

        <section className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
          <h3 className="mb-3 text-sm font-semibold text-slate-100">
            Экономическая модель (CAPEX = Lang · (a + b · A^c))
          </h3>
          <div className="grid grid-cols-3 gap-3 text-xs">
            <label className="flex flex-col gap-1">
              <span className="text-slate-400">a ($)</span>
              <input
                type="number"
                value={document.cost_model.exchanger_cost.a}
                onChange={(e) => updateCostModel({ a: Number(e.target.value) })}
                className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100"
              />
            </label>
            <label className="flex flex-col gap-1">
              <span className="text-slate-400">b ($/м²^c)</span>
              <input
                type="number"
                value={document.cost_model.exchanger_cost.b}
                onChange={(e) => updateCostModel({ b: Number(e.target.value) })}
                className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100"
              />
            </label>
            <label className="flex flex-col gap-1">
              <span className="text-slate-400">c (степень)</span>
              <input
                type="number"
                step="0.05"
                value={document.cost_model.exchanger_cost.c}
                onChange={(e) => updateCostModel({ c: Number(e.target.value) })}
                className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100"
              />
            </label>
            <label className="flex flex-col gap-1">
              <span className="text-slate-400">Ставка i (доля)</span>
              <input
                type="number"
                step="0.01"
                value={document.cost_model.interest_rate}
                onChange={(e) => updateCostModel({ interest_rate: Number(e.target.value) })}
                className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100"
              />
            </label>
            <label className="flex flex-col gap-1">
              <span className="text-slate-400">Срок (лет)</span>
              <input
                type="number"
                step="1"
                value={document.cost_model.lifetime_years}
                onChange={(e) => updateCostModel({ lifetime_years: Number(e.target.value) })}
                className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100"
              />
            </label>
            <label className="flex flex-col gap-1">
              <span className="text-slate-400">Lang Factor</span>
              <input
                type="number"
                step="0.1"
                value={document.cost_model.lang_factor}
                onChange={(e) => updateCostModel({ lang_factor: Number(e.target.value) })}
                className="rounded border border-slate-700 bg-slate-950 px-2.5 py-1.5 font-mono text-slate-100"
              />
            </label>
          </div>
        </section>
      </div>
    </div>
  );
}
