//! Parametric Sensitivity Analysis (HINT Dialog 250) and
//! Process Modification Advisor (`Plus / Minus Principle`, Smith 2000 § 6.1).

use serde::{Deserialize, Serialize};

use crate::document::AnalysisSettings;
use crate::model::{Stream, StreamKind};
use crate::pinch::{PinchResult};
use crate::targeting::{evaluate_targets_with_settings, CostModel};

const EPS: f64 = 1e-6;

/// Parameter varied during parametric sensitivity analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SensitivityParameter {
    StreamSupplyTemp { stream_id: usize },
    StreamMcp { stream_id: usize },
    DtMin,
}

/// One evaluated point of a parametric sensitivity sweep.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SensitivityPoint {
    pub param_value: f64,
    pub q_hot_min: f64,
    pub q_cold_min: f64,
    pub t_pinch_hot: Option<f64>,
    pub area_min: f64,
    pub operating_cost: f64,
    pub capital_cost_annual: f64,
    pub total_annual_cost: f64,
}

/// Complete sensitivity sweep result with normalized local elasticities (`% / %`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SensitivityResult {
    pub parameter: SensitivityParameter,
    pub label: String,
    pub base_value: f64,
    pub points: Vec<SensitivityPoint>,
    /// Relative sensitivity `(ΔQ_H / Q_H) / (Δp / p)` across the sweep.
    pub elasticity_qh: f64,
    /// Relative sensitivity `(ΔQ_C / Q_C) / (Δp / p)` across the sweep.
    pub elasticity_qc: f64,
    /// Relative sensitivity `(ΔTAC / TAC) / (Δp / p)` across the sweep.
    pub elasticity_tac: f64,
}

/// Process modification suggestion for one stream according to the Plus/Minus Principle (`Smith 2000, § 6.1`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlusMinusHint {
    pub stream_id: usize,
    pub stream_name: String,
    pub kind: StreamKind,
    /// Position relative to pinch: `"Выше пинча"`, `"Ниже пинча"`, `"Пересекает пинч"`.
    pub region: String,
    /// Recommended load direction (`"+ΔH"` or `"-ΔH"`) and temperature shift (`ПГПГ`/`ПХПХ`).
    pub action: String,
    pub effect: String,
}

fn mutate_stream_for_sensitivity(
    streams: &[Stream],
    param: SensitivityParameter,
    val: f64,
) -> Vec<Stream> {
    let mut cloned = streams.to_vec();
    match param {
        SensitivityParameter::DtMin => {}
        SensitivityParameter::StreamSupplyTemp { stream_id } => {
            if let Some(s) = cloned.iter_mut().find(|s| s.id == stream_id)
                && s.points.len() == 2
                && !s.is_phase_change
            {
                let old_mcp = s.mcp().unwrap_or(0.0);
                let old_sign = if s.delta_h() < 0.0 { -1.0 } else { 1.0 };
                s.points[0].temperature = val;
                let new_dt = (s.points[1].temperature - val).abs();
                s.points[1].enthalpy = old_sign * old_mcp * new_dt;
            }
        }
        SensitivityParameter::StreamMcp { stream_id } => {
            if let Some(s) = cloned.iter_mut().find(|s| s.id == stream_id)
                && s.points.len() >= 2
                && !s.is_phase_change
            {
                let old_mcp = s.mcp().unwrap_or(1.0).max(EPS);
                let ratio = (val.max(1e-4)) / old_mcp;
                for pt in &mut s.points {
                    pt.enthalpy *= ratio;
                }
            }
        }
    }
    cloned
}

