use std::path::PathBuf;

use hint_core::legacy_int::load_int_file;
use hint_core::pinch::analyze_pinch;

#[test]
fn parses_all_workspace_sample_int_files_and_verifies_energy_balance() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = manifest_dir.parent().unwrap().parent().unwrap();

    let mut int_files: Vec<PathBuf> = std::fs::read_dir(workspace_root)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("int"))
        .collect();
    int_files.sort();

    // Skip cleanly in CI/public repos where private .int samples are excluded.
    if int_files.is_empty() {
        return;
    }

    for path in &int_files {
        let project = load_int_file(path)
            .unwrap_or_else(|e| panic!("Failed to parse {}: {e}", path.display()));
        assert_eq!(project.format_version, 22);
        assert!(!project.streams.is_empty());

        let pinch = analyze_pinch(&project.streams, project.dt_min);
        let net_streams: f64 = project.streams.iter().map(|s| s.delta_h()).sum();
        let energy_err = ((pinch.q_hot_min - pinch.q_cold_min) - net_streams).abs();

        println!(
            "{} | streams={} | dTmin={} | QHmin={:.2} kW | QCmin={:.2} kW | T*pinch={:?}",
            path.file_name().unwrap().to_string_lossy(),
            project.streams.len(),
            project.dt_min,
            pinch.q_hot_min,
            pinch.q_cold_min,
            pinch.pinch_temperatures_shifted
        );

        assert!(
            energy_err < 1e-4,
            "Energy balance mismatch in {}: err={energy_err}",
            path.display()
        );
    }
}
