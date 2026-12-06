//! Area Target (Bath Formula), Minimum Number of Units (`N_min`),
//! Cost Target (CAPEX / OPEX / TAC), and `ΔT_min` sweep & optimization.

use serde::{Deserialize, Serialize};

use crate::model::{CostCorrelation, Stream, StreamKind};
use crate::pinch::{analyze_pinch, PinchResult};

const EPS: f64 = 1e-7;

/// Utility specification used for balanced composite curves and operating cost.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct UtilitySpec {
    pub t_supply: f64,
    pub t_target: f64,
    /// Film heat-transfer coefficient `h` (kW / (m²·K)).
    pub h: f64,
    /// Unit operating cost ($ / (kW·yr)).
    pub unit_cost: f64,
}

/// Economic parameters for Cost Targeting.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CostModel {
    /// Heat exchanger capital cost correlation `Cost = a + b * Area^c`.
    pub exchanger_cost: CostCorrelation,
    /// Annual interest rate (fraction, e.g. `0.10` for 10%).
    pub interest_rate: f64,
    /// Plant lifetime (years, e.g. `5.0`).
    pub lifetime_years: f64,
    /// Optional Lang / installation factor multiplier applied to capital cost (default `1.0`).
    pub lang_factor: f64,
    /// Hot utility specification (temperature must be >= max cold T + ΔT_min for valid utility area).
    pub hot_utility: Option<UtilitySpec>,
    /// Cold utility specification (temperature must be <= min hot T - ΔT_min for valid utility area).
    pub cold_utility: Option<UtilitySpec>,
}

impl Default for CostModel {
    fn default() -> Self {
        Self {
            exchanger_cost: CostCorrelation::default(),
            interest_rate: 0.10,
            lifetime_years: 5.0,
            lang_factor: 1.0,
            hot_utility: None,
            cold_utility: None,
        }
    }
}

impl CostModel {
    /// Capital Recovery / Annualization Factor: `AF = i*(1+i)^n / ((1+i)^n - 1)`.
    pub fn annualization_factor(&self) -> f64 {
        if self.lifetime_years <= EPS {
            return 1.0;
        }
        if self.interest_rate.abs() < EPS {
            return 1.0 / self.lifetime_years;
        }
        let f = (1.0 + self.interest_rate).powf(self.lifetime_years);
        self.interest_rate * f / (f - 1.0)
    }

    /// Computes equipment capital cost for `n_units` exchangers sharing `total_area` equally:
    /// `CAPEX = lang_factor * n_units * (a + b * (total_area / n_units)^c)`.
    pub fn capital_cost(&self, total_area: f64, n_units: usize) -> f64 {
        if n_units == 0 || total_area <= EPS {
            return 0.0;
        }
        let n = n_units as f64;
        let area_per_unit = total_area / n;
        let unit_cost =
            self.exchanger_cost.a + self.exchanger_cost.b * area_per_unit.powf(self.exchanger_cost.c);
        self.lang_factor * n * unit_cost
    }
}

/// Minimum number of heat exchanger units (`N_min`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitTargets {
    pub hot_streams_above: usize,
    pub cold_streams_above: usize,
    pub hot_streams_below: usize,
    pub cold_streams_below: usize,
    /// `N_min` above the pinch (including hot utility if `Q_H,min > 0`).
    pub n_min_above: usize,
    /// `N_min` below the pinch (including cold utility if `Q_C,min > 0`).
    pub n_min_below: usize,
    /// Total MER minimum units (`N_min,above + N_min,below`).
    pub n_min_mer: usize,
    /// Overall minimum units without pinch decomposition (`N_streams + N_utils - 1`).
    pub n_min_overall: usize,
}

/// A single vertical enthalpy interval contribution to the Bath Formula Area Target.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AreaInterval {
    pub h_low: f64,
    pub h_high: f64,
    pub t_hot_low: f64,
    pub t_hot_high: f64,
    pub t_cold_low: f64,
    pub t_cold_high: f64,
    pub dt_lm: f64,
    pub area: f64,
}

