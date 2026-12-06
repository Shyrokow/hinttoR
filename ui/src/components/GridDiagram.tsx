import { useState } from "react";
import {
  type ExchangerResult,
  type HeatExchanger,
  type Stream,
  type StreamNetworkStatus,
  streamDeltaH,
  streamKind,
  streamMcp,
  streamSupplyT,
  streamTargetT,
} from "../types/hint";

interface GridDiagramProps {
  streams: Stream[];
  streamStatuses: StreamNetworkStatus[];
  exchangers: HeatExchanger[];
  exchangerResults: ExchangerResult[];
  tPinchHot: number | null;
  tPinchCold: number | null;
  selectedExchangerId: number | null;
  onSelectExchanger: (id: number | null) => void;
}

export function GridDiagram({
  streams,
  streamStatuses,
  exchangers,
  exchangerResults,
  tPinchHot,
  tPinchCold,
  selectedExchangerId,
  onSelectExchanger,
}: GridDiagramProps) {
  const [hoveredHx, setHoveredHx] = useState<number | null>(null);

  // Separate Hot streams (top, left-to-right →) and Cold streams (bottom, right-to-left ←),
  // faithfully matching HINT 2.2's Grid Diagram layout!
  const hotStreams = streams.filter((s) => streamKind(s) === "Hot");
  const coldStreams = streams.filter((s) => streamKind(s) === "Cold");
  const orderedStreams = [...hotStreams, ...coldStreams];

  const W = 980;
  const rowH = 44;
  const topPad = 44;
  const bottomPad = 38;
  const H = Math.max(260, topPad + orderedStreams.length * rowH + bottomPad);

  const leftDutyX = 82;
  const xMin = 128;
  const xMax = 830;
  const xPinch = (xMin + xMax) / 2; // Pinch dashed vertical line right at center!
  const rightMcpX = 918;

  const statusById = new Map(streamStatuses.map((s) => [s.stream_id, s]));
  const resultById = new Map(exchangerResults.map((r) => [r.exchanger_id, r]));

  // Map a stream's horizontal span relative to the Pinch line (just like HINT 2.2!)
  const getStreamSpan = (s: Stream): { x1: number; x2: number } => {
    const isHot = streamKind(s) === "Hot";
    const tSup = streamSupplyT(s);
    const tTgt = streamTargetT(s);
    const tHigh = Math.max(tSup, tTgt);
    const tLow = Math.min(tSup, tTgt);
    const tp = isHot ? tPinchHot : tPinchCold;

    if (tp === null) {
      return { x1: xMin + 12, x2: xMax - 12 };
    }

    const eps = 1e-4;
    const margin = 16;
    const aboveLeft = xMin + margin;
    const aboveRight = xPinch - 26;
    const belowLeft = xPinch + 26;
    const belowRight = xMax - margin;

    if (s.is_phase_change) {
      if (isHot) {
        return tHigh > tp + eps
          ? { x1: aboveLeft, x2: aboveRight - 40 }
          : { x1: belowLeft + 30, x2: belowRight };
      } else {
        return tLow >= tp - eps
          ? { x1: aboveLeft, x2: aboveRight }
          : { x1: belowLeft, x2: belowRight };
      }
    }

    const startsAbove = tHigh > tp + eps;
    const endsBelow = tLow < tp - eps;

    if (startsAbove && endsBelow) {
      return { x1: aboveLeft, x2: belowRight };
    }
    if (startsAbove) {
      return { x1: aboveLeft, x2: Math.abs(tLow - tp) < eps ? xPinch : aboveRight };
    }
    return { x1: Math.abs(tHigh - tp) < eps ? xPinch : belowLeft, x2: belowRight };
  };

  const rowYByStreamId = new Map<number, number>();
  const spanByStreamId = new Map<number, { x1: number; x2: number }>();
  orderedStreams.forEach((s, idx) => {
    rowYByStreamId.set(s.id, topPad + idx * rowH + rowH / 2);
    spanByStreamId.set(s.id, getStreamSpan(s));
  });

  // Compute clean horizontal X position for each exchanger based on its temperature relative to pinch
  const hxPositions = exchangers.map((hx, idx) => {
    const res = resultById.get(hx.id);
    const kind = res?.kind ?? "Recuperative";

    const hotSid = "ProcessStream" in hx.hot ? hx.hot.ProcessStream.stream_id : null;
    const coldSid = "ProcessStream" in hx.cold ? hx.cold.ProcessStream.stream_id : null;

    const avgHot = 0.5 * (hx.t_hot_in + hx.t_hot_out);
    const avgCold = 0.5 * (hx.t_cold_in + hx.t_cold_out);

    let abovePinch = true;
    if (tPinchHot !== null && tPinchCold !== null) {
      if (kind === "Cooler") abovePinch = avgHot > tPinchHot;
      else if (kind === "Heater") abovePinch = avgCold >= tPinchCold - 1e-4;
      else abovePinch = avgHot > tPinchHot && avgCold >= tPinchCold - 1e-4;
    }

    // Spread exchangers neatly across the above-pinch or below-pinch region so they never overlap
    const slotSpacing = 54;
    const slotOffset = ((idx % 5) + 0.7) * slotSpacing;
    let x = abovePinch ? xPinch - 48 - slotOffset : xPinch + 48 + slotOffset;

    if (hotSid !== null && spanByStreamId.has(hotSid)) {
      const sp = spanByStreamId.get(hotSid)!;
      x = Math.max(sp.x1 + 26, Math.min(sp.x2 - 26, x));
    }
    if (coldSid !== null && spanByStreamId.has(coldSid)) {
      const sp = spanByStreamId.get(coldSid)!;
      x = Math.max(sp.x1 + 26, Math.min(sp.x2 - 26, x));
    }

    return {
      hx,
      res,
      kind,
      x,
      yHot: hotSid !== null ? rowYByStreamId.get(hotSid) ?? null : null,
      yCold: coldSid !== null ? rowYByStreamId.get(coldSid) ?? null : null,
    };
  });

  const activeHxInfo = hxPositions.find((p) => p.hx.id === (hoveredHx ?? selectedExchangerId));

  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/75 p-4">
      <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
        <div>
          <h3 className="text-sm font-semibold text-slate-100">
            Grid Diagram (Потоковая сетка теплообменников)
          </h3>
          <p className="text-xs text-slate-400">
            Горячие потоки сверху (→), холодные снизу (←). Пунктир — линия пинча.
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-3 text-xs text-slate-300">
          <span className="flex items-center gap-1.5">
            <span className="inline-block h-3 w-3 rounded-full bg-violet-500" /> Рекуперативный
          </span>
          <span className="flex items-center gap-1.5">
            <span className="inline-block h-3 w-3 rounded-full bg-rose-500" /> Нагреватель (HU)
          </span>
          <span className="flex items-center gap-1.5">
            <span className="inline-block h-3 w-3 rounded-full bg-sky-500" /> Холодильник (CU)
          </span>
          <span className="flex items-center gap-1.5">
            <span className="inline-block h-3 w-3 rounded-full border-2 border-amber-400 bg-transparent" /> Нарушение пинча / ΔT
          </span>
        </div>
      </div>

      <div className="overflow-x-auto">
        <svg viewBox={`0 0 ${W} ${H}`} className="min-w-[820px] w-full select-none">
          {/* Column headers */}
          <text x={leftDutyX} y={20} textAnchor="end" fontSize={11} fontWeight={600} fill="#94a3b8">
            ΔH [кВт]
          </text>
          <text x={rightMcpX} y={20} textAnchor="middle" fontSize={11} fontWeight={600} fill="#94a3b8">
            m·cp [кВт/К]
          </text>

          {/* Above / Below pinch shading */}
          {tPinchHot !== null && tPinchCold !== null && (
            <g>
              <rect
                x={xMin}
                y={topPad - 12}
                width={xPinch - xMin}
                height={H - topPad - bottomPad + 24}
                fill="rgba(249, 115, 22, 0.04)"
                rx={6}
              />
              <rect
                x={xPinch}
                y={topPad - 12}
                width={xMax - xPinch}
                height={H - topPad - bottomPad + 24}
                fill="rgba(14, 165, 233, 0.04)"
                rx={6}
              />
              <line
                x1={xPinch}
                x2={xPinch}
                y1={28}
                y2={H - 18}
                stroke="#f59e0b"
                strokeWidth={1.6}
                strokeDasharray="6 5"
              />
              <text x={xPinch - 8} y={24} textAnchor="end" fontSize={12} fontWeight={700} fill="#fb923c">
                {tPinchHot.toFixed(1)}°
              </text>
              <text x={xPinch + 8} y={24} textAnchor="start" fontSize={12} fontWeight={700} fill="#38bdf8">
                {tPinchCold.toFixed(1)}°
              </text>
              <text x={xPinch - 8} y={H - 8} textAnchor="end" fontSize={11} fill="#fb923c">
                Выше пинча ({tPinchHot.toFixed(1)})
              </text>
              <text x={xPinch + 8} y={H - 8} textAnchor="start" fontSize={11} fill="#38bdf8">
                Ниже пинча ({tPinchCold.toFixed(1)})
              </text>
            </g>
          )}

          {/* Streams */}
          {orderedStreams.map((s) => {
            const isHot = streamKind(s) === "Hot";
            const y = rowYByStreamId.get(s.id)!;
            const { x1, x2 } = spanByStreamId.get(s.id)!;
            const dh = streamDeltaH(s);
            const mcp = streamMcp(s);
            const tSup = streamSupplyT(s);
            const tTgt = streamTargetT(s);
            const st = statusById.get(s.id);
            const strokeColor = isHot ? "#f97316" : "#38bdf8";
            const isComplete = st?.is_complete ?? false;

            return (
              <g key={s.id}>
                {/* ΔH column on far left */}
                <text x={leftDutyX} y={y + 4} textAnchor="end" fontSize={11} fill={isHot ? "#fdba74" : "#7dd3fc"}>
                  {dh.toFixed(1)}
                </text>

                {/* Stream line */}
                <line
                  x1={x1}
                  x2={x2}
                  y1={y}
                  y2={y}
                  stroke={strokeColor}
                  strokeWidth={isComplete ? 2.6 : 2}
                  strokeOpacity={isComplete ? 1 : 0.78}
                />

                {/* Arrowhead */}
                {isHot ? (
                  <polygon points={`${x2},${y} ${x2 - 9},${y - 4.5} ${x2 - 9},${y + 4.5}`} fill={strokeColor} />
                ) : (
                  <polygon points={`${x1},${y} ${x1 + 9},${y - 4.5} ${x1 + 9},${y + 4.5}`} fill={strokeColor} />
                )}

                {/* Boxed stream number (left for Hot, right for Cold — exact HINT convention!) */}
                <g transform={`translate(${isHot ? x1 - 24 : x2 + 4}, ${y - 11})`}>
                  <rect
                    width={22}
                    height={22}
                    rx={4}
                    fill={isComplete ? "#064e3b" : "#0f172a"}
                    stroke={isComplete ? "#10b981" : strokeColor}
                    strokeWidth={1.4}
                  />
                  <text x={11} y={15} textAnchor="middle" fontSize={11} fontWeight={700} fill="#f8fafc">
                    {s.id}
                  </text>
                </g>

                {/* Stream temperatures + short name */}
                <text x={x1 + 6} y={y - 7} fontSize={10} fill="#e2e8f0">
                  {isHot ? tSup.toFixed(1) : tTgt.toFixed(1)}°
                </text>
                <text x={x2 - 8} y={y - 7} textAnchor="end" fontSize={10} fill="#e2e8f0">
                  {isHot ? tTgt.toFixed(1) : tSup.toFixed(1)}°
                </text>
                {s.name && (
                  <text
                    x={(x1 + x2) / 2}
                    y={y + 14}
                    textAnchor="middle"
                    fontSize={9.5}
                    fill="#64748b"
                  >
                    {s.name.length > 34 ? `${s.name.slice(0, 34)}…` : s.name}
                  </text>
                )}

                {/* m·cp column on far right */}
                <text x={rightMcpX} y={y + 4} textAnchor="middle" fontSize={11} fill="#cbd5e1">
                  {mcp !== null ? mcp.toFixed(3) : "—"}
                </text>
              </g>
            );
          })}

          {/* Heat Exchangers */}
          {hxPositions.map(({ hx, res, kind, x, yHot, yCold }) => {
            const hasWarning = (res?.issues.length ?? 0) > 0;
            const hasError = res?.issues.some((i) => i.severity === "Error") ?? false;
            const isSelected = selectedExchangerId === hx.id;
            const strokeRing = hasError
              ? "#ef4444"
              : hasWarning
              ? "#f59e0b"
              : isSelected
              ? "#ffffff"
              : "#0f172a";

            if (kind === "Recuperative" && yHot !== null && yCold !== null) {
              return (
                <g
                  key={hx.id}
                  className="cursor-pointer"
                  onClick={() => onSelectExchanger(isSelected ? null : hx.id)}
                  onMouseEnter={() => setHoveredHx(hx.id)}
                  onMouseLeave={() => setHoveredHx(null)}
                >
                  <line
                    x1={x}
                    x2={x}
                    y1={yHot}
                    y2={yCold}
                    stroke={hasError ? "#ef4444" : hasWarning ? "#f59e0b" : "#a855f7"}
                    strokeWidth={isSelected ? 3 : 2.2}
                  />
                  <circle cx={x} cy={yHot} r={10} fill="#8b5cf6" stroke={strokeRing} strokeWidth={2} />
                  <circle cx={x} cy={yCold} r={10} fill="#8b5cf6" stroke={strokeRing} strokeWidth={2} />
                  <text x={x} y={yHot + 3.5} textAnchor="middle" fontSize={9.5} fontWeight={700} fill="#fff">
                    {hx.id}
                  </text>
                  <text x={x} y={yCold + 3.5} textAnchor="middle" fontSize={9.5} fontWeight={700} fill="#fff">
                    {hx.id}
                  </text>
                  <text x={x + 13} y={(yHot + yCold) / 2 + 3} fontSize={9.5} fontWeight={600} fill="#d8b4fe">
                    {hx.duty.toFixed(0)} кВт
                  </text>
                </g>
              );
            }

            if (kind === "Heater" && yCold !== null) {
              return (
                <g
                  key={hx.id}
                  className="cursor-pointer"
                  onClick={() => onSelectExchanger(isSelected ? null : hx.id)}
                  onMouseEnter={() => setHoveredHx(hx.id)}
                  onMouseLeave={() => setHoveredHx(null)}
                >
                  <circle cx={x} cy={yCold} r={12} fill="#e11d48" stroke={strokeRing} strokeWidth={2} />
                  <text x={x} y={yCold + 4} textAnchor="middle" fontSize={10.5} fontWeight={700} fill="#fff">
                    H
                  </text>
                  <text x={x} y={yCold - 15} textAnchor="middle" fontSize={9} fill="#fda4af">
                    {hx.duty.toFixed(0)}
                  </text>
                </g>
              );
            }

            if (kind === "Cooler" && yHot !== null) {
              return (
                <g
                  key={hx.id}
                  className="cursor-pointer"
                  onClick={() => onSelectExchanger(isSelected ? null : hx.id)}
                  onMouseEnter={() => setHoveredHx(hx.id)}
                  onMouseLeave={() => setHoveredHx(null)}
                >
                  <circle cx={x} cy={yHot} r={12} fill="#0284c7" stroke={strokeRing} strokeWidth={2} />
                  <text x={x} y={yHot + 4} textAnchor="middle" fontSize={10.5} fontWeight={700} fill="#fff">
                    C
                  </text>
                  <text x={x} y={yHot - 15} textAnchor="middle" fontSize={9} fill="#7dd3fc">
                    {hx.duty.toFixed(0)}
                  </text>
                </g>
              );
            }

            return null;
          })}
        </svg>
      </div>

      {/* Selected / Hovered Exchanger Inspector Strip */}
      {activeHxInfo && (
        <div className="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-lg border border-slate-700/80 bg-slate-950/70 px-3 py-2 text-xs">
          <div className="flex flex-wrap items-center gap-3">
            <span className="font-semibold text-slate-100">
              #{activeHxInfo.hx.id} {activeHxInfo.hx.name} ({activeHxInfo.kind})
            </span>
            <span className="text-slate-300">
              Q = <b>{activeHxInfo.hx.duty.toFixed(2)} кВт</b>
            </span>
            <span className="text-orange-300">
              Hot: {activeHxInfo.hx.t_hot_in.toFixed(1)} → {activeHxInfo.hx.t_hot_out.toFixed(1)}°
            </span>
            <span className="text-sky-300">
              Cold: {activeHxInfo.hx.t_cold_in.toFixed(1)} → {activeHxInfo.hx.t_cold_out.toFixed(1)}°
            </span>
            {activeHxInfo.res?.area != null && (
              <span className="text-emerald-300">
                A = <b>{activeHxInfo.res.area.toFixed(2)} м²</b> (ΔT_LM ={" "}
                {activeHxInfo.res.dt_lm?.toFixed(2)} K)
              </span>
            )}
          </div>
          {activeHxInfo.res && activeHxInfo.res.issues.length > 0 && (
            <span className="font-medium text-amber-400">
              ⚠ {activeHxInfo.res.issues[0].message}
            </span>
          )}
        </div>
      )}
    </div>
  );
}
