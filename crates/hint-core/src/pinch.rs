//! Problem Table Algorithm (PTA), Heat Cascade, Pinch Points, Composite Curves,
//! Grand Composite Curve (GCC), Heat Recovery Pockets, Threshold Problems, and Driving Force Plot (DFP).

use serde::{Deserialize, Serialize};

use crate::model::{Stream, StreamKind};

const EPS: f64 = 1e-7;

/// Classification of the Pinch problem at the current `ΔT_min`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PinchProblemKind {
    /// Standard pinched problem: both hot and cold utilities required (`Q_H > 0`, `Q_C > 0`).
    #[default]
    Pinched,
    /// Threshold problem requiring only hot utility (`Q_H > 0`, `Q_C == 0`).
    ThresholdHotOnly,
    /// Threshold problem requiring only cold utility (`Q_H == 0`, `Q_C > 0`).
    ThresholdColdOnly,
    /// Perfectly heat-balanced process (`Q_H == 0`, `Q_C == 0`).
    BalancedZeroUtilities,
}

/// A single temperature interval in the Problem Table Algorithm.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CascadeInterval {
    pub t_high_shifted: f64,
    pub t_low_shifted: f64,
    pub sum_cp_hot: f64,
    pub sum_cp_cold: f64,
    /// Net enthalpy balance in this interval: `(ΣCP_hot - ΣCP_cold) * ΔT*`.
    pub delta_h: f64,
    /// Cascade heat entering the top of this interval (kW).
    #[serde(default)]
    pub heat_in: f64,
    /// Cascade heat leaving the bottom of this interval (kW).
    #[serde(default)]
    pub heat_out: f64,
}

/// A point on a Composite Curve or Grand Composite Curve `(enthalpy_kw, temperature)`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CurvePoint {
    pub enthalpy: f64,
    pub temperature: f64,
}

/// A self-contained internal heat recovery pocket on the Grand Composite Curve
/// (Smith 2000 § 5.4, PinchTech p. 16).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GccPocket {
    /// Whether this pocket lies above the pinch (sink side) or below (source side).
    pub above_pinch: bool,
    /// Shifted temperature at top closure of the pocket.
    pub t_top_shifted: f64,
    /// Shifted temperature at bottom closure of the pocket.
    pub t_bottom_shifted: f64,
    /// Enthalpy coordinate of the vertical pocket closure line (`H_base`, kW).
    pub h_base: f64,
    /// Maximum pocket protrusion enthalpy (`H_max`, kW); internal recovery duty = `H_max - H_base`.
    pub h_peak: f64,
    /// Closed polygon points `(enthalpy, temperature)` tracing the pocket boundary for UI shading.
    pub polygon: Vec<CurvePoint>,
}

/// A point on the Driving Force Plot (`ΔT = T_hot - T_cold` vs `T_cold`, Smith 2000 § 6.5.2).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DrivingForcePoint {
    pub enthalpy: f64,
    pub t_cold: f64,
    pub t_hot: f64,
    pub dt: f64,
}