/// Complete Area Target result (Bath Formula).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AreaTargetResult {
    /// Total minimum heat transfer area (`m²`).
    pub total_area: f64,
    /// Whether utilities were included in the balanced composite curves.
    pub includes_utilities: bool,
    /// Per-enthalpy-interval breakdown.
    pub intervals: Vec<AreaInterval>,
}

/// Combined Energy, Unit, Area, and Cost targets at a single `ΔT_min`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TargetSummary {
    pub dt_min: f64,
    pub q_hot_min: f64,
    pub q_cold_min: f64,
    pub t_pinch_hot: Option<f64>,
    pub t_pinch_cold: Option<f64>,
    pub units: UnitTargets,
    pub area_min: f64,
    /// Annual operating cost ($/yr).
    pub operating_cost: f64,
    /// Total installed capital cost ($).
    pub capital_cost_total: f64,
    /// Annualized capital cost ($/yr).
    pub capital_cost_annual: f64,
    /// Total annualized cost `OPEX + AF * CAPEX` ($/yr).
    pub total_annual_cost: f64,
}

/// Log-mean temperature difference with exact handling of `ΔT_1 ≈ ΔT_2`.
pub fn lmtd(dt1: f64, dt2: f64) -> Option<f64> {
    if dt1 <= EPS || dt2 <= EPS {
        return None;
    }
    if (dt1 - dt2).abs() < 1e-6 * dt1.max(dt2) {
        Some(0.5 * (dt1 + dt2))
    } else {
        Some((dt1 - dt2) / (dt1 / dt2).ln())
    }
}

/// Internal segment on one side (Hot or Cold) carrying its film heat transfer coefficient `h`.
#[derive(Debug, Clone, Copy)]
struct ThermalPiece {
    t_low: f64,
    t_high: f64,
    duty: f64,
    h: f64,
}

impl ThermalPiece {
    fn is_isothermal(&self) -> bool {
        (self.t_high - self.t_low).abs() < EPS
    }

    fn cp(&self) -> f64 {
        let dt = self.t_high - self.t_low;
        if dt.abs() < EPS {
            0.0
        } else {
            self.duty / dt
        }
    }
}

/// One piecewise-linear enthalpy span `[h_low, h_high]` of a composite curve,
/// together with the weighted inverse film conductance `Σ(q_i / h_i)` per unit enthalpy.
#[derive(Debug, Clone, Copy)]
struct CompositeSpan {
    h_low: f64,
    h_high: f64,
    t_low: f64,
    t_high: f64,
    /// `Σ(q_i / h_i)` over the entire span `[h_low, h_high]`.
    sum_q_over_h: f64,
}

impl CompositeSpan {
    fn temp_at(&self, h: f64) -> f64 {
        let dh = self.h_high - self.h_low;
        if dh.abs() < EPS {
            self.t_low
        } else {
            let frac = ((h - self.h_low) / dh).clamp(0.0, 1.0);
            self.t_low + frac * (self.t_high - self.t_low)
        }
    }

    /// Fraction of `sum_q_over_h` corresponding to sub-interval `[ha, hb]`.
    fn sub_q_over_h(&self, ha: f64, hb: f64) -> f64 {
        let dh = self.h_high - self.h_low;
        if dh.abs() < EPS {
            0.0
        } else {
            self.sum_q_over_h * ((hb - ha) / dh)
        }
    }
}

fn collect_pieces(streams: &[Stream], kind: StreamKind) -> Vec<ThermalPiece> {
    let mut out = Vec::new();
    for s in streams {
        let h_coeff = if s.h > EPS { s.h } else { 1.0 };
        for pair in s.points.windows(2) {
            let dh = pair[1].enthalpy - pair[0].enthalpy;
            let duty = dh.abs();
            if duty < EPS {
                continue;
            }
            let seg_kind = if dh < 0.0 {
                StreamKind::Hot
            } else {
                StreamKind::Cold
            };
            if seg_kind != kind {
                continue;
            }
            let (t_high, t_low) = if pair[0].temperature >= pair[1].temperature {
                (pair[0].temperature, pair[1].temperature)
            } else {
                (pair[1].temperature, pair[0].temperature)
            };
            out.push(ThermalPiece {
                t_low,
                t_high,
                duty,
                h: h_coeff,
            });
        }
    }
    out
}