/// Runs a parametric sensitivity sweep (`2..=150` points, matching HINT Dialog 250).
#[allow(clippy::too_many_arguments)]
pub fn run_sensitivity(
    streams: &[Stream],
    dt_min: f64,
    cost: &CostModel,
    settings: &AnalysisSettings,
    parameter: SensitivityParameter,
    min_val: f64,
    max_val: f64,
    num_points: usize,
) -> Result<SensitivityResult, String> {
    if max_val <= min_val {
        return Err("Верхняя граница интервала должна быть строго больше нижней".to_string());
    }
    let n = num_points.clamp(2, 150);

    let (label, base_value) = match parameter {
        SensitivityParameter::DtMin => ("ΔT_min (K)".to_string(), dt_min),
        SensitivityParameter::StreamSupplyTemp { stream_id } => {
            let s = streams
                .iter()
                .find(|s| s.id == stream_id)
                .ok_or_else(|| format!("Поток {stream_id} не найден"))?;
            (format!("Поток {} ({}) — T_s", s.id, s.name), s.t_supply())
        }
        SensitivityParameter::StreamMcp { stream_id } => {
            let s = streams
                .iter()
                .find(|s| s.id == stream_id)
                .ok_or_else(|| format!("Поток {stream_id} не найден"))?;
            let mcp = s.mcp().ok_or_else(|| {
                format!("Поток {} изотермический (CP = ∞) — варьирование m·cp недоступно", s.id)
            })?;
            (format!("Поток {} ({}) — m·cp", s.id, s.name), mcp)
        }
    };

    let mut points = Vec::with_capacity(n);
    for i in 0..n {
        let frac = i as f64 / (n - 1) as f64;
        let v = min_val + frac * (max_val - min_val);
        let (eff_streams, eff_dt) = match parameter {
            SensitivityParameter::DtMin => (streams.to_vec(), v.max(0.5)),
            _ => (mutate_stream_for_sensitivity(streams, parameter, v), dt_min),
        };
        let t = evaluate_targets_with_settings(&eff_streams, eff_dt, cost, settings);
        points.push(SensitivityPoint {
            param_value: v,
            q_hot_min: t.q_hot_min,
            q_cold_min: t.q_cold_min,
            t_pinch_hot: t.t_pinch_hot,
            area_min: if settings.use_1_2_shells {
                t.area_1_2
            } else {
                t.area_min
            },
            operating_cost: t.operating_cost,
            capital_cost_annual: t.capital_cost_annual,
            total_annual_cost: t.total_annual_cost,
        });
    }

    let first = points.first().unwrap();
    let last = points.last().unwrap();
    let dp_rel = if base_value.abs() > EPS {
        (last.param_value - first.param_value) / base_value
    } else {
        1.0
    };
    let rel_elast = |y0: f64, y1: f64| -> f64 {
        let y_mid = 0.5 * (y0 + y1);
        if y_mid.abs() > EPS && dp_rel.abs() > EPS {
            ((y1 - y0) / y_mid) / dp_rel
        } else {
            0.0
        }
    };

    Ok(SensitivityResult {
        parameter,
        label,
        base_value,
        elasticity_qh: rel_elast(first.q_hot_min, last.q_hot_min),
        elasticity_qc: rel_elast(first.q_cold_min, last.q_cold_min),
        elasticity_tac: rel_elast(first.total_annual_cost, last.total_annual_cost),
        points,
    })
}

/// Evaluates the Plus/Minus Process Modification Principle (`Smith 2000, § 6.1, pp. 232–236`)
/// for every process stream relative to the primary Pinch.
pub fn analyze_plus_minus(streams: &[Stream], pinch: &PinchResult) -> Vec<PlusMinusHint> {
    let (Some(tp_h), Some(tp_c)) = (pinch.t_pinch_hot(), pinch.t_pinch_cold()) else {
        return Vec::new();
    };

    let mut hints = Vec::new();
    for s in streams {
        if s.duty() <= EPS {
            continue;
        }
        let t_max = s.t_supply().max(s.t_target());
        let t_min = s.t_supply().min(s.t_target());

        let (region, action, effect) = match s.kind() {
            StreamKind::Hot => {
                if t_min >= tp_h - EPS {
                    (
                        "Выше пинча",
                        "+ΔH (увеличить нагрузку) / ПГПГ (повысить T)",
                        "Снижает Q_H,min; повышение T уменьшает площадь ТОС.",
                    )
                } else if t_max <= tp_h + EPS {
                    (
                        "Ниже пинча",
                        "-ΔH (уменьшить) или сдвинуть выше T_pinch",
                        "Снижает Q_C,min; перенос выше пинча снижает ОДНОВРЕМЕННО Q_H,min и Q_C,min!",
                    )
                } else {
                    (
                        "Пересекает пинч",
                        "ПГПГ: поднять T_s / сместить нагрузку выше пинча",
                        "Увеличивает долю тепла выше пинча → снижает обе утилиты.",
                    )
                }
            }
            StreamKind::Cold => {
                if t_min >= tp_c - EPS {
                    (
                        "Выше пинча",
                        "-ΔH (уменьшить) или сдвинуть ниже T_pinch (ПХПХ)",
                        "Снижает Q_H,min; перенос ниже пинча (напр., снижение давления испарения) снижает ОДНОВРЕМЕННО Q_H,min и Q_C,min!",
                    )
                } else if t_max <= tp_c + EPS {
                    (
                        "Ниже пинча",
                        "+ΔH (увеличить нагрузку) / ПХПХ (понизить T)",
                        "Снижает Q_C,min; понижение T увеличивает движущую силу ΔT.",
                    )
                } else {
                    (
                        "Пересекает пинч",
                        "ПХПХ: понизить T_t / сместить нагрузку ниже пинча",
                        "Увеличивает поглощение тепла ниже пинча → снижает обе утилиты.",
                    )
                }
            }
        };

        hints.push(PlusMinusHint {
            stream_id: s.id,
            stream_name: s.name.clone(),
            kind: s.kind(),
            region: region.to_string(),
            action: action.to_string(),
            effect: effect.to_string(),
        });
    }
    hints
}
