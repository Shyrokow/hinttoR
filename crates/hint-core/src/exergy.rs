//! Exergy analysis using Composite Curves and Grand Composite Curve
//! (`Smith 2000, § 8.1, pp. 318–324` & HINT 2.2 Dialog 317).

use serde::{Deserialize, Serialize};

use crate::hen::{HeatExchangerNetwork, NetworkEvaluation};
use crate::model::{Stream, StreamKind, TemperatureScale};
use crate::pinch::{CurvePoint, PinchResult};
use crate::targeting::CostModel;

const EPS: f64 = 1e-7;

/// Carnot efficiency factor `η_c = 1 - T_0 / T` (`T_0` and `T` in Kelvin).
pub fn carnot_factor(t_k: f64, t_ambient_k: f64) -> f64 {
    let t_safe = t_k.max(1.0);
    1.0 - (t_ambient_k / t_safe)
}

/// Log-mean absolute temperature `T_LM = (T_1 - T_2) / ln(T_1 / T_2)` (in Kelvin).
/// Fixes the textbook typographical label in Smith (2000, eq. 8.3) where `ΔT_LM` was printed
/// instead of absolute `T_LM` (verified numerically against Smith Table 8.2).
pub fn log_mean_temperature_k(t1_k: f64, t2_k: f64) -> f64 {
    let a = t1_k.max(1.0);
    let b = t2_k.max(1.0);
    if (a - b).abs() < 1e-6 * a.max(b) {
        0.5 * (a + b)
    } else {
        (a - b) / (a / b).ln()
    }
}

/// Stream exergy change `ΔEx = ΔH * (1 - T_0 / T_LM)` (`Smith 2000, eq. 8.3`).
/// Positive `ΔH` (cold stream absorbing heat above `T_0`) gives positive `ΔEx`;
/// negative `ΔH` (hot stream releasing heat above `T_0`) gives negative `ΔEx`.
pub fn segment_exergy_change(delta_h_kw: f64, t1_k: f64, t2_k: f64, t_ambient_k: f64) -> f64 {
    let t_lm = log_mean_temperature_k(t1_k, t2_k);
    delta_h_kw * carnot_factor(t_lm, t_ambient_k)
}

/// A point on an Exergy Composite Curve or Exergy GCC `(enthalpy_kw, carnot_factor)`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ExergyCurvePoint {
    pub enthalpy: f64,
    pub carnot_factor: f64,
    pub temperature_k: f64,
}

/// Per-exchanger exergy balance row (matches HINT 2.2 Dialog 317 table).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExchangerExergyRow {
    pub exchanger_id: usize,
    pub name: String,
    /// Exergy supplied by the hot side `|ΔEx_hot|` (kW).
    pub exergy_supplied_kw: f64,
    /// Exergy received by the cold side `ΔEx_cold` (kW).
    pub exergy_received_kw: f64,
    /// Exergy destruction / irreversibility `σT_0 = supplied - received` (kW).
    pub irreversibility_kw: f64,
    /// Rational exergy efficiency `received / supplied * 100%`.
    pub rational_efficiency_pct: f64,
}

/// Complete Exergy Analysis summary (`Target` vs `Installed` + Exergy CC & GCC).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExergyAnalysisResult {
    pub t_ambient_k: f64,
    /// Target exergy supplied by hot streams + minimum hot utility (kW).
    pub target_required_exergy_kw: f64,
    /// Target exergy absorbed by cold streams + minimum cold utility (kW).
    pub target_recovered_exergy_kw: f64,
    /// Target thermodynamic irreversibility `σT_0 = -ΣΔEx` (kW, `Smith eq. 8.4`).
    pub target_irreversibility_kw: f64,
    /// Installed network exergy supplied across all placed heat exchangers (kW).
    pub installed_required_exergy_kw: f64,
    /// Installed network exergy received across all placed heat exchangers (kW).
    pub installed_recovered_exergy_kw: f64,
    /// Installed network irreversibility summed across placed heat exchangers (kW).
    pub installed_irreversibility_kw: f64,
    pub installed_rational_efficiency_pct: f64,
    pub hot_exergy_cc: Vec<ExergyCurvePoint>,
    pub cold_exergy_cc: Vec<ExergyCurvePoint>,
    pub exergy_gcc: Vec<ExergyCurvePoint>,
    pub exchanger_rows: Vec<ExchangerExergyRow>,
}