fn build_composite_spans(pieces: &[ThermalPiece], h_start: f64) -> Vec<CompositeSpan> {
    if pieces.is_empty() {
        return Vec::new();
    }
    let mut temps = Vec::with_capacity(pieces.len() * 2);
    for p in pieces {
        temps.push(p.t_low);
        temps.push(p.t_high);
    }
    temps.sort_by(|a, b| a.total_cmp(b));
    let mut unique_t: Vec<f64> = Vec::with_capacity(temps.len());
    for t in temps {
        if unique_t.last().is_none_or(|&last| (t - last).abs() >= EPS) {
            unique_t.push(t);
        }
    }

    let mut spans = Vec::new();
    let mut h = h_start;

    for (i, &t) in unique_t.iter().enumerate() {
        // 1. Isothermal pieces located right at temperature `t`.
        let mut iso_q = 0.0;
        let mut iso_q_over_h = 0.0;
        for p in pieces {
            if p.is_isothermal() && (p.t_low - t).abs() < EPS {
                iso_q += p.duty;
                iso_q_over_h += p.duty / p.h;
            }
        }
        if iso_q > EPS {
            spans.push(CompositeSpan {
                h_low: h,
                h_high: h + iso_q,
                t_low: t,
                t_high: t,
                sum_q_over_h: iso_q_over_h,
            });
            h += iso_q;
        }

        // 2. Sensible interval `[t, t_next]`.
        if let Some(&t_next) = unique_t.get(i + 1) {
            let dt = t_next - t;
            let mut interval_q = 0.0;
            let mut interval_q_over_h = 0.0;
            for p in pieces {
                if !p.is_isothermal() && p.t_low <= t + EPS && p.t_high >= t_next - EPS {
                    let q_i = p.cp() * dt;
                    interval_q += q_i;
                    interval_q_over_h += q_i / p.h;
                }
            }
            if interval_q > EPS {
                spans.push(CompositeSpan {
                    h_low: h,
                    h_high: h + interval_q,
                    t_low: t,
                    t_high: t_next,
                    sum_q_over_h: interval_q_over_h,
                });
                h += interval_q;
            }
        }
    }

    spans
}

fn span_at(spans: &[CompositeSpan], h_mid: f64) -> Option<&CompositeSpan> {
    spans
        .iter()
        .find(|s| h_mid >= s.h_low - EPS && h_mid <= s.h_high + EPS)
}

/// Computes minimum number of heat exchanger units (`N_min`) above pinch, below pinch, MER, and overall.
pub fn compute_unit_targets(streams: &[Stream], pinch: &PinchResult) -> UnitTargets {
    let active_streams: Vec<&Stream> = streams.iter().filter(|s| s.duty() > EPS).collect();
    let n_utils_total =
        usize::from(pinch.q_hot_min > EPS) + usize::from(pinch.q_cold_min > EPS);
    let n_min_overall = (active_streams.len() + n_utils_total).saturating_sub(1);

    let (Some(t_hot_p), Some(t_cold_p)) = (pinch.t_pinch_hot(), pinch.t_pinch_cold()) else {
        return UnitTargets {
            hot_streams_above: 0,
            cold_streams_above: 0,
            hot_streams_below: 0,
            cold_streams_below: 0,
            n_min_above: 0,
            n_min_below: 0,
            n_min_mer: n_min_overall,
            n_min_overall,
        };
    };

    let mut hot_above = 0usize;
    let mut cold_above = 0usize;
    let mut hot_below = 0usize;
    let mut cold_below = 0usize;

    for s in &active_streams {
        let t_max = s.t_supply().max(s.t_target());
        let t_min = s.t_supply().min(s.t_target());
        match s.kind() {
            StreamKind::Hot => {
                if s.is_phase_change {
                    if t_max > t_hot_p + EPS {
                        hot_above += 1;
                    } else {
                        hot_below += 1;
                    }
                } else {
                    if t_max > t_hot_p + EPS {
                        hot_above += 1;
                    }
                    if t_min < t_hot_p - EPS {
                        hot_below += 1;
                    }
                }
            }
            StreamKind::Cold => {
                if s.is_phase_change {
                    if t_max >= t_cold_p - EPS {
                        cold_above += 1;
                    } else {
                        cold_below += 1;
                    }
                } else {
                    if t_max > t_cold_p + EPS {
                        cold_above += 1;
                    }
                    if t_min < t_cold_p - EPS {
                        cold_below += 1;
                    }
                }
            }
        }
    }

    let util_above = usize::from(pinch.q_hot_min > EPS);
    let util_below = usize::from(pinch.q_cold_min > EPS);

    let count_above = hot_above + cold_above + util_above;
    let count_below = hot_below + cold_below + util_below;

    let n_min_above = count_above.saturating_sub(1);
    let n_min_below = count_below.saturating_sub(1);

    // Threshold problem (only one utility active -> no active pinch split).
    let n_min_mer = if pinch.q_hot_min <= EPS || pinch.q_cold_min <= EPS {
        n_min_overall
    } else {
        n_min_above + n_min_below
    };

    UnitTargets {
        hot_streams_above: hot_above,
        cold_streams_above: cold_above,
        hot_streams_below: hot_below,
        cold_streams_below: cold_below,
        n_min_above,
        n_min_below,
        n_min_mer,
        n_min_overall,
    }
}

