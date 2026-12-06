//! Multiple utility levels, Utilities Grand Composite Curve (UGCC),
//! automatic utility fitting against the Process GCC (`Utilities -> Combine`),
//! Utility Pinch detection, and Furnace thermal efficiency modeling (Smith 2000 Ch. 5).

use serde::{Deserialize, Serialize};

use crate::hen::{Utility, UtilityKind};
use crate::pinch::{CurvePoint, PinchResult};

const EPS: f64 = 1e-6;

/// Allocated heat load for one external utility level on the GCC.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UtilityAllocation {
    pub utility_id: usize,
    pub name: String,
    pub kind: UtilityKind,
    pub t_supply: f64,
    pub t_target: f64,
    /// Shifted temperature level on the GCC (`T_u - ΔT_min/2` for hot, `+ΔT_min/2` for cold).
    pub t_shifted_high: f64,
    pub t_shifted_low: f64,
    /// Assigned heat load (kW).
    pub assigned_duty_kw: f64,
    /// Maximum thermodynamic load achievable at this utility's temperature level (kW).
    pub max_feasible_duty_kw: f64,
    /// Annual operating cost for this utility (`assigned_duty_kw * unit_cost`, `$/yr`).
    pub annual_cost: f64,
}

/// Detected Utility Pinch where an intermediate utility level touches the Process GCC.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UtilityPinch {
    pub utility_id: usize,
    pub utility_name: String,
    pub kind: UtilityKind,
    pub t_shifted: f64,
    pub t_hot_actual: f64,
    pub t_cold_actual: f64,
}

/// Result of multi-level utility combination & fitting on the Process GCC.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UtilityPlacementResult {
    pub allocations: Vec<UtilityAllocation>,
    pub utility_pinches: Vec<UtilityPinch>,
    /// Hot utility staircase curve `(H, T*)` plotted against the sink (above-pinch) GCC.
    pub ugcc_hot_curve: Vec<CurvePoint>,
    /// Cold utility staircase curve `(H, T*)` plotted against the source (below-pinch) GCC.
    pub ugcc_cold_curve: Vec<CurvePoint>,
    pub total_hot_covered: f64,
    pub total_cold_covered: f64,
    pub uncovered_hot: f64,
    pub uncovered_cold: f64,
    pub total_annual_utility_cost: f64,
    pub fully_covered: bool,
}

/// Furnace flue-gas model on GCC (`Smith 2000, § 5.6, pp. 196–198`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FurnaceEvaluation {
    /// Adiabatic flame temperature `T_teor`.
    pub t_adiabatic: f64,
    /// Effective stack temperature `T_stack = max(T_pinch* + ΔT_fg, T_acid_dew)`.
    pub t_stack: f64,
    /// Flue gas heat capacity flowrate `CP_fg = Q_H,min / (T_adiabatic - T_stack)` (`kW/K`).
    pub cp_flue_gas: f64,
    /// Total fuel fired `Q_fuel = CP_fg * (T_adiabatic - T_ambient)` (`kW`).
    pub q_fuel_kw: f64,
    /// Stack heat loss `Q_loss = CP_fg * (T_stack - T_ambient)` (`kW`).
    pub q_stack_loss_kw: f64,
    /// Furnace thermal efficiency `Q_H,min / Q_fuel * 100%`.
    pub thermal_efficiency_pct: f64,
}

/// Evaluates minimum net GCC enthalpy `H` strictly at or below `t_star` on the sink profile
/// (above pinch) — i.e., maximum heat load that a hot utility at temperature `t_star` can supply
/// without violating the 2nd Law / `ΔT_min`.
fn max_hot_utility_at_tstar(gcc_above: &[CurvePoint], t_star: f64) -> f64 {
    if gcc_above.is_empty() {
        return 0.0;
    }
    let top_t = gcc_above.first().unwrap().temperature;
    let bot_t = gcc_above.last().unwrap().temperature;
    if t_star < bot_t - EPS {
        return 0.0;
    }
    if t_star >= top_t - EPS {
        return gcc_above.first().unwrap().enthalpy;
    }

    // Running minimum of H from the point `t_star` down to the top? No:
    // Going from top (high T*) down to pinch (low T*), any hot utility placed at `t_star`
    // can only supply up to `min { H(T) : T_pinch <= T <= t_star }`... wait:
    // On GCC above pinch, `H` increases monotonically (on the net envelope) as T* rises from pinch to top!
    // Specifically, a hot utility at `t_star` supplies heat BELOW `t_star` down to the pinch,
    // so its load cannot exceed `H_env(t_star) = min_{T >= t_star} H_gcc(T)`!
    let mut min_h = f64::INFINITY;
    for pair in gcc_above.windows(2) {
        let (p0, p1) = (pair[0], pair[1]); // p0.temperature >= p1.temperature
        if p0.temperature >= t_star - EPS {
            min_h = min_h.min(p0.enthalpy);
        }
        if p0.temperature >= t_star - EPS && p1.temperature <= t_star + EPS {
            let dt = p0.temperature - p1.temperature;
            let h_at = if dt.abs() < EPS {
                p0.enthalpy.min(p1.enthalpy)
            } else {
                let frac = ((p0.temperature - t_star) / dt).clamp(0.0, 1.0);
                p0.enthalpy + frac * (p1.enthalpy - p0.enthalpy)
            };
            min_h = min_h.min(h_at);
            break;
        }
    }
    if min_h.is_finite() {
        min_h.max(0.0)
    } else {
        0.0
    }
}

