//! Thermal heat transfer correlations (all 10 HINT 2.2 `Nu/h` correlations),
//! overall heat transfer coefficient `U` with wall & fouling resistances (refinery steam-generator method),
//! and analytical 1-2 shell-and-tube `F_T` & shell count formulas (Ahmad & Smith, 2000).

use serde::{Deserialize, Serialize};

use crate::model::PhysicalProperties;
use crate::targeting::lmtd;

const EPS: f64 = 1e-9;

/// All 10 heat transfer coefficient correlations extracted from HINT 2.2 (`CHEst1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HtcCorrelation {
    /// 0: `Nu = 0.023 * Re^0.8 * Pr^0.33`
    ForcedConvectionInsideTube,
    /// 1: `Nu = 0.26 * Re^0.6 * Pr^0.3`
    ForcedConvectionOutsideTube,
    /// 2: `Nu = 0.021 * Re^0.8 * Pr^0.43 * (1 + (rho_l / rho_v)^0.5) / 2`
    CondensationInsideTube,
    /// 3: `h = 0.00122 * (k_l^0.79 * Cp_l^0.45 * rho_l^0.49) / (sigma^0.5 * mu_l^0.29 * Hv^0.24 * rho_v^0.24)`
    Boiling,
    /// 4: `Nu = 0.134 * Re^0.681 * Pr^0.33 * ((p_f - t_f) / l_f)^0.2 * (p_f / t_f)^0.1134`
    FinnedHeatExchanger,
    /// 5: `Nu = 0.26 * Re^0.65 * Pr^0.4`
    PlateHeatExchanger,
    /// 6: `Nu = 0.031 * Re * Pr * (D_o / D_i)^0.15`
    ConcentricTubes,
    /// 7: `Nu = 0.023 * Re^0.8 * Pr^0.4 * (1 + 3.5 * D / D_c)`
    ForcedConvectionInsideCoil,
    /// 8: `Nu = 0.9 * Re^0.62 * Pr^0.33`
    ForcedConvectionOutsideCoil,
    /// 9: `Nu = 0.36 * Re^0.67 * Pr^0.33`
    JacketedVessel,
}

impl HtcCorrelation {
    pub fn all() -> [Self; 10] {
        [
            Self::ForcedConvectionInsideTube,
            Self::ForcedConvectionOutsideTube,
            Self::CondensationInsideTube,
            Self::Boiling,
            Self::FinnedHeatExchanger,
            Self::PlateHeatExchanger,
            Self::ConcentricTubes,
            Self::ForcedConvectionInsideCoil,
            Self::ForcedConvectionOutsideCoil,
            Self::JacketedVessel,
        ]
    }

    pub fn from_index(idx: usize) -> Option<Self> {
        Self::all().get(idx).copied()
    }

    pub fn label_ru(self) -> &'static str {
        match self {
            Self::ForcedConvectionInsideTube => "Вынужденная конвекция внутри трубы",
            Self::ForcedConvectionOutsideTube => "Вынужденная конвекция снаружи трубы",
            Self::CondensationInsideTube => "Конденсация внутри трубы",
            Self::Boiling => "Кипение (корреляция Форстера–Зубера)",
            Self::FinnedHeatExchanger => "Оребрённый теплообменник",
            Self::PlateHeatExchanger => "Пластинчатый теплообменник",
            Self::ConcentricTubes => "Труба в трубе (кольцевой канал)",
            Self::ForcedConvectionInsideCoil => "Вынужденная конвекция внутри змеевика",
            Self::ForcedConvectionOutsideCoil => "Вынужденная конвекция снаружи змеевика",
            Self::JacketedVessel => "Аппарат с рубашкой и мешалкой",
        }
    }

    pub fn formula(self) -> &'static str {
        match self {
            Self::ForcedConvectionInsideTube => "Nu = 0.023 * Re^0.8 * Pr^0.33",
            Self::ForcedConvectionOutsideTube => "Nu = 0.26 * Re^0.6 * Pr^0.3",
            Self::CondensationInsideTube => "Nu = 0.021 * Re^0.8 * Pr^0.43 * (1 + (ρL/ρV)^0.5) / 2",
            Self::Boiling => {
                "h = 0.00122 * (k^0.79 * Cp^0.45 * ρL^0.49) / (σ^0.5 * μ^0.29 * Hv^0.24 * ρV^0.24)"
            }
            Self::FinnedHeatExchanger => {
                "Nu = 0.134 * Re^0.681 * Pr^0.33 * ((pF - tF)/lF)^0.2 * (pF/tF)^0.1134"
            }
            Self::PlateHeatExchanger => "Nu = 0.26 * Re^0.65 * Pr^0.4",
            Self::ConcentricTubes => "Nu = 0.031 * Re * Pr * (Do/Di)^0.15",
            Self::ForcedConvectionInsideCoil => "Nu = 0.023 * Re^0.8 * Pr^0.4 * (1 + 3.5 * D/Dc)",
            Self::ForcedConvectionOutsideCoil => "Nu = 0.9 * Re^0.62 * Pr^0.33",
            Self::JacketedVessel => "Nu = 0.36 * Re^0.67 * Pr^0.33",
        }
    }
}

