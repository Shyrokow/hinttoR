import { useState } from "react";
import type { CurvePoint } from "../types/hint";

export interface PlotSeries {
  label: string;
  color: string;
  points: { x: number; y: number }[];
  dashed?: boolean;
}

interface CurvesPlotProps {
  title: string;
  xLabel: string;
  yLabel: string;
  series: PlotSeries[];
  verticalMarker?: { x: number; label: string; color?: string };
  horizontalMarkers?: { y: number; label: string; color?: string }[];
  height?: number;
}

export function CurvesPlot({
  title,
  xLabel,
  yLabel,
  series,
  verticalMarker,
  horizontalMarkers,
  height = 300,
}: CurvesPlotProps) {
  const [hoverIdx, setHoverIdx] = useState<{ sIdx: number; pIdx: number } | null>(null);

  const W = 680;
  const H = height;
  const padL = 64;
  const padR = 24;
  const padT = 26;
  const padB = 42;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;

  const allPts = series.flatMap((s) => s.points);
  if (allPts.length === 0) {
    return (
      <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-6 text-center text-sm text-slate-400">
        {title}: нет данных для построения графика
      </div>
    );
  }

  let minX = Math.min(...allPts.map((p) => p.x));
  let maxX = Math.max(...allPts.map((p) => p.x));
  let minY = Math.min(...allPts.map((p) => p.y));
  let maxY = Math.max(...allPts.map((p) => p.y));

  if (maxX - minX < 1e-6) {
    minX -= 1;
    maxX += 1;
  }
  if (maxY - minY < 1e-6) {
    minY -= 1;
    maxY += 1;
  }
  const marginY = (maxY - minY) * 0.08;
  minY -= marginY;
  maxY += marginY;

  const sx = (x: number) => padL + ((x - minX) / (maxX - minX)) * plotW;
  const sy = (y: number) => padT + plotH - ((y - minY) / (maxY - minY)) * plotH;

  const xTicks = Array.from({ length: 6 }, (_, i) => minX + (i / 5) * (maxX - minX));
  const yTicks = Array.from({ length: 5 }, (_, i) => minY + (i / 4) * (maxY - minY));

  const fmt = (v: number) =>
    Math.abs(v) >= 1000 ? v.toFixed(0) : Math.abs(v) >= 10 ? v.toFixed(1) : v.toFixed(2);

  const activePoint =
    hoverIdx && series[hoverIdx.sIdx]?.points[hoverIdx.pIdx]
      ? {
          series: series[hoverIdx.sIdx],
          point: series[hoverIdx.sIdx].points[hoverIdx.pIdx],
        }
      : null;

  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
      <div className="mb-2 flex flex-wrap items-center justify-between gap-2">
        <h3 className="text-sm font-semibold text-slate-100">{title}</h3>
        <div className="flex flex-wrap items-center gap-3 text-xs">
          {series.map((s) => (
            <span key={s.label} className="flex items-center gap-1.5 text-slate-300">
              <span className="inline-block h-2.5 w-2.5 rounded-full" style={{ background: s.color }} />
              {s.label}
            </span>
          ))}
        </div>
      </div>

      <svg viewBox={`0 0 ${W} ${H}`} className="w-full select-none overflow-visible">
        {/* Grid lines */}
        {yTicks.map((t, i) => {
          const y = sy(t);
          return (
            <g key={`yg-${i}`}>
              <line x1={padL} x2={W - padR} y1={y} y2={y} stroke="#1e293b" strokeWidth={1} />
              <text x={padL - 8} y={y + 4} textAnchor="end" fontSize={10} fill="#94a3b8">
                {fmt(t)}
              </text>
            </g>
          );
        })}
        {xTicks.map((t, i) => {
          const x = sx(t);
          return (
            <g key={`xg-${i}`}>
              <line x1={x} x2={x} y1={padT} y2={H - padB} stroke="#1e293b" strokeWidth={1} />
              <text x={x} y={H - padB + 16} textAnchor="middle" fontSize={10} fill="#94a3b8">
                {fmt(t)}
              </text>
            </g>
          );
        })}

        {/* Axes */}
        <line x1={padL} x2={padL} y1={padT} y2={H - padB} stroke="#475569" strokeWidth={1.2} />
        <line x1={padL} x2={W - padR} y1={H - padB} y2={H - padB} stroke="#475569" strokeWidth={1.2} />

        {/* Axis labels */}
        <text x={padL + plotW / 2} y={H - 6} textAnchor="middle" fontSize={11} fill="#cbd5e1">
          {xLabel}
        </text>
        <text
          x={14}
          y={padT + plotH / 2}
          textAnchor="middle"
          fontSize={11}
          fill="#cbd5e1"
          transform={`rotate(-90 14 ${padT + plotH / 2})`}
        >
          {yLabel}
        </text>

        {/* Horizontal markers (e.g. Pinch T*) */}
        {horizontalMarkers?.map((m, i) => {
          if (m.y < minY || m.y > maxY) return null;
          const y = sy(m.y);
          return (
            <g key={`hm-${i}`}>
              <line
                x1={padL}
                x2={W - padR}
                y1={y}
                y2={y}
                stroke={m.color ?? "#f59e0b"}
                strokeWidth={1.2}
                strokeDasharray="5 4"
              />
              <text x={W - padR - 4} y={y - 4} textAnchor="end" fontSize={10} fill={m.color ?? "#fbbf24"}>
                {m.label}
              </text>
            </g>
          );
        })}

        {/* Vertical marker (e.g. Optimum ΔT_min) */}
        {verticalMarker && verticalMarker.x >= minX && verticalMarker.x <= maxX && (
          <g>
            <line
              x1={sx(verticalMarker.x)}
              x2={sx(verticalMarker.x)}
              y1={padT}
              y2={H - padB}
              stroke={verticalMarker.color ?? "#10b981"}
              strokeWidth={1.5}
              strokeDasharray="5 4"
            />
            <text
              x={sx(verticalMarker.x) + 6}
              y={padT + 12}
              fontSize={10}
              fill={verticalMarker.color ?? "#34d399"}
            >
              {verticalMarker.label}
            </text>
          </g>
        )}

        {/* Curves */}
        {series.map((s, sIdx) => {
          const d = s.points
            .map((p, idx) => `${idx === 0 ? "M" : "L"} ${sx(p.x).toFixed(1)} ${sy(p.y).toFixed(1)}`)
            .join(" ");
          return (
            <g key={s.label}>
              <path
                d={d}
                fill="none"
                stroke={s.color}
                strokeWidth={2.4}
                strokeDasharray={s.dashed ? "6 4" : undefined}
              />
              {s.points.map((p, pIdx) => (
                <circle
                  key={`${sIdx}-${pIdx}`}
                  cx={sx(p.x)}
                  cy={sy(p.y)}
                  r={hoverIdx?.sIdx === sIdx && hoverIdx?.pIdx === pIdx ? 5.5 : 3}
                  fill={s.color}
                  stroke="#0f172a"
                  strokeWidth={1.2}
                  className="cursor-pointer transition-all"
                  onMouseEnter={() => setHoverIdx({ sIdx, pIdx })}
                  onMouseLeave={() => setHoverIdx(null)}
                />
              ))}
            </g>
          );
        })}

        {/* Hover tooltip */}
        {activePoint && (
          <g>
            <rect
              x={Math.min(sx(activePoint.point.x) + 10, W - 185)}
              y={Math.max(sy(activePoint.point.y) - 38, padT)}
              width={175}
              height={32}
              rx={6}
              fill="#0f172a"
              stroke={activePoint.series.color}
              strokeWidth={1}
            />
            <text
              x={Math.min(sx(activePoint.point.x) + 18, W - 177)}
              y={Math.max(sy(activePoint.point.y) - 23, padT + 14)}
              fontSize={10}
              fill="#f8fafc"
              fontWeight={600}
            >
              {activePoint.series.label}
            </text>
            <text
              x={Math.min(sx(activePoint.point.x) + 18, W - 177)}
              y={Math.max(sy(activePoint.point.y) - 11, padT + 26)}
              fontSize={10}
              fill="#94a3b8"
            >
              X: {fmt(activePoint.point.x)} | Y: {fmt(activePoint.point.y)}
            </text>
          </g>
        )}
      </svg>
    </div>
  );
}

export function curveToSeriesPoints(pts: CurvePoint[]): { x: number; y: number }[] {
  return pts.map((p) => ({ x: p.enthalpy, y: p.temperature }));
}