/// Computes Bath Formula Area Target from process streams and optional hot/cold utilities.
///
/// If both `hot_utility` and `cold_utility` are `None`, computes the process-to-process
/// heat recovery area over the overlap region `[Q_C,min, H_hot_proc]`.
/// When utility specifications are provided, appends hot utility to the top of the Hot Composite
/// Curve and prepends cold utility to the bottom of the Cold Composite Curve (Balanced Composite Curves).
pub fn compute_area_target(
    streams: &[Stream],
    pinch: &PinchResult,
    hot_utility: Option<UtilitySpec>,
    cold_utility: Option<UtilitySpec>,
) -> AreaTargetResult {
    let hot_pieces = collect_pieces(streams, StreamKind::Hot);
    let cold_pieces = collect_pieces(streams, StreamKind::Cold);

    let mut hot_spans = build_composite_spans(&hot_pieces, 0.0);
    let h_hot_proc_end = hot_spans.last().map(|s| s.h_high).unwrap_or(0.0);

    let mut cold_spans = Vec::new();
    let mut includes_utilities = false;

    if let Some(cu) = cold_utility
        && pinch.q_cold_min > EPS
    {
        includes_utilities = true;
        let (t_lo, t_hi) = if cu.t_supply <= cu.t_target {
            (cu.t_supply, cu.t_target)
        } else {
            (cu.t_target, cu.t_supply)
        };
        cold_spans.push(CompositeSpan {
            h_low: 0.0,
            h_high: pinch.q_cold_min,
            t_low: t_lo,
            t_high: t_hi,
            sum_q_over_h: pinch.q_cold_min / cu.h.max(EPS),
        });
    }

    let cold_proc_spans = build_composite_spans(&cold_pieces, pinch.q_cold_min);
    cold_spans.extend(cold_proc_spans);

    if let Some(hu) = hot_utility
        && pinch.q_hot_min > EPS
    {
        includes_utilities = true;
        let (t_lo, t_hi) = if hu.t_supply <= hu.t_target {
            (hu.t_supply, hu.t_target)
        } else {
            (hu.t_target, hu.t_supply)
        };
        hot_spans.push(CompositeSpan {
            h_low: h_hot_proc_end,
            h_high: h_hot_proc_end + pinch.q_hot_min,
            t_low: t_lo,
            t_high: t_hi,
            sum_q_over_h: pinch.q_hot_min / hu.h.max(EPS),
        });
    }

    if hot_spans.is_empty() || cold_spans.is_empty() {
        return AreaTargetResult {
            total_area: 0.0,
            includes_utilities,
            intervals: Vec::new(),
        };
    }

    let h_min = hot_spans
        .first()
        .unwrap()
        .h_low
        .max(cold_spans.first().unwrap().h_low);
    let h_max = hot_spans
        .last()
        .unwrap()
        .h_high
        .min(cold_spans.last().unwrap().h_high);

    if h_max <= h_min + EPS {
        return AreaTargetResult {
            total_area: 0.0,
            includes_utilities,
            intervals: Vec::new(),
        };
    }

    // Collect all enthalpy breakpoints within [h_min, h_max].
    let mut h_pts = vec![h_min, h_max];
    for s in hot_spans.iter().chain(cold_spans.iter()) {
        if s.h_low > h_min + EPS && s.h_low < h_max - EPS {
            h_pts.push(s.h_low);
        }
        if s.h_high > h_min + EPS && s.h_high < h_max - EPS {
            h_pts.push(s.h_high);
        }
    }
    h_pts.sort_by(|a, b| a.total_cmp(b));
    let mut unique_h: Vec<f64> = Vec::with_capacity(h_pts.len());
    for h in h_pts {
        if unique_h.last().is_none_or(|&last| (h - last).abs() >= EPS) {
            unique_h.push(h);
        }
    }

    let mut intervals = Vec::new();
    let mut total_area = 0.0;

    for pair in unique_h.windows(2) {
        let ha = pair[0];
        let hb = pair[1];
        if hb - ha <= EPS {
            continue;
        }
        let h_mid = 0.5 * (ha + hb);
        let (Some(hs), Some(cs)) = (span_at(&hot_spans, h_mid), span_at(&cold_spans, h_mid)) else {
            continue;
        };

        let th_lo = hs.temp_at(ha);
        let th_hi = hs.temp_at(hb);
        let tc_lo = cs.temp_at(ha);
        let tc_hi = cs.temp_at(hb);

        let dt1 = th_lo - tc_lo;
        let dt2 = th_hi - tc_hi;
        if let Some(dt_lm) = lmtd(dt1, dt2) {
            let q_over_h = hs.sub_q_over_h(ha, hb) + cs.sub_q_over_h(ha, hb);
            let area = q_over_h / dt_lm;
            total_area += area;
            intervals.push(AreaInterval {
                h_low: ha,
                h_high: hb,
                t_hot_low: th_lo,
                t_hot_high: th_hi,
                t_cold_low: tc_lo,
                t_cold_high: tc_hi,
                dt_lm,
                area,
            });
        }
    }

    AreaTargetResult {
        total_area,
        includes_utilities,
        intervals,
    }
}