/// Result of film heat transfer coefficient estimation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HtcEstimate {
    pub correlation: HtcCorrelation,
    pub label: String,
    pub formula: String,
    pub re: Option<f64>,
    pub pr: Option<f64>,
    pub nu: Option<f64>,
    /// Film coefficient in SI `W / (m²·K)`.
    pub h_w_m2k: f64,
    /// Film coefficient in HINT units `kW / (m²·K)`.
    pub h_kw_m2k: f64,
}

/// Estimates film heat transfer coefficient `h` using one of HINT 2.2's 10 correlations.
pub fn estimate_film_h(corr: HtcCorrelation, p: &PhysicalProperties) -> Result<HtcEstimate, String> {
    let k = p.thermal_conductivity;
    let mu = p.viscosity;
    let cp = p.heat_capacity;
    if k <= EPS || mu <= EPS || cp <= EPS {
        return Err("k, μ и Cp должны быть строго положительными".to_string());
    }
    let pr = cp * mu / k;

    let (re_opt, pr_opt, nu_opt, h_w) = match corr {
        HtcCorrelation::ForcedConvectionInsideTube => {
            if p.density <= EPS || p.velocity <= EPS || p.tube_diameter <= EPS {
                return Err("Требуются ρ, u, D > 0".to_string());
            }
            let re = p.density * p.velocity * p.tube_diameter / mu;
            let nu = 0.023 * re.powf(0.8) * pr.powf(0.33);
            let h = nu * k / p.tube_diameter;
            (Some(re), Some(pr), Some(nu), h)
        }
        HtcCorrelation::ForcedConvectionOutsideTube => {
            if p.density <= EPS || p.velocity <= EPS || p.tube_diameter <= EPS {
                return Err("Требуются ρ, u, D > 0".to_string());
            }
            let re = p.density * p.velocity * p.tube_diameter / mu;
            let nu = 0.26 * re.powf(0.6) * pr.powf(0.3);
            let h = nu * k / p.tube_diameter;
            (Some(re), Some(pr), Some(nu), h)
        }
        HtcCorrelation::CondensationInsideTube => {
            if p.liquid_density <= EPS
                || p.vapour_density <= EPS
                || p.velocity <= EPS
                || p.tube_diameter <= EPS
            {
                return Err("Требуются ρL, ρV, u, D > 0".to_string());
            }
            let re = p.liquid_density * p.velocity * p.tube_diameter / mu;
            let nu = 0.021
                * re.powf(0.8)
                * pr.powf(0.43)
                * (1.0 + (p.liquid_density / p.vapour_density).sqrt())
                * 0.5;
            let h = nu * k / p.tube_diameter;
            (Some(re), Some(pr), Some(nu), h)
        }
        HtcCorrelation::Boiling => {
            if p.liquid_density <= EPS
                || p.vapour_density <= EPS
                || p.surface_tension <= EPS
                || p.heat_of_vaporization <= EPS
            {
                return Err("Требуются ρL, ρV, σ, Hv > 0".to_string());
            }
            // Forster-Zuber style correlation stored in HINT (returns W/(m²·K) scaled to ~10^3..10^4).
            // Note: in HINT the ∆T^0.24 ∆P^0.75 superheat multiplier is normalized into the base estimate.
            let num = k.powf(0.79) * cp.powf(0.45) * p.liquid_density.powf(0.49);
            let den = p.surface_tension.powf(0.5)
                * mu.powf(0.29)
                * p.heat_of_vaporization.powf(0.24)
                * p.vapour_density.powf(0.24);
            let h = 0.00122 * num / den;
            (None, Some(pr), None, h)
        }
        HtcCorrelation::FinnedHeatExchanger => {
            if p.density <= EPS
                || p.velocity <= EPS
                || p.tube_diameter <= EPS
                || p.fin_height <= EPS
                || p.fin_thickness <= EPS
                || p.fin_pitch <= p.fin_thickness + EPS
            {
                return Err("Требуются ρ, u, D, lF, tF > 0 и pF > tF".to_string());
            }
            let re = p.density * p.velocity * p.tube_diameter / mu;
            let nu = 0.134
                * re.powf(0.681)
                * pr.powf(0.33)
                * ((p.fin_pitch - p.fin_thickness) / p.fin_height).powf(0.2)
                * (p.fin_pitch / p.fin_thickness).powf(0.1134);
            let h = nu * k / p.tube_diameter;
            (Some(re), Some(pr), Some(nu), h)
        }
        HtcCorrelation::PlateHeatExchanger => {
            if p.density <= EPS || p.velocity <= EPS || p.plate_pitch <= EPS {
                return Err("Требуются ρ, u, PP > 0".to_string());
            }
            let d_eq = 2.0 * p.plate_pitch;
            let re = p.density * p.velocity * d_eq / mu;
            let nu = 0.26 * re.powf(0.65) * pr.powf(0.4);
            let h = nu * k / d_eq;
            (Some(re), Some(pr), Some(nu), h)
        }
        HtcCorrelation::ConcentricTubes => {
            if p.density <= EPS
                || p.velocity <= EPS
                || p.inside_diameter <= EPS
                || p.outside_diameter <= p.inside_diameter + EPS
            {
                return Err("Требуются ρ, u, Di > 0 и Do > Di".to_string());
            }
            let d_h = p.outside_diameter - p.inside_diameter;
            let re = p.density * p.velocity * d_h / mu;
            let nu = 0.031 * re * pr * (p.outside_diameter / p.inside_diameter).powf(0.15);
            let h = nu * k / d_h;
            (Some(re), Some(pr), Some(nu), h)
        }
        HtcCorrelation::ForcedConvectionInsideCoil => {
            if p.density <= EPS
                || p.velocity <= EPS
                || p.tube_diameter <= EPS
                || p.coil_diameter <= EPS
            {
                return Err("Требуются ρ, u, D, Dc > 0".to_string());
            }
            let re = p.density * p.velocity * p.tube_diameter / mu;
            let nu =
                0.023 * re.powf(0.8) * pr.powf(0.4) * (1.0 + 3.5 * p.tube_diameter / p.coil_diameter);
            let h = nu * k / p.tube_diameter;
            (Some(re), Some(pr), Some(nu), h)
        }
        HtcCorrelation::ForcedConvectionOutsideCoil => {
            if p.density <= EPS || p.velocity <= EPS || p.tube_diameter <= EPS {
                return Err("Требуются ρ, u, D > 0".to_string());
            }
            let re = p.density * p.velocity * p.tube_diameter / mu;
            let nu = 0.9 * re.powf(0.62) * pr.powf(0.33);
            let h = nu * k / p.tube_diameter;
            (Some(re), Some(pr), Some(nu), h)
        }
        HtcCorrelation::JacketedVessel => {
            if p.density <= EPS
                || p.rotational_speed <= EPS
                || p.agitator_diameter <= EPS
                || p.vessel_diameter <= EPS
            {
                return Err("Требуются ρ, N, L, Dv > 0".to_string());
            }
            let re = p.density * p.rotational_speed * p.agitator_diameter.powi(2) / mu;
            let nu = 0.36 * re.powf(0.67) * pr.powf(0.33);
            let h = nu * k / p.vessel_diameter;
            (Some(re), Some(pr), Some(nu), h)
        }
    };

    Ok(HtcEstimate {
        correlation: corr,
        label: corr.label_ru().to_string(),
        formula: corr.formula().to_string(),
        re: re_opt,
        pr: pr_opt,
        nu: nu_opt,
        h_w_m2k: h_w,
        h_kw_m2k: h_w / 1000.0,
    })
}

