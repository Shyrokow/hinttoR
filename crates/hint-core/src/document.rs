//! Modern JSON project document (`.hint.json`) combining streams, utilities, splits,
//! heat exchangers, and economic settings.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::hen::{HeatExchanger, HeatExchangerNetwork, StreamSplit, Utility};
use crate::model::Project;
use crate::targeting::CostModel;

/// Serializable full workspace state saved in `.hint.json` and exchanged with Tauri UI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceDocument {
    pub title: String,
    pub project: Project,
    pub utilities: Vec<Utility>,
    pub splits: Vec<StreamSplit>,
    pub exchangers: Vec<HeatExchanger>,
    pub cost_model: CostModel,
}

impl WorkspaceDocument {
    /// Creates a new document from an imported legacy `.int` `Project`,
    /// pre-populated with sensible default Hot/Cold utilities (editable by the user).
    pub fn from_project(title: impl Into<String>, project: Project) -> Self {
        let max_t = project
            .streams
            .iter()
            .map(|s| s.t_supply().max(s.t_target()))
            .fold(100.0_f64, f64::max);
        let min_t = project
            .streams
            .iter()
            .map(|s| s.t_supply().min(s.t_target()))
            .fold(25.0_f64, f64::min);

        let hu_t = (max_t + project.dt_min + 15.0).ceil();
        let cu_in = (min_t - project.dt_min - 10.0).min(20.0).floor();
        let cu_out = (cu_in + 10.0).min(min_t - project.dt_min.min(5.0)).max(cu_in);

        let utilities = vec![
            Utility::hot(1, "Горячая утилита (Пар)", hu_t, hu_t, 2.0, 80.0),
            Utility::cold(2, "Холодная утилита (Вода)", cu_in, cu_out, 2.0, 15.0),
        ];

        let cost_model = CostModel {
            exchanger_cost: project.default_cost_1,
            hot_utility: Some(crate::targeting::UtilitySpec {
                t_supply: hu_t,
                t_target: hu_t,
                h: 2.0,
                unit_cost: 80.0,
            }),
            cold_utility: Some(crate::targeting::UtilitySpec {
                t_supply: cu_in,
                t_target: cu_out,
                h: 2.0,
                unit_cost: 15.0,
            }),
            ..CostModel::default()
        };

        Self {
            title: title.into(),
            project,
            utilities,
            splits: Vec::new(),
            exchangers: Vec::new(),
            cost_model,
        }
    }

    /// Reconstructs a `HeatExchangerNetwork` engine instance from this document.
    pub fn to_hen(&self) -> HeatExchangerNetwork {
        let mut hen = HeatExchangerNetwork::new(self.project.streams.clone(), self.project.dt_min);
        for u in &self.utilities {
            hen.add_utility(u.clone());
        }
        for sp in &self.splits {
            let _ = hen.set_split(sp.clone());
        }
        for hx in &self.exchangers {
            let _ = hen.add_exchanger_explicit(
                hx.name.clone(),
                hx.hot,
                hx.cold,
                hx.duty,
                hx.t_hot_in,
                hx.t_hot_out,
                hx.t_cold_in,
                hx.t_cold_out,
                hx.shells,
            );
            if let Some(last) = hen.exchangers.last_mut() {
                last.id = hx.id;
                last.cost_override = hx.cost_override;
            }
        }
        hen
    }

    /// Updates this document's HEN state (utilities, splits, exchangers) from a modified `HeatExchangerNetwork`.
    pub fn sync_from_hen(&mut self, hen: &HeatExchangerNetwork) {
        self.project.dt_min = hen.dt_min;
        self.project.streams = hen.streams.clone();
        self.utilities = hen.utilities.clone();
        self.splits = hen.splits.clone();
        self.exchangers = hen.exchangers.clone();
    }

    pub fn save_json(&self, path: impl AsRef<Path>) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn load_json(path: impl AsRef<Path>) -> Result<Self, String> {
        let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&raw).map_err(|e| e.to_string())
    }
}