/// Full Pinch Analysis result for a given `ΔT_min` (with optional per-stream `dt_shift` overrides).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PinchResult {
    pub dt_min: f64,
    /// Minimum hot utility required (`Q_H,min`, kW).
    pub q_hot_min: f64,
    /// Minimum cold utility required (`Q_C,min`, kW).
    pub q_cold_min: f64,
    /// Sum of all process hot stream duties (kW) — maximum cooling without recovery.
    #[serde(default)]
    pub total_hot_duty: f64,
    /// Sum of all process cold stream duties (kW) — maximum heating without recovery.
    #[serde(default)]
    pub total_cold_duty: f64,
    /// Maximum possible internal heat recovery `Σ|ΔH_hot| - Q_C,min` (kW).
    #[serde(default)]
    pub max_heat_recovery: f64,
    /// Classification (Pinched vs Threshold).
    #[serde(default)]
    pub problem_kind: PinchProblemKind,
    /// Threshold `ΔT_threshold` if the problem becomes threshold at small `ΔT_min`.
    #[serde(default)]
    pub threshold_dt: Option<f64>,
    /// Shifted pinch temperature(s) `T*_pinch` (sorted descending).
    pub pinch_temperatures_shifted: Vec<f64>,
    /// Problem Table intervals (sorted from highest to lowest `T*`).
    pub intervals: Vec<CascadeInterval>,
    /// Grand Composite Curve points `(H_net, T*)` from highest to lowest `T*`.
    pub grand_composite_curve: Vec<CurvePoint>,
    /// Detected self-contained heat recovery pockets on the GCC.
    #[serde(default)]
    pub gcc_pockets: Vec<GccPocket>,
    /// Hot Composite Curve `(H, T_actual)` from lowest to highest `T`.
    pub hot_composite_curve: Vec<CurvePoint>,
    /// Cold Composite Curve `(H, T_actual)` shifted by `Q_C,min`, from lowest to highest `T`.
    pub cold_composite_curve: Vec<CurvePoint>,
    /// Driving Force Plot (`ΔT` vs `T_cold`) over the process heat recovery overlap.
    #[serde(default)]
    pub driving_force_plot: Vec<DrivingForcePoint>,
}

impl PinchResult {
    /// Primary pinch temperature on the hot side (`T*_pinch + ΔT_min/2`), if any.
    pub fn t_pinch_hot(&self) -> Option<f64> {
        self.pinch_temperatures_shifted
            .first()
            .map(|&t| t + self.dt_min / 2.0)
    }

    /// Primary pinch temperature on the cold side (`T*_pinch - ΔT_min/2`), if any.
    pub fn t_pinch_cold(&self) -> Option<f64> {
        self.pinch_temperatures_shifted
            .first()
            .map(|&t| t - self.dt_min / 2.0)
    }
}

/// Segment extracted from a stream (handles linear, isothermal, and piecewise non-linear streams).
#[derive(Debug, Clone, Copy)]
struct Segment {
    kind: StreamKind,
    t_high: f64,
    t_low: f64,
    /// Positive heat duty `|ΔH|` (kW) of this segment.
    duty: f64,
    /// Stream-specific shift `ΔT_i` (`None` -> global `dt_min / 2.0`).
    dt_shift_override: Option<f64>,
}

impl Segment {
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

    fn shifted(&self, dt_min: f64) -> (f64, f64) {
        let half = self.dt_shift_override.unwrap_or(dt_min / 2.0);
        let shift = match self.kind {
            StreamKind::Hot => -half,
            StreamKind::Cold => half,
        };
        (self.t_high + shift, self.t_low + shift)
    }
}

fn extract_segments(streams: &[Stream]) -> Vec<Segment> {
    let mut segs = Vec::new();
    for s in streams {
        for pair in s.points.windows(2) {
            let p0 = pair[0];
            let p1 = pair[1];
            let dh = p1.enthalpy - p0.enthalpy;
            let duty = dh.abs();
            if duty < EPS {
                continue;
            }
            let kind = if dh < 0.0 {
                StreamKind::Hot
            } else {
                StreamKind::Cold
            };
            let (t_high, t_low) = if p0.temperature >= p1.temperature {
                (p0.temperature, p1.temperature)
            } else {
                (p1.temperature, p0.temperature)
            };
            segs.push(Segment {
                kind,
                t_high,
                t_low,
                duty,
                dt_shift_override: s.dt_shift,
            });
        }
    }
    segs
}

fn dedup_sorted(values: &mut Vec<f64>) {
    let mut out: Vec<f64> = Vec::with_capacity(values.len());
    for &v in values.iter() {
        if let Some(&last) = out.last()
            && (v - last).abs() < EPS
        {
            continue;
        }
        out.push(v);
    }
    *values = out;
}