/// Evaluates maximum heat load that a cold utility at shifted temperature `t_star` can absorb
/// on the source profile (below pinch) without violating `ΔT_min`.
/// Cold utility at `t_star` removes heat ABOVE `t_star` down to `t_star`, limited by `min_{T <= t_star} H_gcc(T)`.
fn max_cold_utility_at_tstar(gcc_below: &[CurvePoint], t_star: f64) -> f64 {
    if gcc_below.is_empty() {
        return 0.0;
    }
    let top_t = gcc_below.first().unwrap().temperature;
    let bot_t = gcc_below.last().unwrap().temperature;
    if t_star > top_t + EPS {
        return 0.0;
    }
    if t_star <= bot_t + EPS {
        return gcc_below.last().unwrap().enthalpy;
    }

    let mut min_h = f64::INFINITY;
    for pair in gcc_below.windows(2).rev() {
        let (p0, p1) = (pair[0], pair[1]); // p0.temperature >= p1.temperature
        if p1.temperature <= t_star + EPS {
            min_h = min_h.min(p1.enthalpy);
        }
        if p0.temperature >= t_star - EPS && p1.temperature <= t_star + EPS {
            let dt = p0.temperature - p1.temperature;
            let h_at = if dt.abs() < EPS {
                p0.enthalpy.min(p1.enthalpy)
            } else {
                let frac = ((p0.temperature - t_star) / dt).clamp(0.0, 1.0);
                p0.enthalpy + frac * (p1.enthalpy - p0.enthalpy)
            };
            min_h = min_h.min(h_at);
            break;
        }
    }
    if min_h.is_finite() {
        min_h.max(0.0)
    } else {
        0.0
    }
}