/// Detailed thermal verification input for a single heat exchanger
/// (incorporating refinery steam-generator verification practice: wall + fouling + heat losses).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ThermalVerificationInput {
    /// Heat duty `Q` (kW).
    pub duty_kw: f64,
    pub t_hot_in: f64,
    pub t_hot_out: f64,
    pub t_cold_in: f64,
    pub t_cold_out: f64,
    /// Hot-side film coefficient `α_hot` (`W / (m²·K)`).
    pub alpha_hot_w_m2k: f64,
    /// Cold-side film coefficient `α_cold` (`W / (m²·K)`).
    pub alpha_cold_w_m2k: f64,
    /// Hot-side fouling thermal resistance `r_f,hot` (`m²·K / W`, e.g. `1/2900 ≈ 0.000345`).
    pub fouling_hot_m2k_per_w: f64,
    /// Cold-side fouling thermal resistance `r_f,cold` (`m²·K / W`, e.g. `1/1860 ≈ 0.000538`).
    pub fouling_cold_m2k_per_w: f64,
    /// Tube/plate wall thickness `δ` (m, e.g. `0.0025` for 2.5 mm steel `09Г2С`).
    pub wall_thickness_m: f64,
    /// Wall thermal conductivity `λ_w` (`W / (m·K)`, e.g. `46.5` for carbon steel `09Г2С`).
    pub wall_conductivity_w_mk: f64,
    /// Optional environmental heat-loss fraction (e.g. `0.05` = 5% design margin on `Q`).
    pub heat_loss_fraction: f64,
    /// Number of 1-2 shells in series (`0` = pure countercurrent `F_T = 1.0`).
    pub shells: u32,
    /// Optional installed / actual area (`m²`) to compute safety margin %.
    pub installed_area_m2: Option<f64>,
}