/// Builds a composite curve (either Hot or Cold) in actual temperatures, sorted ascending by `T`.
fn build_composite_curve(segments: &[Segment], kind: StreamKind, h_offset: f64) -> Vec<CurvePoint> {
    let filtered: Vec<Segment> = segments.iter().copied().filter(|s| s.kind == kind).collect();
    if filtered.is_empty() {
        return Vec::new();
    }

    let mut temps = Vec::with_capacity(filtered.len() * 2);
    for seg in &filtered {
        temps.push(seg.t_low);
        temps.push(seg.t_high);
    }
    temps.sort_by(|a, b| a.total_cmp(b));
    dedup_sorted(&mut temps);

    let mut curve = Vec::new();
    let mut h = h_offset;

    for (i, &t) in temps.iter().enumerate() {
        curve.push(CurvePoint {
            enthalpy: h,
            temperature: t,
        });

        let iso_q: f64 = filtered
            .iter()
            .filter(|s| s.is_isothermal() && (s.t_low - t).abs() < EPS)
            .map(|s| s.duty)
            .sum();

        if iso_q > EPS {
            h += iso_q;
            curve.push(CurvePoint {
                enthalpy: h,
                temperature: t,
            });
        }

        if let Some(&t_next) = temps.get(i + 1) {
            let dt = t_next - t;
            let sum_cp: f64 = filtered
                .iter()
                .filter(|s| !s.is_isothermal() && s.t_low <= t + EPS && s.t_high >= t_next - EPS)
                .map(|s| s.cp())
                .sum();
            h += sum_cp * dt;
        }
    }

    curve
}

/// Interpolates temperature `T(H)` on a monotonic composite curve.
fn interp_curve_temp(curve: &[CurvePoint], h: f64) -> Option<f64> {
    if curve.len() < 2 {
        return curve.first().map(|p| p.temperature);
    }
    for pair in curve.windows(2) {
        let (h0, t0) = (pair[0].enthalpy, pair[0].temperature);
        let (h1, t1) = (pair[1].enthalpy, pair[1].temperature);
        if h >= h0 - EPS && h <= h1 + EPS {
            let dh = h1 - h0;
            if dh.abs() < EPS {
                return Some(0.5 * (t0 + t1));
            }
            let frac = ((h - h0) / dh).clamp(0.0, 1.0);
            return Some(t0 + frac * (t1 - t0));
        }
    }
    None
}

/// Builds the Driving Force Plot (`ΔT` vs `T_cold`) across all enthalpy breakpoints of the overlap region.
fn build_driving_force_plot(hot_cc: &[CurvePoint], cold_cc: &[CurvePoint]) -> Vec<DrivingForcePoint> {
    let (Some(h_first), Some(h_last), Some(c_first), Some(c_last)) = (
        hot_cc.first(),
        hot_cc.last(),
        cold_cc.first(),
        cold_cc.last(),
    ) else {
        return Vec::new();
    };
    let h_min = h_first.enthalpy.max(c_first.enthalpy);
    let h_max = h_last.enthalpy.min(c_last.enthalpy);
    if h_max <= h_min + EPS {
        return Vec::new();
    }

    let mut hs = vec![h_min, h_max];
    for p in hot_cc.iter().chain(cold_cc.iter()) {
        if p.enthalpy > h_min + EPS && p.enthalpy < h_max - EPS {
            hs.push(p.enthalpy);
        }
    }
    hs.sort_by(|a, b| a.total_cmp(b));
    dedup_sorted(&mut hs);

    let mut dfp = Vec::with_capacity(hs.len());
    for h in hs {
        if let (Some(th), Some(tc)) = (interp_curve_temp(hot_cc, h), interp_curve_temp(cold_cc, h)) {
            dfp.push(DrivingForcePoint {
                enthalpy: h,
                t_cold: tc,
                t_hot: th,
                dt: th - tc,
            });
        }
    }
    dfp
}