/// Fits multiple hot and cold utility levels against the Process GCC following Smith (2000, Ch. 5):
/// - Hot utilities are maximized starting from the **lowest temperature** (typically cheapest LP/MP steam) upward.
/// - Cold utilities are maximized starting from the **highest temperature** (cooling water before refrigeration) downward.
/// - Any intermediate utility hitting its GCC thermodynamic limit creates a **Utility Pinch**.
pub fn fit_utilities_to_gcc(pinch: &PinchResult, utilities: &[Utility]) -> UtilityPlacementResult {
    let half_dt = pinch.dt_min / 2.0;
    let gcc = &pinch.grand_composite_curve;

    let pinch_idx = if let Some(tp) = pinch.pinch_temperatures_shifted.first().copied() {
        gcc.iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                ((a.temperature - tp).abs() + a.enthalpy)
                    .total_cmp(&((b.temperature - tp).abs() + b.enthalpy))
            })
            .map(|(i, _)| i)
            .unwrap_or(0)
    } else if pinch.q_hot_min > EPS && pinch.q_cold_min <= EPS {
        gcc.len().saturating_sub(1)
    } else {
        0
    };

    let gcc_above = if !gcc.is_empty() {
        &gcc[0..=pinch_idx]
    } else {
        &[]
    };
    let gcc_below = if pinch_idx < gcc.len() {
        &gcc[pinch_idx..]
    } else {
        &[]
    };

    let mut hot_utils: Vec<&Utility> = utilities
        .iter()
        .filter(|u| u.kind == UtilityKind::Hot)
        .collect();
    // Lowest-T hot utility first (maximize cheapest intermediate steam before HP steam / furnace).
    hot_utils.sort_by(|a, b| {
        a.t_supply
            .min(a.t_target)
            .total_cmp(&b.t_supply.min(b.t_target))
    });

    let mut cold_utils: Vec<&Utility> = utilities
        .iter()
        .filter(|u| u.kind == UtilityKind::Cold)
        .collect();
    // Highest-T cold utility first (maximize cooling water before expensive refrigeration).
    cold_utils.sort_by(|a, b| {
        b.t_supply
            .max(b.t_target)
            .total_cmp(&a.t_supply.max(a.t_target))
    });

    let mut allocations = Vec::new();
    let mut utility_pinches = Vec::new();

    // Hot utility staircase
    let mut ugcc_hot_curve = Vec::new();
    let mut hot_cumulative = 0.0_f64;
    for (idx, u) in hot_utils.iter().enumerate() {
        let t_hi_star = u.t_supply.max(u.t_target) - half_dt;
        let t_lo_star = u.t_supply.min(u.t_target) - half_dt;
        // Conservative limiting shifted temp for isothermal or sensible heating utility
        let max_cum = max_hot_utility_at_tstar(gcc_above, t_lo_star).min(pinch.q_hot_min);
        let avail = (max_cum - hot_cumulative).max(0.0);
        let assigned = avail;

        if assigned > EPS {
            ugcc_hot_curve.push(CurvePoint {
                enthalpy: hot_cumulative,
                temperature: t_lo_star,
            });
            hot_cumulative += assigned;
            ugcc_hot_curve.push(CurvePoint {
                enthalpy: hot_cumulative,
                temperature: t_hi_star,
            });

            // Intermediate hot utility that touches the GCC before reaching Q_H,min creates a Utility Pinch.
            let is_last = idx + 1 == hot_utils.len();
            if !is_last && hot_cumulative < pinch.q_hot_min - 1e-3 {
                utility_pinches.push(UtilityPinch {
                    utility_id: u.id,
                    utility_name: u.name.clone(),
                    kind: UtilityKind::Hot,
                    t_shifted: t_lo_star,
                    t_hot_actual: t_lo_star + half_dt,
                    t_cold_actual: t_lo_star - half_dt,
                });
            }
        }

        allocations.push(UtilityAllocation {
            utility_id: u.id,
            name: u.name.clone(),
            kind: UtilityKind::Hot,
            t_supply: u.t_supply,
            t_target: u.t_target,
            t_shifted_high: t_hi_star,
            t_shifted_low: t_lo_star,
            assigned_duty_kw: assigned,
            max_feasible_duty_kw: avail,
            annual_cost: assigned * u.unit_cost,
        });
    }

    // Cold utility staircase
    let mut ugcc_cold_curve = Vec::new();
    let mut cold_cumulative = 0.0_f64;
    for (idx, u) in cold_utils.iter().enumerate() {
        let t_hi_star = u.t_supply.max(u.t_target) + half_dt;
        let t_lo_star = u.t_supply.min(u.t_target) + half_dt;
        let max_cum = max_cold_utility_at_tstar(gcc_below, t_hi_star).min(pinch.q_cold_min);
        let avail = (max_cum - cold_cumulative).max(0.0);
        let assigned = avail;

        if assigned > EPS {
            ugcc_cold_curve.push(CurvePoint {
                enthalpy: cold_cumulative,
                temperature: t_hi_star,
            });
            cold_cumulative += assigned;
            ugcc_cold_curve.push(CurvePoint {
                enthalpy: cold_cumulative,
                temperature: t_lo_star,
            });

            let is_last = idx + 1 == cold_utils.len();
            if !is_last && cold_cumulative < pinch.q_cold_min - 1e-3 {
                utility_pinches.push(UtilityPinch {
                    utility_id: u.id,
                    utility_name: u.name.clone(),
                    kind: UtilityKind::Cold,
                    t_shifted: t_hi_star,
                    t_hot_actual: t_hi_star + half_dt,
                    t_cold_actual: t_hi_star - half_dt,
                });
            }
        }

        allocations.push(UtilityAllocation {
            utility_id: u.id,
            name: u.name.clone(),
            kind: UtilityKind::Cold,
            t_supply: u.t_supply,
            t_target: u.t_target,
            t_shifted_high: t_hi_star,
            t_shifted_low: t_lo_star,
            assigned_duty_kw: assigned,
            max_feasible_duty_kw: avail,
            annual_cost: assigned * u.unit_cost,
        });
    }

    let uncovered_hot = (pinch.q_hot_min - hot_cumulative).max(0.0);
    let uncovered_cold = (pinch.q_cold_min - cold_cumulative).max(0.0);
    let total_annual_utility_cost: f64 = allocations.iter().map(|a| a.annual_cost).sum();

    UtilityPlacementResult {
        allocations,
        utility_pinches,
        ugcc_hot_curve,
        ugcc_cold_curve,
        total_hot_covered: hot_cumulative,
        total_cold_covered: cold_cumulative,
        uncovered_hot,
        uncovered_cold,
        total_annual_utility_cost,
        fully_covered: uncovered_hot <= 1e-2 && uncovered_cold <= 1e-2,
    }
}

/// Evaluates fired heater / furnace fuel consumption and thermal efficiency (`Smith 2000, § 5.6`).
pub fn evaluate_furnace(
    q_hot_min: f64,
    t_adiabatic: f64,
    t_acid_dew_point: f64,
    t_pinch_shifted: f64,
    dt_shift_flue_gas: f64,
    t_ambient: f64,
) -> Result<FurnaceEvaluation, String> {
    let t_stack = (t_pinch_shifted + dt_shift_flue_gas).max(t_acid_dew_point);
    if t_adiabatic <= t_stack + EPS {
        return Err("Адиабатическая температура горения должна превышать температуру уходящих газов".to_string());
    }
    let cp_fg = q_hot_min / (t_adiabatic - t_stack);
    let q_fuel = cp_fg * (t_adiabatic - t_ambient);
    let q_loss = cp_fg * (t_stack - t_ambient);
    let eff = if q_fuel > EPS {
        (q_hot_min / q_fuel) * 100.0
    } else {
        0.0
    };

    Ok(FurnaceEvaluation {
        t_adiabatic,
        t_stack,
        cp_flue_gas: cp_fg,
        q_fuel_kw: q_fuel,
        q_stack_loss_kw: q_loss,
        thermal_efficiency_pct: eff,
    })
}