/// Subdivides a `(H, T)` curve linearly into smooth `(H, η_c)` segments for accurate Carnot rendering.
fn to_exergy_curve(
    curve: &[CurvePoint],
    scale: TemperatureScale,
    t_ambient_k: f64,
    subdivisions: usize,
) -> Vec<ExergyCurvePoint> {
    if curve.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(curve.len() * subdivisions.max(1));
    for (idx, pair) in curve.windows(2).enumerate() {
        let p0 = pair[0];
        let p1 = pair[1];
        let steps = if (p1.temperature - p0.temperature).abs() < 1e-4 {
            1
        } else {
            subdivisions.max(1)
        };
        let start_s = usize::from(idx > 0);
        for s in start_s..=steps {
            let f = s as f64 / steps as f64;
            let h = p0.enthalpy + f * (p1.enthalpy - p0.enthalpy);
            let t = p0.temperature + f * (p1.temperature - p0.temperature);
            let tk = scale.to_kelvin(t);
            out.push(ExergyCurvePoint {
                enthalpy: h,
                carnot_factor: carnot_factor(tk, t_ambient_k),
                temperature_k: tk,
            });
        }
    }
    if out.is_empty()
        && let Some(p) = curve.first()
    {
        let tk = scale.to_kelvin(p.temperature);
        out.push(ExergyCurvePoint {
            enthalpy: p.enthalpy,
            carnot_factor: carnot_factor(tk, t_ambient_k),
            temperature_k: tk,
        });
    }
    out
}