/// Detects self-contained internal heat recovery pockets on the Grand Composite Curve.
///
/// Above the pinch (going upward from pinch to top), the net monotonic utility sink envelope is
/// the running minimum of `H` looking from the top down; any section where GCC protrudes right of
/// the monotonic envelope forms a self-contained heat recovery pocket.
/// Below the pinch (going downward from pinch to bottom), the monotonic source envelope is the
/// running minimum of `H` looking from the bottom up.
fn detect_gcc_pockets(gcc: &[CurvePoint], t_pinch_primary: Option<f64>) -> Vec<GccPocket> {
    if gcc.len() < 3 {
        return Vec::new();
    }
    let Some(tp) = t_pinch_primary else {
        return Vec::new();
    };

    // Split GCC into above-pinch (top..=pinch) and below-pinch (pinch..=bottom)
    let pinch_idx = gcc
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            ((a.temperature - tp).abs() + a.enthalpy)
                .total_cmp(&((b.temperature - tp).abs() + b.enthalpy))
        })
        .map(|(i, _)| i)
        .unwrap_or(0);

    let mut pockets = Vec::new();

    // 1. Above pinch: indices 0..=pinch_idx (descending T*).
    // Monotonic net sink demand decreases going downwards toward the pinch:
    // envelope[i] = min(gcc[0..=i].enthalpy).
    if pinch_idx >= 2 {
        let slice = &gcc[0..=pinch_idx];
        let mut env = vec![0.0_f64; slice.len()];
        let mut run_min = f64::INFINITY;
        for (i, pt) in slice.iter().enumerate() {
            run_min = run_min.min(pt.enthalpy);
            env[i] = run_min;
        }
        extract_pockets_from_envelope(slice, &env, true, &mut pockets);
    }

    // 2. Below pinch: indices pinch_idx..gcc.len() (descending T*).
    // Monotonic net source availability increases going downwards away from the pinch:
    // envelope[j] = min(gcc[j..end].enthalpy).
    if pinch_idx + 2 < gcc.len() {
        let slice = &gcc[pinch_idx..];
        let mut env = vec![0.0_f64; slice.len()];
        let mut run_min = f64::INFINITY;
        for i in (0..slice.len()).rev() {
            run_min = run_min.min(slice[i].enthalpy);
            env[i] = run_min;
        }
        extract_pockets_from_envelope(slice, &env, false, &mut pockets);
    }

    pockets
}

fn extract_pockets_from_envelope(
    slice: &[CurvePoint],
    env: &[f64],
    above_pinch: bool,
    out: &mut Vec<GccPocket>,
) {
    let mut i = 0;
    while i < slice.len() {
        if slice[i].enthalpy - env[i] > 1e-4 {
            let start = i.saturating_sub(1);
            let mut end = i;
            let mut h_peak = slice[i].enthalpy;
            while end + 1 < slice.len() && slice[end].enthalpy - env[end] > 1e-4 {
                h_peak = h_peak.max(slice[end].enthalpy);
                end += 1;
            }
            let h_base = if above_pinch {
                env[end]
            } else {
                env[start]
            };
            // Build closed pocket polygon (intersection with vertical line H = h_base at start & end)
            let mut poly = Vec::new();
            let t_top = interp_t_at_h(slice[start], slice[start + 1], h_base)
                .unwrap_or(slice[start].temperature);
            poly.push(CurvePoint {
                enthalpy: h_base,
                temperature: t_top,
            });
            for pt in &slice[(start + 1)..end] {
                if pt.enthalpy >= h_base - 1e-4 {
                    poly.push(*pt);
                }
            }
            let t_bot = if end > 0 {
                interp_t_at_h(slice[end - 1], slice[end], h_base).unwrap_or(slice[end].temperature)
            } else {
                slice[end].temperature
            };
            poly.push(CurvePoint {
                enthalpy: h_base,
                temperature: t_bot,
            });

            if h_peak - h_base > 1e-3 && (t_top - t_bot).abs() > 1e-4 {
                out.push(GccPocket {
                    above_pinch,
                    t_top_shifted: t_top,
                    t_bottom_shifted: t_bot,
                    h_base,
                    h_peak,
                    polygon: poly,
                });
            }
            i = end + 1;
        } else {
            i += 1;
        }
    }
}