/// Evaluates Energy, Unit, Area, and Cost targets at a single `ΔT_min`.
pub fn evaluate_targets(streams: &[Stream], dt_min: f64, cost: &CostModel) -> TargetSummary {
    let pinch = analyze_pinch(streams, dt_min);
    let units = compute_unit_targets(streams, &pinch);
    let area_res = compute_area_target(streams, &pinch, cost.hot_utility, cost.cold_utility);

    let c_hot = cost.hot_utility.map(|u| u.unit_cost).unwrap_or(0.0);
    let c_cold = cost.cold_utility.map(|u| u.unit_cost).unwrap_or(0.0);
    let operating_cost = pinch.q_hot_min * c_hot + pinch.q_cold_min * c_cold;

    let capital_cost_total = cost.capital_cost(area_res.total_area, units.n_min_mer);
    let capital_cost_annual = capital_cost_total * cost.annualization_factor();
    let total_annual_cost = operating_cost + capital_cost_annual;

    TargetSummary {
        dt_min,
        q_hot_min: pinch.q_hot_min,
        q_cold_min: pinch.q_cold_min,
        t_pinch_hot: pinch.t_pinch_hot(),
        t_pinch_cold: pinch.t_pinch_cold(),
        units,
        area_min: area_res.total_area,
        operating_cost,
        capital_cost_total,
        capital_cost_annual,
        total_annual_cost,
    }
}

/// Sweeps `ΔT_min` from `dt_start` to `dt_end` in `steps` evenly spaced points (`steps >= 2`).
pub fn sweep_dt_min(
    streams: &[Stream],
    dt_start: f64,
    dt_end: f64,
    steps: usize,
    cost: &CostModel,
) -> Vec<TargetSummary> {
    let n = steps.max(2);
    let mut results = Vec::with_capacity(n);
    for i in 0..n {
        let frac = i as f64 / (n - 1) as f64;
        let dt = dt_start + frac * (dt_end - dt_start);
        results.push(evaluate_targets(streams, dt, cost));
    }
    results
}

