use std::path::{Path, PathBuf};

use hint_core::document::WorkspaceDocument;
use hint_core::feasibility::{analyze_feasibility, FeasibilityReport};
use hint_core::hen::{
    ExchangerSide, ExchangerSpec, NetworkEvaluation, RemainingProblemResult, StreamSplit,
};
use hint_core::legacy_int::load_int_file;
use hint_core::loops::{
    analyze_shift_cost, apply_shift, build_maximum_tree, build_nam, find_loops, find_paths,
    HeatLoadLoop, HeatLoadPath, MaximumTree, NodeAdjacencyMatrix, ShiftCostPoint, ShiftStep,
};
use hint_core::model::Stream;
use hint_core::pinch::{analyze_pinch, PinchResult};
use hint_core::targeting::{
    compute_area_target, evaluate_targets, optimize_dt_min, sweep_dt_min, AreaTargetResult,
    CostModel, TargetSummary,
};
use serde::{Deserialize, Serialize};

/// Complete computed analysis snapshot sent to the React frontend in a single IPC call.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceAnalysis {
    pub document: WorkspaceDocument,
    pub pinch: PinchResult,
    pub targets: TargetSummary,
    pub process_area: AreaTargetResult,
    pub feasibility: FeasibilityReport,
    pub hen_eval: NetworkEvaluation,
    pub remaining_problem: RemainingProblemResult,
    pub nam: NodeAdjacencyMatrix,
    pub nam_dat: String,
    pub max_tree: MaximumTree,
    pub loops: Vec<HeatLoadLoop>,
    pub paths: Vec<HeatLoadPath>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SampleFileInfo {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DtMinSweepResponse {
    pub points: Vec<TargetSummary>,
    pub optimum: TargetSummary,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum PlacementMode {
    AbovePinch,
    BelowPinch,
    FromInlets,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaceExchangerRequest {
    pub name: String,
    pub mode: PlacementMode,
    pub hot: ExchangerSide,
    pub cold: ExchangerSide,
    /// Anchor temperature on hot side (outlet for AbovePinch, inlet for BelowPinch/FromInlets).
    pub t_hot_anchor: Option<f64>,
    /// Anchor temperature on cold side (inlet for AbovePinch/FromInlets, outlet for BelowPinch).
    pub t_cold_anchor: Option<f64>,
    pub spec: ExchangerSpec,
    pub shells: u32,
}

fn compute_analysis(document: WorkspaceDocument) -> WorkspaceAnalysis {
    let pinch = analyze_pinch(&document.project.streams, document.project.dt_min);
    let targets = evaluate_targets(
        &document.project.streams,
        document.project.dt_min,
        &document.cost_model,
    );
    let process_area = compute_area_target(&document.project.streams, &pinch, None, None);
    let feasibility = analyze_feasibility(&document.project.streams, &pinch);

    let hen = document.to_hen();
    let hen_eval = hen.evaluate(&document.cost_model);
    let remaining_problem = hen.remaining_problem_analysis(&document.cost_model);
    let nam = build_nam(&hen);
    let nam_dat = nam.to_dat_string();
    let max_tree = build_maximum_tree(&hen);
    let loops = find_loops(&hen);
    let paths = find_paths(&hen);

    WorkspaceAnalysis {
        document,
        pinch,
        targets,
        process_area,
        feasibility,
        hen_eval,
        remaining_problem,
        nam,
        nam_dat,
        max_tree,
        loops,
        paths,
    }
}

#[tauri::command]
fn list_sample_int_files() -> Vec<SampleFileInfo> {
    let mut dirs_to_check = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        dirs_to_check.push(cwd.clone());
        if let Some(parent) = cwd.parent() {
            dirs_to_check.push(parent.to_path_buf());
        }
    }

    let mut found = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for dir in dirs_to_check {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path: PathBuf = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("int") {
                let path_str = path.to_string_lossy().to_string();
                if seen.insert(path_str.clone()) {
                    let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| path_str.clone());
                    found.push(SampleFileInfo {
                        name,
                        path: path_str,
                        size_bytes,
                    });
                }
            }
        }
    }

    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

#[tauri::command]
fn open_int_file(path: String) -> Result<WorkspaceAnalysis, String> {
    let p = Path::new(&path);
    let project = load_int_file(p).map_err(|e| e.to_string())?;
    let title = p
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Imported Project".to_string());
    let doc = WorkspaceDocument::from_project(title, project);
    Ok(compute_analysis(doc))
}

#[tauri::command]
fn open_json_file(path: String) -> Result<WorkspaceAnalysis, String> {
    let doc = WorkspaceDocument::load_json(path)?;
    Ok(compute_analysis(doc))
}

#[tauri::command]
fn save_json_file(path: String, document: WorkspaceDocument) -> Result<(), String> {
    document.save_json(path)
}

#[tauri::command]
fn new_demo_workspace() -> WorkspaceAnalysis {
    let mut project = hint_core::model::Project {
        dt_min: 10.0,
        ..Default::default()
    };
    project.streams = vec![
        Stream::linear(1, "Горячий поток H1", 180.0, 80.0, -200.0),
        Stream::linear(2, "Горячий поток H2", 150.0, 40.0, -440.0),
        Stream::linear(3, "Холодный поток C1", 60.0, 180.0, 360.0),
        Stream::linear(4, "Холодный поток C2", 30.0, 130.0, 260.0),
    ];
    let doc = WorkspaceDocument::from_project("Демо-проект (Linnhoff 4-stream)", project);
    compute_analysis(doc)
}

#[tauri::command]
fn analyze_workspace(document: WorkspaceDocument) -> WorkspaceAnalysis {
    compute_analysis(document)
}

#[tauri::command]
fn sweep_dt_min_cmd(
    streams: Vec<Stream>,
    dt_start: f64,
    dt_end: f64,
    steps: usize,
    cost_model: CostModel,
) -> DtMinSweepResponse {
    let points = sweep_dt_min(&streams, dt_start, dt_end, steps, &cost_model);
    let optimum = optimize_dt_min(&streams, dt_start, dt_end, &cost_model);
    DtMinSweepResponse { points, optimum }
}

#[tauri::command]
fn place_exchanger_cmd(
    mut document: WorkspaceDocument,
    req: PlaceExchangerRequest,
) -> Result<WorkspaceAnalysis, String> {
    let mut hen = document.to_hen();
    let new_id = match req.mode {
        PlacementMode::AbovePinch => hen.place_above_pinch(
            req.name,
            req.hot,
            req.cold,
            req.t_hot_anchor,
            req.t_cold_anchor,
            req.spec,
        )?,
        PlacementMode::BelowPinch => hen.place_below_pinch(
            req.name,
            req.hot,
            req.cold,
            req.t_hot_anchor,
            req.t_cold_anchor,
            req.spec,
        )?,
        PlacementMode::FromInlets => hen.place_from_inlets(
            req.name,
            req.hot,
            req.cold,
            req.t_hot_anchor,
            req.t_cold_anchor,
            req.spec,
        )?,
    };
    if let Some(hx) = hen.exchangers.iter_mut().find(|e| e.id == new_id) {
        hx.shells = req.shells;
    }
    document.sync_from_hen(&hen);
    Ok(compute_analysis(document))
}

#[tauri::command]
fn remove_exchanger_cmd(
    mut document: WorkspaceDocument,
    exchanger_id: usize,
) -> WorkspaceAnalysis {
    let mut hen = document.to_hen();
    hen.remove_exchanger(exchanger_id);
    document.sync_from_hen(&hen);
    compute_analysis(document)
}

#[tauri::command]
fn set_stream_split_cmd(
    mut document: WorkspaceDocument,
    stream_id: usize,
    fractions: Vec<f64>,
) -> Result<WorkspaceAnalysis, String> {
    let mut hen = document.to_hen();
    if fractions.is_empty() {
        hen.remove_split(stream_id);
    } else {
        let split = StreamSplit::new(stream_id, fractions)?;
        hen.set_split(split)?;
    }
    document.sync_from_hen(&hen);
    Ok(compute_analysis(document))
}

#[tauri::command]
fn apply_loop_path_shift_cmd(
    mut document: WorkspaceDocument,
    steps: Vec<ShiftStep>,
    delta_q: f64,
) -> Result<WorkspaceAnalysis, String> {
    let hen = document.to_hen();
    let shifted = apply_shift(&hen, &steps, delta_q)?;
    document.sync_from_hen(&shifted);
    Ok(compute_analysis(document))
}

#[tauri::command]
fn analyze_shift_cost_cmd(
    document: WorkspaceDocument,
    steps: Vec<ShiftStep>,
    dq_start: f64,
    dq_end: f64,
    num_points: usize,
) -> Vec<ShiftCostPoint> {
    let hen = document.to_hen();
    analyze_shift_cost(
        &hen,
        &steps,
        dq_start,
        dq_end,
        num_points,
        &document.cost_model,
    )
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            list_sample_int_files,
            open_int_file,
            open_json_file,
            save_json_file,
            new_demo_workspace,
            analyze_workspace,
            sweep_dt_min_cmd,
            place_exchanger_cmd,
            remove_exchanger_cmd,
            set_stream_split_cmd,
            apply_loop_path_shift_cmd,
            analyze_shift_cost_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running hinttoR Tauri application");
}