/// Detailed thermal verification result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThermalVerificationResult {
    /// Design duty including heat losses: `Q * (1 + loss)` (kW).
    pub design_duty_kw: f64,
    /// Total thermal resistance `1/U` (`m²·K / W`).
    pub total_resistance_m2k_per_w: f64,
    /// Clean overall coefficient `U_clean` (`W / (m²·K)`).
    pub u_clean_w_m2k: f64,
    /// Fouled overall coefficient `U_dirty` (`W / (m²·K)`).
    pub u_dirty_w_m2k: f64,
    /// Fouled overall coefficient in HINT units (`kW / (m²·K)`).
    pub u_dirty_kw_m2k: f64,
    pub r_param: f64,
    pub p_param: f64,
    pub dt_lm: Option<f64>,
    pub ft_factor: Option<f64>,
    /// Analytical minimum 1-2 shells at `X_P = 0.9` (Ahmad & Smith).
    pub min_shells_1_2: u32,
    pub required_area_m2: Option<f64>,
    /// Surface safety margin `(A_installed / A_required - 1) * 100%`, if `installed_area_m2` is given.
    pub surface_margin_pct: Option<f64>,
}

/// Computes `R` and `P` dimensionless parameters for a heat exchanger (`Smith 2000, eq. 4.22–4.23`).
/// Note: fixes the textbook typographical error in eq. (4.23) denominator (`T_H1 - T_C1`, verified on p. 138).
pub fn rp_parameters(t_h1: f64, t_h2: f64, t_c1: f64, t_c2: f64) -> (f64, f64) {
    let dt_h = t_h1 - t_h2;
    let dt_c = t_c2 - t_c1;
    let denom_p = t_h1 - t_c1;
    let p = if denom_p.abs() > EPS {
        dt_c / denom_p
    } else {
        0.0
    };
    let r = if dt_c.abs() > EPS {
        dt_h / dt_c
    } else {
        0.0
    };
    (r, p)
}