fn interp_t_at_h(p0: CurvePoint, p1: CurvePoint, h_target: f64) -> Option<f64> {
    let dh = p1.enthalpy - p0.enthalpy;
    if dh.abs() < EPS {
        return None;
    }
    let frac = (h_target - p0.enthalpy) / dh;
    if (-1e-5..=1.0 + 1e-5).contains(&frac) {
        Some(p0.temperature + frac.clamp(0.0, 1.0) * (p1.temperature - p0.temperature))
    } else {
        None
    }
}

/// Fast utility-only PTA pass used internally for threshold `ΔT_threshold` detection.
fn quick_utilities(segments: &[Segment], dt_min: f64) -> (f64, f64) {
    let mut temps = Vec::with_capacity(segments.len() * 2);
    for seg in segments {
        let (th, tl) = seg.shifted(dt_min);
        temps.push(th);
        temps.push(tl);
    }
    temps.sort_by(|a, b| b.total_cmp(a));
    dedup_sorted(&mut temps);

    let mut residual = 0.0_f64;
    let mut min_res = 0.0_f64;
    for (i, &t_level) in temps.iter().enumerate() {
        min_res = min_res.min(residual);
        let iso_net: f64 = segments
            .iter()
            .filter(|s| s.is_isothermal() && (s.shifted(dt_min).0 - t_level).abs() < EPS)
            .map(|s| match s.kind {
                StreamKind::Hot => s.duty,
                StreamKind::Cold => -s.duty,
            })
            .sum();
        residual += iso_net;
        min_res = min_res.min(residual);

        if let Some(&t_next) = temps.get(i + 1) {
            let dt = t_level - t_next;
            let mut sum_cp_hot = 0.0;
            let mut sum_cp_cold = 0.0;
            for seg in segments {
                if seg.is_isothermal() {
                    continue;
                }
                let (th, tl) = seg.shifted(dt_min);
                if th >= t_level - EPS && tl <= t_next + EPS {
                    match seg.kind {
                        StreamKind::Hot => sum_cp_hot += seg.cp(),
                        StreamKind::Cold => sum_cp_cold += seg.cp(),
                    }
                }
            }
            residual += (sum_cp_hot - sum_cp_cold) * dt;
            min_res = min_res.min(residual);
        }
    }
    let qh = if min_res < -EPS { -min_res } else { 0.0 };
    let qc = (residual + qh).max(0.0);
    (qh, qc)
}

