//! Core domain models for Heat Integration / Pinch Analysis.

use serde::{Deserialize, Serialize};

/// 2D rectangle (used for Grid Diagram layout compatibility with legacy HINT).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Capital cost correlation for a heat exchanger: `Cost = a + b * Area^c`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CostCorrelation {
    pub a: f64,
    pub b: f64,
    pub c: f64,
}

impl Default for CostCorrelation {
    fn default() -> Self {
        Self {
            a: 4600.0,
            b: 920.0,
            c: 0.7,
        }
    }
}

/// A single `(temperature, enthalpy)` point on a stream's T-H curve.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TempEnthalpyPoint {
    /// Temperature (in project temperature units, typically °C or K).
    pub temperature: f64,
    /// Cumulative enthalpy change (kW). Negative delta-H = hot stream, positive = cold stream.
    pub enthalpy: f64,
}

/// Thermal classification of a process stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StreamKind {
    /// Releases heat (`ΔH < 0` or `T_supply > T_target`).
    Hot,
    /// Absorbs heat (`ΔH > 0` or `T_supply < T_target`).
    Cold,
}

/// A process stream (linear, isothermal phase-change, or piecewise non-linear).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stream {
    pub id: usize,
    pub name: String,
    pub is_phase_change: bool,
    pub h: f64,
    pub cost: CostCorrelation,
    pub points: Vec<TempEnthalpyPoint>,
    pub diagram_rect: Rect,
}

impl Stream {
    /// Creates a simple linear (or isothermal phase-change) stream from supply/target T and heat duty `delta_h`.
    /// Convention: `delta_h < 0` for hot streams (cooling/condensing), `delta_h > 0` for cold streams (heating/evaporating).
    pub fn linear(id: usize, name: impl Into<String>, t_supply: f64, t_target: f64, delta_h: f64) -> Self {
        let is_phase_change = (t_supply - t_target).abs() < 1e-9;
        Self {
            id,
            name: name.into(),
            is_phase_change,
            h: 2.0,
            cost: CostCorrelation::default(),
            points: vec![
                TempEnthalpyPoint {
                    temperature: t_supply,
                    enthalpy: 0.0,
                },
                TempEnthalpyPoint {
                    temperature: t_target,
                    enthalpy: delta_h,
                },
            ],
            diagram_rect: Rect::default(),
        }
    }

    pub fn t_supply(&self) -> f64 {
        self.points.first().map(|p| p.temperature).unwrap_or(0.0)
    }

    pub fn t_target(&self) -> f64 {
        self.points.last().map(|p| p.temperature).unwrap_or(0.0)
    }

    /// Total enthalpy change `H_target - H_supply` (negative for hot, positive for cold).
    pub fn delta_h(&self) -> f64 {
        match (self.points.first(), self.points.last()) {
            (Some(first), Some(last)) => last.enthalpy - first.enthalpy,
            _ => 0.0,
        }
    }

    /// Absolute heat duty `|ΔH|` (kW).
    pub fn duty(&self) -> f64 {
        self.delta_h().abs()
    }

    /// Stream kind inferred from `ΔH` (falling back to temperatures when `ΔH == 0`).
    pub fn kind(&self) -> StreamKind {
        let dh = self.delta_h();
        if dh < 0.0 {
            StreamKind::Hot
        } else if dh > 0.0 {
            StreamKind::Cold
        } else if self.t_supply() >= self.t_target() {
            StreamKind::Hot
        } else {
            StreamKind::Cold
        }
    }

    /// Average heat capacity flowrate `m·cp = |ΔH| / |T_supply - T_target|` (None for isothermal streams).
    pub fn mcp(&self) -> Option<f64> {
        let dt = (self.t_supply() - self.t_target()).abs();
        if dt < 1e-9 {
            None
        } else {
            Some(self.duty() / dt)
        }
    }
}

/// Top-level Heat Integration project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub format_version: u32,
    pub dt_min: f64,
    pub default_cost_1: CostCorrelation,
    pub default_cost_2: CostCorrelation,
    pub diagram_bounds: Rect,
    pub diagram_font: String,
    pub streams: Vec<Stream>,
    /// Unparsed trailing bytes (e.g. legacy utility/exchanger blocks to be decoded next).
    pub trailing_bytes_len: usize,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            format_version: 22,
            dt_min: 10.0,
            default_cost_1: CostCorrelation::default(),
            default_cost_2: CostCorrelation::default(),
            diagram_bounds: Rect {
                left: 1500,
                top: -1500,
                right: 19500,
                bottom: -12500,
            },
            diagram_font: "Arial".to_string(),
            streams: Vec::new(),
            trailing_bytes_len: 0,
        }
    }
}