/// Analytical `F_T` correction factor for `n_shells` 1-2 shell-and-tube exchangers in series
/// (`Smith 2000, eq. 4.24`; Bowman-Mueller-Nagle / Ahmad-Smith).
pub fn ft_1_2_shells(t_h1: f64, t_h2: f64, t_c1: f64, t_c2: f64, n_shells: u32) -> Option<f64> {
    if n_shells == 0 {
        return Some(1.0);
    }
    let dt_h = t_h1 - t_h2;
    let dt_c = t_c2 - t_c1;
    if dt_h.abs() < 1e-7 || dt_c.abs() < 1e-7 {
        // Isothermal condensation or boiling on one side -> F_T = 1.0 identically.
        return Some(1.0);
    }
    let (r, p_total) = rp_parameters(t_h1, t_h2, t_c1, t_c2);
    if p_total <= 0.0 || p_total >= 1.0 {
        return None;
    }

    let n = n_shells as f64;
    let p1 = if n_shells == 1 {
        p_total
    } else if (r - 1.0).abs() < 1e-6 {
        p_total / (n - (n - 1.0) * p_total)
    } else {
        let ratio = (1.0 - p_total * r) / (1.0 - p_total);
        if ratio <= 0.0 {
            return None;
        }
        let s = ratio.powf(1.0 / n);
        (s - 1.0) / (s - r)
    };

    let eta = (r * r + 1.0).sqrt();
    let num_log = 2.0 - p1 * (r + 1.0 - eta);
    let den_log = 2.0 - p1 * (r + 1.0 + eta);
    if num_log <= 0.0 || den_log <= 0.0 {
        return None;
    }
    let denom = (num_log / den_log).ln();
    if denom.abs() < 1e-12 {
        return None;
    }

    let delta = if (r - 1.0).abs() < 1e-6 {
        p1 / (1.0 - p1)
    } else {
        let arg = (1.0 - p1) / (1.0 - r * p1);
        if arg <= 0.0 {
            return None;
        }
        arg.ln() / (r - 1.0)
    };

    let ft = (eta * delta) / denom;
    if ft.is_finite() && ft > 0.0 {
        Some(ft.min(1.0))
    } else {
        None
    }
}

/// Analytical fractional shell count `N_shells` (Ahmad & Smith, `Smith 2000, eq. 4.25–4.29`).
///
/// For `x_p = 0.9`, ensures `F_T > 0.75` safely away from the vertical asymptote `P_max`.
/// Returns `0.0` for isothermal matches (`R = 0` or `P = 0`) where 1 shell has `F_T = 1.0`.
pub fn ahmad_smith_shells_exact(
    t_h1: f64,
    t_h2: f64,
    t_c1: f64,
    t_c2: f64,
    x_p: f64,
) -> Option<f64> {
    let dt_h = t_h1 - t_h2;
    let dt_c = t_c2 - t_c1;
    if dt_h.abs() < 1e-7 || dt_c.abs() < 1e-7 {
        return Some(1.0);
    }
    let xp = x_p.clamp(0.1, 0.999);
    let (r, p) = rp_parameters(t_h1, t_h2, t_c1, t_c2);
    if p <= 0.0 || p >= 1.0 {
        return None;
    }
    if (r - 1.0).abs() < 1e-6 {
        let n = (p / (1.0 - p)) * ((1.0 + std::f64::consts::FRAC_1_SQRT_2 - xp) / xp);
        return if n.is_finite() && n > 0.0 {
            Some(n)
        } else {
            None
        };
    }

    let eta = (r * r + 1.0).sqrt();
    let w_num = r + 1.0 + eta - 2.0 * r * xp;
    let w_den = r + 1.0 + eta - 2.0 * xp;
    let rp_ratio = (1.0 - r * p) / (1.0 - p);
    if w_num <= 0.0 || w_den <= 0.0 || rp_ratio <= 0.0 {
        return None;
    }
    let w = w_num / w_den;
    let ln_w = w.ln();
    if ln_w.abs() < 1e-12 {
        return None;
    }
    let n = rp_ratio.ln() / ln_w;
    if n.is_finite() && n > 0.0 {
        Some(n)
    } else {
        None
    }
}

