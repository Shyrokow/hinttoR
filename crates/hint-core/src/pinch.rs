//! Problem Table Algorithm (PTA), Heat Cascade, Pinch Points,
//! Composite Curves, and Grand Composite Curve (GCC).

use serde::{Deserialize, Serialize};

use crate::model::{Stream, StreamKind};

const EPS: f64 = 1e-7;

/// A single temperature interval in the Problem Table Algorithm.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CascadeInterval {
    pub t_high_shifted: f64,
    pub t_low_shifted: f64,
    pub sum_cp_hot: f64,
    pub sum_cp_cold: f64,
    /// Net enthalpy balance in this interval: `(ΣCP_hot - ΣCP_cold) * ΔT*`.
    pub delta_h: f64,
}

/// A point on the Grand Composite Curve `(enthalpy_kw, shifted_temp)`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CurvePoint {
    pub enthalpy: f64,
    pub temperature: f64,
}

/// Full Pinch Analysis result for a given `ΔT_min`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PinchResult {
    pub dt_min: f64,
    /// Minimum hot utility required (`Q_H,min`, kW).
    pub q_hot_min: f64,
    /// Minimum cold utility required (`Q_C,min`, kW).
    pub q_cold_min: f64,
    /// Shifted pinch temperature(s) `T*_pinch` (sorted descending).
    pub pinch_temperatures_shifted: Vec<f64>,
    /// Problem Table intervals (sorted from highest to lowest `T*`).
    pub intervals: Vec<CascadeInterval>,
    /// Grand Composite Curve points `(H_net, T*)` from highest to lowest `T*`.
    pub grand_composite_curve: Vec<CurvePoint>,
    /// Hot Composite Curve `(H, T_actual)` from lowest to highest `T`.
    pub hot_composite_curve: Vec<CurvePoint>,
    /// Cold Composite Curve `(H, T_actual)` shifted by `Q_C,min`, from lowest to highest `T`.
    pub cold_composite_curve: Vec<CurvePoint>,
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

/// Segment extracted from a stream (handles both linear and piecewise non-linear streams).
#[derive(Debug, Clone, Copy)]
struct Segment {
    kind: StreamKind,
    t_high: f64,
    t_low: f64,
    /// Positive heat duty `|ΔH|` (kW) of this segment.
    duty: f64,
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
        let shift = match self.kind {
            StreamKind::Hot => -dt_min / 2.0,
            StreamKind::Cold => dt_min / 2.0,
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
        // Record point before any isothermal jump at `t`.
        curve.push(CurvePoint {
            enthalpy: h,
            temperature: t,
        });

        // Add isothermal loads located at `t`.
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

        // Advance across sensible interval [t, t_next].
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

/// Runs the Problem Table Algorithm (PTA) and computes Heat Cascade, Pinch Points,
/// and Composite / Grand Composite Curves.
pub fn analyze_pinch(streams: &[Stream], dt_min: f64) -> PinchResult {
    let segments = extract_segments(streams);
    if segments.is_empty() {
        return PinchResult {
            dt_min,
            q_hot_min: 0.0,
            q_cold_min: 0.0,
            pinch_temperatures_shifted: Vec::new(),
            intervals: Vec::new(),
            grand_composite_curve: Vec::new(),
            hot_composite_curve: Vec::new(),
            cold_composite_curve: Vec::new(),
        };
    }

    // Collect all shifted temperatures and sort descending.
    let mut temps_shifted = Vec::with_capacity(segments.len() * 2);
    for seg in &segments {
        let (th, tl) = seg.shifted(dt_min);
        temps_shifted.push(th);
        temps_shifted.push(tl);
    }
    temps_shifted.sort_by(|a, b| b.total_cmp(a));
    dedup_sorted(&mut temps_shifted);

    // Walk from highest T* to lowest T* to compute unfeasible cascade.
    // At each temperature level T*_k, we record (T*_k, residual_in), and if there is
    // a net isothermal load at T*_k, we also record (T*_k, residual_out).
    let mut unfeasible_pts: Vec<(f64, f64)> = Vec::new();
    let mut intervals: Vec<CascadeInterval> = Vec::new();
    let mut residual = 0.0_f64;

    for (i, &t_level) in temps_shifted.iter().enumerate() {
        unfeasible_pts.push((t_level, residual));

        // Net isothermal load right at `t_level`: +Q_hot - Q_cold.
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

        // Sensible interval [t_next, t_level].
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
            intervals.push(CascadeInterval {
                t_high_shifted: t_level,
                t_low_shifted: t_next,
                sum_cp_hot,
                sum_cp_cold,
                delta_h,
            });
            residual += delta_h;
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

    // Pinch points: temperatures where GCC enthalpy == 0.
    // Exclude trivial boundary zeros only when Q_H,min == 0 or Q_C,min == 0?
    // Standard convention: any interior (or active) temperature where cascade touches 0.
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

    let hot_composite_curve = build_composite_curve(&segments, StreamKind::Hot, 0.0);
    let cold_composite_curve = build_composite_curve(&segments, StreamKind::Cold, q_cold_min);

    PinchResult {
        dt_min,
        q_hot_min,
        q_cold_min,
        pinch_temperatures_shifted,
        intervals,
        grand_composite_curve,
        hot_composite_curve,
        cold_composite_curve,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Classic Linnhoff 4-stream benchmark problem (ΔT_min = 10°C):
    /// H1: 180 -> 80°C, CP = 2.0 (ΔH = -200 kW)
    /// H2: 150 -> 40°C, CP = 4.0 (ΔH = -440 kW)
    /// C1:  60 -> 180°C, CP = 3.0 (ΔH = +360 kW)
    /// C2:  30 -> 130°C, CP = 2.6 (ΔH = +260 kW)
    /// Expected: Q_H,min = 60 kW, Q_C,min = 80 kW, T*_pinch = 145°C (Hot 150°C / Cold 140°C).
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

        // Energy balance check: Q_H,min - Q_C,min == Σ(ΔH_cold) - Σ(|ΔH_hot|)
        let net_streams: f64 = streams.iter().map(|s| s.delta_h()).sum();
        assert!(((res.q_hot_min - res.q_cold_min) - net_streams).abs() < 1e-6);
    }

    #[test]
    fn isothermal_condensation_and_evaporation() {
        // Condensing steam at 100°C (-1000 kW) heating boiling liquid at 90°C (+1000 kW)
        // With ΔT_min = 10°C -> T*_hot = 95°C, T*_cold = 95°C -> exact match, 0 utilities!
        let streams = vec![
            Stream::linear(1, "Steam", 100.0, 100.0, -1000.0),
            Stream::linear(2, "Boiler", 90.0, 90.0, 1000.0),
        ];
        let res = analyze_pinch(&streams, 10.0);
        assert!(res.q_hot_min.abs() < 1e-6);
        assert!(res.q_cold_min.abs() < 1e-6);

        // With ΔT_min = 12°C -> T*_hot = 94°C < T*_cold = 96°C -> cannot match, 1000 kW each!
        let res2 = analyze_pinch(&streams, 12.0);
        assert!((res2.q_hot_min - 1000.0).abs() < 1e-6);
        assert!((res2.q_cold_min - 1000.0).abs() < 1e-6);
    }
}
