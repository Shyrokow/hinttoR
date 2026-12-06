//! Retrofit Targeting (Area-Energy Curve `A(E)`, Area Efficiency `α`, Payback Period)
//! and Network Pinch Diagnostics (`Smith 2000, Ch. 7, pp. 265–317 & App. Г, p. 413`).

use serde::{Deserialize, Serialize};

use crate::document::AnalysisSettings;
use crate::hen::{ExchangerKind, HeatExchangerNetwork, NetworkEvaluation};
use crate::model::Stream;
use crate::targeting::{sweep_dt_min_with_settings, CostModel};

const EPS: f64 = 1e-6;

/// Recommended area-efficiency projection model (`Smith 2000, p. 273 & p. 413`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlphaModelKind {
    /// Constant area efficiency `α = A_target / A_existing` (valid when `α >= 0.85`).
    ConstantAlpha,
    /// Incremental area efficiency `Δα = 1.0` for newly added area (recommended when `α < 0.85`).
    IncrementalAlpha,
}

/// One point on the Retrofit Area-Energy & Payback targeting curve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetrofitCurvePoint {
    pub dt_min: f64,
    /// Target hot utility energy consumption `E` (kW).
    pub energy_kw: f64,
    /// Ideal Bath target area `A_target(E)` (`m²`).
    pub target_area_m2: f64,
    /// Projected total area under constant-`α` model (`m²`).
    pub area_const_alpha_m2: f64,
    /// Projected total area under incremental-`α` model (`m²`).
    pub area_inc_alpha_m2: f64,
    /// Energy savings `ΔE = E_existing - E` (kW, `>= 0`).
    pub energy_savings_kw: f64,
    /// Annual utility cost savings (`$/yr`).
    pub annual_savings_usd: f64,
    /// Incremental investment required for `ΔA` (`$`).
    pub investment_usd: f64,
    /// Simple payback period `τ = I / ΔC_energy` (years, `None` if no savings).
    pub payback_years: Option<f64>,
}

/// Structural modification category for overcoming a Network Pinch (`Smith 2000, § 7.4.5`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StructuralModKind {
    Resequencing,
    Repiping,
    AddingNewMatch,
    StreamSplitting,
}

/// One diagnosed limiting exchanger (Network Pinch candidate) and modification hint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetworkPinchLimitingMatch {
    pub exchanger_id: usize,
    pub name: String,
    pub min_approach_dt: f64,
    pub duty_kw: f64,
    pub t_hot_pinch_side: f64,
    pub t_cold_pinch_side: f64,
}

/// Actionable structural modification suggestion for Network Pinch resolution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetrofitRecommendation {
    pub kind: StructuralModKind,
    pub priority: u8,
    pub title: String,
    pub detail: String,
}

/// Complete Retrofit Targeting & Network Pinch diagnostic output.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetrofitAnalysisResult {
    /// Existing plant hot utility `E_existing` (kW).
    pub existing_energy_kw: f64,
    /// Existing plant total heat transfer area `A_existing` (`m²`).
    pub existing_area_m2: f64,
    /// Ideal target area at `E_existing` (`m²`).
    pub target_area_at_existing_e: f64,
    /// Area efficiency `α = A_target(E_existing) / A_existing` (capped at `<= 1.2`).
    pub area_efficiency_alpha: f64,
    /// Recommended projection model (`ConstantAlpha` vs `IncrementalAlpha` if `α < 0.85`).
    pub recommended_alpha_model: AlphaModelKind,
    /// Maximum theoretical energy savings at `ΔT_min` of the project (kW).
    pub potential_savings_kw: f64,
    /// Target vs projected curves ordered by increasing `ΔT_min`.
    pub curve: Vec<RetrofitCurvePoint>,
    /// Exchangers currently pinching the network topology (smallest approach `ΔT`).
    pub network_pinch_matches: Vec<NetworkPinchLimitingMatch>,
    /// True if the detected Network Pinch temperature coincides closely with the Process Pinch
    /// (Smith § 7.4.7 heuristic: stream splitting is economically preferred).
    pub network_pinch_matches_process_pinch: bool,
    pub recommendations: Vec<RetrofitRecommendation>,
}