/// Computes full Exergy Analysis (Target vs Installed + Exergy CC & GCC).
pub fn analyze_exergy(
    streams: &[Stream],
    pinch: &PinchResult,
    cost: &CostModel,
    hen: &HeatExchangerNetwork,
    _hen_eval: &NetworkEvaluation,
    scale: TemperatureScale,
    t_ambient_k: f64,
) -> ExergyAnalysisResult {
    let t0 = t_ambient_k.max(1.0);

    // 1. Target exergy balance (`Smith eq. 8.3–8.4`):
    // Hot streams release exergy (ΔH < 0 -> ΔEx < 0); cold streams absorb exergy (ΔH > 0 -> ΔEx > 0).
    let mut ex_hot_proc_supplied = 0.0_f64;
    let mut ex_cold_proc_received = 0.0_f64;
    let mut sum_delta_ex = 0.0_f64;

    for s in streams {
        for pair in s.points.windows(2) {
            let dh = pair[1].enthalpy - pair[0].enthalpy;
            if dh.abs() < EPS {
                continue;
            }
            let t1_k = scale.to_kelvin(pair[0].temperature);
            let t2_k = scale.to_kelvin(pair[1].temperature);
            let dex = segment_exergy_change(dh, t1_k, t2_k, t0);
            sum_delta_ex += dex;
            match s.kind() {
                StreamKind::Hot => {
                    if dex < 0.0 {
                        ex_hot_proc_supplied += -dex;
                    } else {
                        ex_cold_proc_received += dex;
                    }
                }
                StreamKind::Cold => {
                    if dex > 0.0 {
                        ex_cold_proc_received += dex;
                    } else {
                        ex_hot_proc_supplied += -dex;
                    }
                }
            }
        }
    }

    // Add minimum Hot Utility (releases heat: ΔH = -Q_H,min) and Cold Utility (absorbs heat: ΔH = +Q_C,min)
    if pinch.q_hot_min > EPS {
        let (hu_t1, hu_t2) = if let Some(hu) = cost.hot_utility {
            (scale.to_kelvin(hu.t_supply), scale.to_kelvin(hu.t_target))
        } else {
            let max_t = streams
                .iter()
                .map(|s| s.t_supply().max(s.t_target()))
                .fold(100.0, f64::max);
            let tk = scale.to_kelvin(max_t + pinch.dt_min + 10.0);
            (tk, tk)
        };
        let dex_hu = segment_exergy_change(-pinch.q_hot_min, hu_t1, hu_t2, t0);
        sum_delta_ex += dex_hu;
        if dex_hu < 0.0 {
            ex_hot_proc_supplied += -dex_hu;
        }
    }

    if pinch.q_cold_min > EPS {
        let (cu_t1, cu_t2) = if let Some(cu) = cost.cold_utility {
            (scale.to_kelvin(cu.t_supply), scale.to_kelvin(cu.t_target))
        } else {
            (t0, t0)
        };
        let dex_cu = segment_exergy_change(pinch.q_cold_min, cu_t1, cu_t2, t0);
        sum_delta_ex += dex_cu;
        if dex_cu > 0.0 {
            ex_cold_proc_received += dex_cu;
        } else {
            ex_hot_proc_supplied += -dex_cu;
        }
    }

    let target_irreversibility_kw = (-sum_delta_ex).max(0.0);

    // 2. Installed exchangers exergy table (HINT Dialog 317)
    let mut exchanger_rows = Vec::with_capacity(hen.exchangers.len());
    let mut inst_supplied = 0.0_f64;
    let mut inst_received = 0.0_f64;

    for hx in &hen.exchangers {
        let th1_k = scale.to_kelvin(hx.t_hot_in);
        let th2_k = scale.to_kelvin(hx.t_hot_out);
        let tc1_k = scale.to_kelvin(hx.t_cold_in);
        let tc2_k = scale.to_kelvin(hx.t_cold_out);

        let dex_hot = -segment_exergy_change(-hx.duty, th1_k, th2_k, t0);
        let dex_cold = segment_exergy_change(hx.duty, tc1_k, tc2_k, t0);
        let irrev = (dex_hot - dex_cold).max(0.0);
        let rat_eff = if dex_hot.abs() > EPS {
            (dex_cold / dex_hot * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };

        inst_supplied += dex_hot.max(0.0);
        inst_received += dex_cold.max(0.0);

        exchanger_rows.push(ExchangerExergyRow {
            exchanger_id: hx.id,
            name: hx.name.clone(),
            exergy_supplied_kw: dex_hot,
            exergy_received_kw: dex_cold,
            irreversibility_kw: irrev,
            rational_efficiency_pct: rat_eff,
        });
    }

    let inst_irrev = (inst_supplied - inst_received).max(0.0);
    let inst_eff = if inst_supplied > EPS {
        (inst_received / inst_supplied * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };

    let hot_exergy_cc = to_exergy_curve(&pinch.hot_composite_curve, scale, t0, 6);
    let cold_exergy_cc = to_exergy_curve(&pinch.cold_composite_curve, scale, t0, 6);
    let exergy_gcc = to_exergy_curve(&pinch.grand_composite_curve, scale, t0, 4);

    ExergyAnalysisResult {
        t_ambient_k: t0,
        target_required_exergy_kw: ex_hot_proc_supplied,
        target_recovered_exergy_kw: ex_cold_proc_received,
        target_irreversibility_kw,
        installed_required_exergy_kw: inst_supplied,
        installed_recovered_exergy_kw: inst_received,
        installed_irreversibility_kw: inst_irrev,
        installed_rational_efficiency_pct: inst_eff,
        hot_exergy_cc,
        cold_exergy_cc,
        exergy_gcc,
        exchanger_rows,
    }
}