/// Finds the `ΔT_min` in `[dt_low, dt_high]` minimizing Total Annualized Cost
/// via coarse grid scan followed by local golden-section refinement.
pub fn optimize_dt_min(
    streams: &[Stream],
    dt_low: f64,
    dt_high: f64,
    cost: &CostModel,
) -> TargetSummary {
    let coarse = sweep_dt_min(streams, dt_low, dt_high, 41, cost);
    let (best_idx, _) = coarse
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| a.total_annual_cost.total_cmp(&b.total_annual_cost))
        .unwrap();

    let mut a = if best_idx > 0 {
        coarse[best_idx - 1].dt_min
    } else {
        dt_low
    };
    let mut b = if best_idx + 1 < coarse.len() {
        coarse[best_idx + 1].dt_min
    } else {
        dt_high
    };

    // Golden-section search on [a, b]
    let phi = 0.5 * (5.0_f64.sqrt() - 1.0);
    let mut c = b - phi * (b - a);
    let mut d = a + phi * (b - a);
    let mut fc = evaluate_targets(streams, c, cost);
    let mut fd = evaluate_targets(streams, d, cost);

    for _ in 0..30 {
        if (b - a) < 1e-4 {
            break;
        }
        if fc.total_annual_cost < fd.total_annual_cost {
            b = d;
            d = c;
            fd = fc;
            c = b - phi * (b - a);
            fc = evaluate_targets(streams, c, cost);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + phi * (b - a);
            fd = evaluate_targets(streams, d, cost);
        }
    }

    let best_local = if fc.total_annual_cost <= fd.total_annual_cost {
        fc
    } else {
        fd
    };
    let best_coarse = coarse[best_idx].clone();
    if best_local.total_annual_cost <= best_coarse.total_annual_cost {
        best_local
    } else {
        best_coarse
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bath_formula_matches_exact_countercurrent_exchanger() {
        // 1 hot stream: 100 -> 50°C, Q = -100 kW, h = 2.0
        // 1 cold stream: 30 -> 80°C, Q = +100 kW, h = 2.0
        // Constant ΔT = 20 K everywhere, U = 1 / (1/2 + 1/2) = 1.0 kW/(m²·K)
        // Exact area A = Q / (U * ΔT) = 100 / (1.0 * 20) = 5.0 m²!
        let streams = vec![
            Stream::linear(1, "H1", 100.0, 50.0, -100.0),
            Stream::linear(2, "C1", 30.0, 80.0, 100.0),
        ];
        let pinch = analyze_pinch(&streams, 20.0);
        let area = compute_area_target(&streams, &pinch, None, None);
        assert!((area.total_area - 5.0).abs() < 1e-6, "got {}", area.total_area);
    }

    #[test]
    fn dt_min_sweep_shows_classic_energy_vs_area_tradeoff() {
        let streams = vec![
            Stream::linear(1, "H1", 180.0, 80.0, -200.0),
            Stream::linear(2, "H2", 150.0, 40.0, -440.0),
            Stream::linear(3, "C1", 60.0, 180.0, 360.0),
            Stream::linear(4, "C2", 30.0, 130.0, 260.0),
        ];
        let cost = CostModel {
            hot_utility: Some(UtilitySpec {
                t_supply: 220.0,
                t_target: 220.0,
                h: 2.0,
                unit_cost: 120.0,
            }),
            cold_utility: Some(UtilitySpec {
                t_supply: 15.0,
                t_target: 25.0,
                h: 2.0,
                unit_cost: 20.0,
            }),
            ..CostModel::default()
        };

        let at_5 = evaluate_targets(&streams, 5.0, &cost);
        let at_25 = evaluate_targets(&streams, 25.0, &cost);

        // Smaller ΔT_min -> lower energy (OPEX), larger heat transfer area (CAPEX).
        assert!(at_5.q_hot_min < at_25.q_hot_min);
        assert!(at_5.area_min > at_25.area_min);

        let opt = optimize_dt_min(&streams, 2.0, 40.0, &cost);
        assert!(opt.total_annual_cost <= at_5.total_annual_cost + 1e-6);
        assert!(opt.total_annual_cost <= at_25.total_annual_cost + 1e-6);
    }
}