/// Interpolates ideal target area `A_target(E)` from a monotonically swept Area-Energy curve.
fn interp_area_at_energy(pts: &[(f64, f64)], e: f64) -> f64 {
    if pts.is_empty() {
        return 0.0;
    }
    // Sort ascending by energy E
    let mut sorted = pts.to_vec();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));

    if e <= sorted.first().unwrap().0 {
        return sorted.first().unwrap().1;
    }
    if e >= sorted.last().unwrap().0 {
        return sorted.last().unwrap().1;
    }
    for w in sorted.windows(2) {
        let (e0, a0) = w[0];
        let (e1, a1) = w[1];
        if e >= e0 - EPS && e <= e1 + EPS {
            let de = e1 - e0;
            if de.abs() < EPS {
                return 0.5 * (a0 + a1);
            }
            let frac = ((e - e0) / de).clamp(0.0, 1.0);
            return a0 + frac * (a1 - a0);
        }
    }
    sorted.last().unwrap().1
}

/// Runs Retrofit Area-Energy Targeting (`α` efficiency & payback) and Network Pinch diagnostics.
pub fn analyze_retrofit(
    streams: &[Stream],
    cost: &CostModel,
    settings: &AnalysisSettings,
    hen: &HeatExchangerNetwork,
    hen_eval: &NetworkEvaluation,
) -> RetrofitAnalysisResult {
    let sweep = sweep_dt_min_with_settings(streams, 2.0, 60.0, 30, cost, settings);
    let ea_pairs: Vec<(f64, f64)> = sweep
        .iter()
        .map(|s| {
            let area = if settings.use_1_2_shells {
                s.area_1_2
            } else {
                s.area_min
            };
            (s.q_hot_min, area)
        })
        .collect();

    // Determine existing plant operating point (E_existing, A_existing)
    let fallback_e = if hen_eval.total_hot_utility > EPS {
        hen_eval.total_hot_utility
    } else {
        (hen_eval.pinch.q_hot_min * 1.25).max(hen_eval.pinch.q_hot_min + 50.0)
    };
    let existing_energy_kw = settings.existing_hot_utility_kw.unwrap_or(fallback_e);

    let target_area_at_existing_e = interp_area_at_energy(&ea_pairs, existing_energy_kw);

    let fallback_a = if hen_eval.total_area > EPS {
        hen_eval.total_area
    } else {
        (target_area_at_existing_e / 0.80).max(10.0)
    };
    let existing_area_m2 = settings.existing_area_m2.unwrap_or(fallback_a).max(EPS);

    let area_efficiency_alpha = (target_area_at_existing_e / existing_area_m2).clamp(0.1, 1.5);
    let recommended_alpha_model = if area_efficiency_alpha < 0.85 {
        AlphaModelKind::IncrementalAlpha
    } else {
        AlphaModelKind::ConstantAlpha
    };

    let c_hot = cost.hot_utility.map(|u| u.unit_cost).unwrap_or(80.0);
    let c_cold = cost.cold_utility.map(|u| u.unit_cost).unwrap_or(15.0);
    let combined_unit_energy_cost = c_hot + c_cold;

    let mut curve = Vec::with_capacity(sweep.len());
    for s in &sweep {
        let target_area_m2 = if settings.use_1_2_shells {
            s.area_1_2
        } else {
            s.area_min
        };
        let energy_savings_kw = (existing_energy_kw - s.q_hot_min).max(0.0);
        let annual_savings_usd = energy_savings_kw * combined_unit_energy_cost;

        let delta_target_area = (target_area_m2 - target_area_at_existing_e).max(0.0);
        let added_const = delta_target_area / area_efficiency_alpha.max(0.1);
        let added_inc = delta_target_area; // Δα = 1.0

        let area_const_alpha_m2 = existing_area_m2 + added_const;
        let area_inc_alpha_m2 = existing_area_m2 + added_inc;

        let added_used = match recommended_alpha_model {
            AlphaModelKind::ConstantAlpha => added_const,
            AlphaModelKind::IncrementalAlpha => added_inc,
        };

        // Incremental capital investment for added retrofit area (assume 1–2 new/expanded units)
        let n_added = (added_used / settings.max_shell_area.max(100.0)).ceil().max(1.0) as usize;
        let investment_usd = if added_used > EPS {
            cost.capital_cost(added_used, n_added)
        } else {
            0.0
        };
        let payback_years = if annual_savings_usd > EPS && investment_usd > EPS {
            Some(investment_usd / annual_savings_usd)
        } else {
            None
        };

        curve.push(RetrofitCurvePoint {
            dt_min: s.dt_min,
            energy_kw: s.q_hot_min,
            target_area_m2,
            area_const_alpha_m2,
            area_inc_alpha_m2,
            energy_savings_kw,
            annual_savings_usd,
            investment_usd,
            payback_years,
        });
    }

    // Network Pinch Diagnostics on current HEN
    let mut recup_approaches: Vec<NetworkPinchLimitingMatch> = hen
        .exchangers
        .iter()
        .zip(hen_eval.exchangers.iter())
        .filter(|(hx, _)| hx.kind() == ExchangerKind::Recuperative)
        .map(|(hx, res)| {
            let (min_dt, th_p, tc_p) = if res.dt_hot_end <= res.dt_cold_end {
                (res.dt_hot_end, hx.t_hot_in, hx.t_cold_out)
            } else {
                (res.dt_cold_end, hx.t_hot_out, hx.t_cold_in)
            };
            NetworkPinchLimitingMatch {
                exchanger_id: hx.id,
                name: hx.name.clone(),
                min_approach_dt: min_dt,
                duty_kw: hx.duty,
                t_hot_pinch_side: th_p,
                t_cold_pinch_side: tc_p,
            }
        })
        .collect();

    recup_approaches.sort_by(|a, b| a.min_approach_dt.total_cmp(&b.min_approach_dt));
    let min_net_dt = recup_approaches
        .first()
        .map(|m| m.min_approach_dt)
        .unwrap_or(f64::INFINITY);
    let network_pinch_matches: Vec<NetworkPinchLimitingMatch> = recup_approaches
        .into_iter()
        .filter(|m| (m.min_approach_dt - min_net_dt).abs() <= 2.0)
        .take(4)
        .collect();

    let process_pinch_hot = hen_eval.pinch.t_pinch_hot();
    let network_pinch_matches_process_pinch = match (process_pinch_hot, network_pinch_matches.first()) {
        (Some(tp_h), Some(np)) => (np.t_hot_pinch_side - tp_h).abs() <= 3.0,
        _ => false,
    };

    let mut recommendations = Vec::new();
    if network_pinch_matches_process_pinch {
        recommendations.push(RetrofitRecommendation {
            kind: StructuralModKind::StreamSplitting,
            priority: 1,
            title: "Расщепление потоков (эвристика Смита § 7.4.7)".into(),
            detail: "Сетевой пинч совпадает с процессным пинчем — разделение массового расхода (CP) в зоне пинча экономически наиболее эффективно.".into(),
        });
    }
    if hen_eval.total_cross_pinch_heat > 1.0 {
        recommendations.push(RetrofitRecommendation {
            kind: StructuralModKind::Repiping,
            priority: 1,
            title: "Переобвязка / устранение переноса через пинч".into(),
            detail: format!(
                "В текущей сети переносится {:.1} кВт через пинч. Переподключение этих ТО снизит одновременно Q_H и Q_C.",
                hen_eval.total_cross_pinch_heat
            ),
        });
    }
    recommendations.push(RetrofitRecommendation {
        kind: StructuralModKind::Resequencing,
        priority: 2,
        title: "Перестановка последовательности ТО (Resequencing)".into(),
        detail: "Поменяйте порядок существующих ТО на потоках, чтобы перенести теплоту из-под сетевого пинча в область выше сетевого пинча без покупки новых аппаратов.".into(),
    });
    recommendations.push(RetrofitRecommendation {
        kind: StructuralModKind::AddingNewMatch,
        priority: 3,
        title: "Добавление нового рекуперативного ТО".into(),
        detail: "Установите новую связь через сетевой пинч, если перестановка и переобвязка исчерпали структурный предел рекуперации R_max.".into(),
    });

    let potential_savings_kw = (existing_energy_kw - hen_eval.pinch.q_hot_min).max(0.0);

    RetrofitAnalysisResult {
        existing_energy_kw,
        existing_area_m2,
        target_area_at_existing_e,
        area_efficiency_alpha,
        recommended_alpha_model,
        potential_savings_kw,
        curve,
        network_pinch_matches,
        network_pinch_matches_process_pinch,
        recommendations,
    }
}