/// Detects `ΔT_threshold` (the maximum `ΔT_min` below which one external utility vanishes).
/// Returns `None` if both utilities are required even at `ΔT_min = 0`.
fn detect_threshold_dt(segments: &[Segment]) -> Option<f64> {
    if segments.is_empty() {
        return None;
    }
    let (qh0, qc0) = quick_utilities(segments, 0.0);
    if qh0 > 1e-4 && qc0 > 1e-4 {
        return None;
    }
    // Check if there exists a positive ΔT where both utilities appear.
    let mut hi = 10.0_f64;
    let mut found_upper = false;
    while hi <= 600.0 {
        let (qh, qc) = quick_utilities(segments, hi);
        if qh > 1e-4 && qc > 1e-4 {
            found_upper = true;
            break;
        }
        hi *= 2.0;
    }
    if !found_upper {
        return None;
    }
    let mut lo = 0.0_f64;
    for _ in 0..32 {
        let mid = 0.5 * (lo + hi);
        let (qh, qc) = quick_utilities(segments, mid);
        if qh > 1e-4 && qc > 1e-4 {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    let dt_th = 0.5 * (lo + hi);
    if dt_th > 1e-3 {
        Some(dt_th)
    } else {
        None
    }
}

/// Runs the Problem Table Algorithm (PTA) and computes Heat Cascade, Pinch Points,
/// Composite Curves, Grand Composite Curve, GCC Heat Recovery Pockets,
/// Threshold Problem classification, and Driving Force Plot.
pub fn analyze_pinch(streams: &[Stream], dt_min: f64) -> PinchResult {
    let segments = extract_segments(streams);
    if segments.is_empty() {
        return PinchResult {
            dt_min,
            q_hot_min: 0.0,
            q_cold_min: 0.0,
            total_hot_duty: 0.0,
            total_cold_duty: 0.0,
            max_heat_recovery: 0.0,
            problem_kind: PinchProblemKind::BalancedZeroUtilities,
            threshold_dt: None,
            pinch_temperatures_shifted: Vec::new(),
            intervals: Vec::new(),
            grand_composite_curve: Vec::new(),
            gcc_pockets: Vec::new(),
            hot_composite_curve: Vec::new(),
            cold_composite_curve: Vec::new(),
            driving_force_plot: Vec::new(),
        };
    }

    let total_hot_duty: f64 = segments
        .iter()
        .filter(|s| s.kind == StreamKind::Hot)
        .map(|s| s.duty)
        .sum();
    let total_cold_duty: f64 = segments
        .iter()
        .filter(|s| s.kind == StreamKind::Cold)
        .map(|s| s.duty)
        .sum();

    let mut temps_shifted = Vec::with_capacity(segments.len() * 2);
    for seg in &segments {
        let (th, tl) = seg.shifted(dt_min);
        temps_shifted.push(th);
        temps_shifted.push(tl);
    }
    temps_shifted.sort_by(|a, b| b.total_cmp(a));
    dedup_sorted(&mut temps_shifted);

    let mut unfeasible_pts: Vec<(f64, f64)> = Vec::new();
    let mut intervals: Vec<CascadeInterval> = Vec::new();
    let mut residual = 0.0_f64;

    for (i, &t_level) in temps_shifted.iter().enumerate() {
        unfeasible_pts.push((t_level, residual));

        let iso_net: f64 = segments
            .iter()
            .filter(|s| s.is_isothermal() && (s.shifted(dt_min).0 - t_level).abs() < EPS)
            .map(|s| match s.kind {
                StreamKind::Hot => s.duty,
                StreamKind::Cold => -s.duty,
            })
            .sum();

        if iso_net.abs() > EPS {
            residual += iso_net;
            unfeasible_pts.push((t_level, residual));
        }

        if let Some(&t_next) = temps_shifted.get(i + 1) {
            let dt = t_level - t_next;
            let mut sum_cp_hot = 0.0;
            let mut sum_cp_cold = 0.0;
            for seg in &segments {
                if seg.is_isothermal() {
                    continue;
                }
                let (th, tl) = seg.shifted(dt_min);
                if th >= t_level - EPS && tl <= t_next + EPS {
                    match seg.kind {
                        StreamKind::Hot => sum_cp_hot += seg.cp(),
                        StreamKind::Cold => sum_cp_cold += seg.cp(),
                    }
                }
            }
            let delta_h = (sum_cp_hot - sum_cp_cold) * dt;
            let heat_in_unfeas = residual;
            residual += delta_h;
            intervals.push(CascadeInterval {
                t_high_shifted: t_level,
                t_low_shifted: t_next,
                sum_cp_hot,
                sum_cp_cold,
                delta_h,
                heat_in: heat_in_unfeas,
                heat_out: residual,
            });
        }
    }

    let min_residual = unfeasible_pts
        .iter()
        .map(|&(_, r)| r)
        .fold(0.0_f64, f64::min);

    let q_hot_min = if min_residual < -EPS {
        -min_residual
    } else {
        0.0
    };

    for iv in &mut intervals {
        iv.heat_in = (iv.heat_in + q_hot_min).max(0.0);
        iv.heat_out = (iv.heat_out + q_hot_min).max(0.0);
    }

    let grand_composite_curve: Vec<CurvePoint> = unfeasible_pts
        .iter()
        .map(|&(t, r)| {
            let h = r + q_hot_min;
            CurvePoint {
                enthalpy: if h.abs() < EPS { 0.0 } else { h },
                temperature: t,
            }
        })
        .collect();

    let q_cold_min = grand_composite_curve
        .last()
        .map(|p| p.enthalpy)
        .unwrap_or(0.0);

    let mut pinch_temperatures_shifted: Vec<f64> = Vec::new();
    for pt in &grand_composite_curve {
        if pt.enthalpy.abs() <= 1e-6
            && !pinch_temperatures_shifted
                .iter()
                .any(|&t| (t - pt.temperature).abs() < EPS)
        {
            pinch_temperatures_shifted.push(pt.temperature);
        }
    }

    let problem_kind = match (q_hot_min > 1e-4, q_cold_min > 1e-4) {
        (true, true) => PinchProblemKind::Pinched,
        (true, false) => PinchProblemKind::ThresholdHotOnly,
        (false, true) => PinchProblemKind::ThresholdColdOnly,
        (false, false) => PinchProblemKind::BalancedZeroUtilities,
    };
    let threshold_dt = detect_threshold_dt(&segments);

    let hot_composite_curve = build_composite_curve(&segments, StreamKind::Hot, 0.0);
    let cold_composite_curve = build_composite_curve(&segments, StreamKind::Cold, q_cold_min);
    let driving_force_plot = build_driving_force_plot(&hot_composite_curve, &cold_composite_curve);
    let gcc_pockets = detect_gcc_pockets(
        &grand_composite_curve,
        pinch_temperatures_shifted.first().copied(),
    );
    let max_heat_recovery = (total_hot_duty - q_cold_min).max(0.0);

    PinchResult {
        dt_min,
        q_hot_min,
        q_cold_min,
        total_hot_duty,
        total_cold_duty,
        max_heat_recovery,
        problem_kind,
        threshold_dt,
        pinch_temperatures_shifted,
        intervals,
        grand_composite_curve,
        gcc_pockets,
        hot_composite_curve,
        cold_composite_curve,
        driving_force_plot,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_4_stream_linnhoff_problem() {
        let streams = vec![
            Stream::linear(1, "H1", 180.0, 80.0, -200.0),
            Stream::linear(2, "H2", 150.0, 40.0, -440.0),
            Stream::linear(3, "C1", 60.0, 180.0, 360.0),
            Stream::linear(4, "C2", 30.0, 130.0, 260.0),
        ];

        let res = analyze_pinch(&streams, 10.0);
        assert!((res.q_hot_min - 60.0).abs() < 1e-6, "got {}", res.q_hot_min);
        assert!((res.q_cold_min - 80.0).abs() < 1e-6, "got {}", res.q_cold_min);
        assert!((res.t_pinch_hot().unwrap() - 150.0).abs() < 1e-6);
        assert!((res.t_pinch_cold().unwrap() - 140.0).abs() < 1e-6);
        assert_eq!(res.problem_kind, PinchProblemKind::Pinched);
        assert!(!res.driving_force_plot.is_empty());

        let net_streams: f64 = streams.iter().map(|s| s.delta_h()).sum();
        assert!(((res.q_hot_min - res.q_cold_min) - net_streams).abs() < 1e-6);
    }

    #[test]
    fn isothermal_condensation_and_evaporation() {
        let streams = vec![
            Stream::linear(1, "Steam", 100.0, 100.0, -1000.0),
            Stream::linear(2, "Boiler", 90.0, 90.0, 1000.0),
        ];
        let res = analyze_pinch(&streams, 10.0);
        assert!(res.q_hot_min.abs() < 1e-6);
        assert!(res.q_cold_min.abs() < 1e-6);

        let res2 = analyze_pinch(&streams, 12.0);
        assert!((res2.q_hot_min - 1000.0).abs() < 1e-6);
        assert!((res2.q_cold_min - 1000.0).abs() < 1e-6);
    }
}