/// Performs detailed industrial thermal verification of a heat exchanger
/// (`1/U = 1/α_hot + r_f,hot + δ/λ_w + r_f,cold + 1/α_cold`, `F_T`, `N_shells`, area & margin).
pub fn verify_exchanger_thermal(
    input: &ThermalVerificationInput,
) -> Result<ThermalVerificationResult, String> {
    if input.alpha_hot_w_m2k <= EPS || input.alpha_cold_w_m2k <= EPS {
        return Err("Коэффициенты теплоотдачи α должны быть > 0".to_string());
    }
    if input.wall_thickness_m < 0.0 || input.wall_conductivity_w_mk <= EPS {
        return Err("Толщина стенки >= 0 и λ_ст > 0 обязательны".to_string());
    }
    let r_wall = input.wall_thickness_m / input.wall_conductivity_w_mk;
    let r_clean = 1.0 / input.alpha_hot_w_m2k + r_wall + 1.0 / input.alpha_cold_w_m2k;
    let r_total = r_clean + input.fouling_hot_m2k_per_w.max(0.0) + input.fouling_cold_m2k_per_w.max(0.0);

    let u_clean = 1.0 / r_clean;
    let u_dirty = 1.0 / r_total;
    let u_dirty_kw = u_dirty / 1000.0;

    let design_duty_kw = input.duty_kw * (1.0 + input.heat_loss_fraction.max(0.0));
    let (r_param, p_param) = rp_parameters(
        input.t_hot_in,
        input.t_hot_out,
        input.t_cold_in,
        input.t_cold_out,
    );
    let dt1 = input.t_hot_in - input.t_cold_out;
    let dt2 = input.t_hot_out - input.t_cold_in;
    let dt_lm = lmtd(dt1, dt2);
    let ft_factor = ft_1_2_shells(
        input.t_hot_in,
        input.t_hot_out,
        input.t_cold_in,
        input.t_cold_out,
        input.shells,
    );
    let min_shells_1_2 = ahmad_smith_shells_exact(
        input.t_hot_in,
        input.t_hot_out,
        input.t_cold_in,
        input.t_cold_out,
        0.9,
    )
    .map(|n| n.ceil().max(1.0) as u32)
    .unwrap_or(1);

    let required_area_m2 = match (dt_lm, ft_factor) {
        (Some(lm), Some(ft)) if lm * ft > EPS => Some(design_duty_kw / (u_dirty_kw * lm * ft)),
        _ => None,
    };
    let surface_margin_pct = match (input.installed_area_m2, required_area_m2) {
        (Some(a_inst), Some(a_req)) if a_req > EPS => Some((a_inst / a_req - 1.0) * 100.0),
        _ => None,
    };

    Ok(ThermalVerificationResult {
        design_duty_kw,
        total_resistance_m2k_per_w: r_total,
        u_clean_w_m2k: u_clean,
        u_dirty_w_m2k: u_dirty,
        u_dirty_kw_m2k: u_dirty_kw,
        r_param,
        p_param,
        dt_lm,
        ft_factor,
        min_shells_1_2,
        required_area_m2,
        surface_margin_pct,
    })
}
