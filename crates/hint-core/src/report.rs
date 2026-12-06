//! Structured engineering report generator (HTML & Markdown) mirroring HINT 2.2's
//! 5-section Report Builder (Streams, Utilities, Heat Exchangers, Loops & Paths, DTmin & Exergy).

use serde::{Deserialize, Serialize};

use crate::document::WorkspaceDocument;
use crate::exergy::ExergyAnalysisResult;
use crate::feasibility::FeasibilityReport;
use crate::hen::{NetworkEvaluation, RemainingProblemResult};
use crate::loops::{DisturbancesMatrix, HeatLoadLoop, HeatLoadPath, NodeAdjacencyMatrix};
use crate::pinch::PinchResult;
use crate::targeting::TargetSummary;
use crate::utilities::UtilityPlacementResult;

/// Section toggles mirroring HINT's 5-tab report dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReportSections {
    pub include_streams: bool,
    pub include_cascade_and_targets: bool,
    pub include_utilities: bool,
    pub include_exchangers_and_rpa: bool,
    pub include_loops_and_disturbances: bool,
    pub include_exergy: bool,
}

impl Default for ReportSections {
    fn default() -> Self {
        Self {
            include_streams: true,
            include_cascade_and_targets: true,
            include_utilities: true,
            include_exchangers_and_rpa: true,
            include_loops_and_disturbances: true,
            include_exergy: true,
        }
    }
}

/// Generates a clean, printable standalone HTML engineering report.
#[allow(clippy::too_many_arguments)]
pub fn generate_html_report(
    doc: &WorkspaceDocument,
    pinch: &PinchResult,
    targets: &TargetSummary,
    feas: &FeasibilityReport,
    util_fit: &UtilityPlacementResult,
    hen_eval: &NetworkEvaluation,
    rpa: &RemainingProblemResult,
    nam: &NodeAdjacencyMatrix,
    loops: &[HeatLoadLoop],
    paths: &[HeatLoadPath],
    disturbances: &DisturbancesMatrix,
    exergy: &ExergyAnalysisResult,
    sections: ReportSections,
) -> String {
    let u_t = doc.project.temperature_scale.symbol();
    let mut h = String::with_capacity(8192);
    h.push_str("<!DOCTYPE html><html lang=\"ru\"><head><meta charset=\"utf-8\">");
    h.push_str(&format!("<title>Отчёт hinttoR — {}</title>", escape_html(&doc.title)));
    h.push_str(
        "<style>\
        body{font-family:'Segoe UI',Inter,Arial,sans-serif;color:#0f172a;background:#fff;margin:28px;font-size:13px;line-height:1.45;}\
        h1{font-size:20px;border-bottom:2px solid #1d4ed8;padding-bottom:6px;margin-bottom:14px;}\
        h2{font-size:15px;color:#1e3a8a;margin-top:22px;border-bottom:1px solid #cbd5e1;padding-bottom:3px;}\
        .kpi-grid{display:grid;grid-template-columns:repeat(4,1fr);gap:10px;margin:12px 0;}\
        .kpi{border:1px solid #cbd5e1;border-radius:4px;padding:8px 10px;background:#f8fafc;}\
        .kpi .lbl{font-size:11px;color:#475569;}\
        .kpi .val{font-size:15px;font-weight:700;font-family:Consolas,monospace;margin-top:2px;}\
        table{border-collapse:collapse;width:100%;margin:8px 0 14px;font-size:12px;}\
        th,td{border:1px solid #cbd5e1;padding:5px 7px;text-align:right;font-variant-numeric:tabular-nums;}\
        th{background:#f1f5f9;font-weight:600;text-align:center;}\
        td.l{text-align:left;}\
        .hot{color:#b91c1c;font-weight:600;} .cold{color:#1d4ed8;font-weight:600;}\
        .ok{color:#047857;font-weight:600;} .warn{color:#b45309;font-weight:600;}\
        @media print{body{margin:12mm;}}\
        </style></head><body>",
    );

    h.push_str(&format!(
        "<h1>Инженерный отчёт по пинч-анализу: {}</h1>",
        escape_html(&doc.title)
    ));
    let pinch_str = match (pinch.t_pinch_hot(), pinch.t_pinch_cold()) {
        (Some(th), Some(tc)) => format!("{th:.2} / {tc:.2} {u_t}"),
        _ => "Пороговая задача (нет пинча)".to_string(),
    };

    h.push_str("<div class=\"kpi-grid\">");
    h.push_str(&kpi_box("ΔT_min", &format!("{:.2} K", doc.project.dt_min)));
    h.push_str(&kpi_box("Температура пинча (Гор / Хол)", &pinch_str));
    h.push_str(&kpi_box("Q_H,min / Q_C,min", &format!("{:.2} / {:.2} кВт", pinch.q_hot_min, pinch.q_cold_min)));
    h.push_str(&kpi_box("Макс. рекуперация", &format!("{:.2} кВт", pinch.max_heat_recovery)));
    h.push_str(&kpi_box("Площадь 1–1 / 1–2", &format!("{:.1} / {:.1} м²", targets.area_min, targets.area_1_2)));
    h.push_str(&kpi_box("N_min (MER) / Секции 1–2", &format!("{} / {} шт.", targets.units.n_min_mer, targets.shells_total)));
    h.push_str(&kpi_box("OPEX / CAPEX (год)", &format!("{:.0} / {:.0} $/год", targets.operating_cost, targets.capital_cost_annual)));
    h.push_str(&kpi_box("Полные затраты (TAC)", &format!("{:.0} $/год", targets.total_annual_cost)));
    h.push_str("</div>");

    if sections.include_streams {
        h.push_str("<h2>1. Таблица технологических потоков</h2><table><thead><tr>\
            <th>№</th><th>Название</th><th>Тип</th><th>T_s</th><th>T_t</th>\
            <th>ΔH (кВт)</th><th>m·cp (кВт/К)</th><th>h (кВт/м²К)</th><th>Установлено</th><th>Остаток</th>\
            </tr></thead><tbody>");
        for s in &doc.project.streams {
            let st = hen_eval.streams.iter().find(|x| x.stream_id == s.id);
            let cls = if matches!(s.kind(), crate::model::StreamKind::Hot) { "hot" } else { "cold" };
            let kind_ru = if cls == "hot" { "Горячий" } else { "Холодный" };
            let mcp_s = s.mcp().map(|v| format!("{v:.3}")).unwrap_or_else(|| "∞ (фаз.)".into());
            let (asg, rem) = st.map(|x| (x.assigned_duty, x.remaining_duty)).unwrap_or((0.0, s.duty()));
            h.push_str(&format!(
                "<tr><td>{}</td><td class=\"l\">{}</td><td class=\"{cls}\">{kind_ru}</td>\
                <td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{mcp_s}</td><td>{:.3}</td>\
                <td>{:.2}</td><td>{:.2}</td></tr>",
                s.id, escape_html(&s.name), s.t_supply(), s.t_target(), s.delta_h(), s.effective_h(), asg, rem
            ));
        }
        h.push_str("</tbody></table>");
    }

    if sections.include_cascade_and_targets {
        h.push_str("<h2>2. Тепловой каскад (PTA) и реализуемость</h2>");
        h.push_str(&format!(
            "<p>Выше пинча: <b>N_H={} ≤ N_C={}</b> ({}) | Ниже пинча: <b>N_H={} ≥ N_C={}</b> ({})</p>",
            feas.above.hot_streams_at_pinch.len(),
            feas.above.cold_streams_at_pinch.len(),
            if feas.above.count_criterion_met { "ОК" } else { "нужен сплит" },
            feas.below.hot_streams_at_pinch.len(),
            feas.below.cold_streams_at_pinch.len(),
            if feas.below.count_criterion_met { "ОК" } else { "нужен сплит" },
        ));
        h.push_str("<table><thead><tr><th>T*_верх</th><th>T*_низ</th><th>ΣCP_гор</th><th>ΣCP_хол</th><th>ΔH интервала (кВт)</th><th>Вход каскада (кВт)</th><th>Выход каскада (кВт)</th></tr></thead><tbody>");
        for iv in &pinch.intervals {
            h.push_str(&format!(
                "<tr><td>{:.2}</td><td>{:.2}</td><td>{:.3}</td><td>{:.3}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td></tr>",
                iv.t_high_shifted, iv.t_low_shifted, iv.sum_cp_hot, iv.sum_cp_cold, iv.delta_h, iv.heat_in, iv.heat_out
            ));
        }
        h.push_str("</tbody></table>");
    }

    if sections.include_utilities {
        h.push_str("<h2>3. Множественные утилиты и размещение на БСК</h2><table><thead><tr>\
            <th>Утилита</th><th>Тип</th><th>T_s</th><th>T_t</th><th>Нагрузка на БСК (кВт)</th><th>Годовая стоимость ($/год)</th></tr></thead><tbody>");
        for a in &util_fit.allocations {
            let k = if matches!(a.kind, crate::hen::UtilityKind::Hot) { "Горячая" } else { "Холодная" };
            h.push_str(&format!(
                "<tr><td class=\"l\">{}</td><td>{k}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td><td>{:.0}</td></tr>",
                escape_html(&a.name), a.t_supply, a.t_target, a.assigned_duty_kw, a.annual_cost
            ));
        }
        h.push_str("</tbody></table>");
    }

    if sections.include_exchangers_and_rpa {
        h.push_str("<h2>4. Теплообменники сети и Анализ остающейся задачи (RPA)</h2>");
        if hen_eval.exchangers.is_empty() {
            h.push_str("<p>Теплообменники в сети пока не размещены.</p>");
        } else {
            h.push_str("<table><thead><tr><th>№</th><th>Аппарат</th><th>Q (кВт)</th><th>ΔT_гор / ΔT_хол</th><th>ΔT_LM</th><th>F_T</th><th>U</th><th>Площадь (м²)</th><th>CAPEX ($)</th><th>Кросс-пинч</th></tr></thead><tbody>");
            for ex in &hen_eval.exchangers {
                h.push_str(&format!(
                    "<tr><td>{}</td><td class=\"l\">{}</td><td>{:.2}</td><td>{:.1} / {:.1}</td><td>{}</td><td>{}</td><td>{:.3}</td><td>{}</td><td>{:.0}</td><td>{:.2}</td></tr>",
                    ex.exchanger_id,
                    escape_html(&ex.name),
                    ex.duty,
                    ex.dt_hot_end,
                    ex.dt_cold_end,
                    ex.dt_lm.map(|v| format!("{v:.2}")).unwrap_or_else(|| "—".into()),
                    ex.ft_factor.map(|v| format!("{v:.3}")).unwrap_or_else(|| "—".into()),
                    ex.u_overall,
                    ex.area.map(|v| format!("{v:.2}")).unwrap_or_else(|| "—".into()),
                    ex.capital_cost,
                    ex.cross_pinch_heat
                ));
            }
            h.push_str("</tbody></table>");
        }
        h.push_str(&format!(
            "<p><b>RPA:</b> прогноз Q_H = {:.2} кВт (штраф +{:.2} кВт), прогноз площади = {:.2} м² (штраф {:+.2} м²).</p>",
            rpa.projected_q_hot, rpa.energy_penalty_kw, rpa.projected_area, rpa.area_penalty_m2
        ));
    }

    if sections.include_loops_and_disturbances {
        h.push_str("<h2>5. Петли, пути, NAM и передача возмущений</h2>");
        h.push_str(&format!(
            "<p>Узлов графа: <b>{}</b>, аппаратов: <b>{}</b>, независимых петель (Эйлер): <b>{}</b>, найдено петель: <b>{}</b>, путей: <b>{}</b>, пар передачи возмущений: <b>{}</b>.</p>",
            nam.nodes.len(),
            nam.num_exchangers,
            nam.independent_loops_count,
            loops.len(),
            paths.len(),
            disturbances.reachable_pairs_count
        ));
    }

    if sections.include_exergy {
        h.push_str("<h2>6. Эксергетический анализ</h2>");
        h.push_str(&format!(
            "<p>T_0 = <b>{:.2} K</b> | Цель: подведено {:.2} кВт, рекуперировано {:.2} кВт, необратимость σT_0 = <b>{:.2} кВт</b> | Установленная сеть: необратимость = {:.2} кВт, рац. КПД = {:.1}%.</p>",
            exergy.t_ambient_k,
            exergy.target_required_exergy_kw,
            exergy.target_recovered_exergy_kw,
            exergy.target_irreversibility_kw,
            exergy.installed_irreversibility_kw,
            exergy.installed_rational_efficiency_pct
        ));
    }

    h.push_str("<hr><p style=\"font-size:11px;color:#64748b\">Сформировано в <b>hinttoR v2</b> — Rust + Tauri v2 Pinch Analysis Workstation.</p></body></html>");
    h
}

/// Generates a concise Markdown engineering report.
#[allow(clippy::too_many_arguments)]
pub fn generate_markdown_report(
    doc: &WorkspaceDocument,
    pinch: &PinchResult,
    targets: &TargetSummary,
    hen_eval: &NetworkEvaluation,
    rpa: &RemainingProblemResult,
    exergy: &ExergyAnalysisResult,
) -> String {
    let u_t = doc.project.temperature_scale.symbol();
    let pinch_str = match (pinch.t_pinch_hot(), pinch.t_pinch_cold()) {
        (Some(th), Some(tc)) => format!("{th:.2} / {tc:.2} {u_t}"),
        _ => "Пороговая задача (нет пинча)".to_string(),
    };
    let mut md = format!(
        "# Отчёт по пинч-анализу: {}\n\n\
        ## Сводка целевых показателей (`ΔT_min = {:.2} K`)\n\
        - **Пинч (Гор / Хол):** {pinch_str}\n\
        - **Q_H,min / Q_C,min:** {:.2} / {:.2} кВт (макс. рекуперация: {:.2} кВт)\n\
        - **Площадь (1–1 / 1–2):** {:.2} / {:.2} м²\n\
        - **Число ТО `N_min` (MER) / Секций 1–2:** {} / {}\n\
        - **OPEX / CAPEX (год) / TAC:** {:.0} / {:.0} / {:.0} $/год\n\
        - **Эксергетическая необратимость цели (T_0 = {:.1} K):** {:.2} кВт\n\n\
        ## Текущая сеть теплообменников ({} шт.)\n\
        - Рекуперировано: {:.2} кВт | HU: {:.2} кВт | CU: {:.2} кВт | Площадь: {:.2} м²\n\
        - Штраф кросс-пинча: {:.2} кВт | RPA энергоштраф: +{:.2} кВт | RPA штраф площади: {:+.2} м²\n",
        doc.title,
        doc.project.dt_min,
        pinch.q_hot_min,
        pinch.q_cold_min,
        pinch.max_heat_recovery,
        targets.area_min,
        targets.area_1_2,
        targets.units.n_min_mer,
        targets.shells_total,
        targets.operating_cost,
        targets.capital_cost_annual,
        targets.total_annual_cost,
        exergy.t_ambient_k,
        exergy.target_irreversibility_kw,
        hen_eval.exchangers.len(),
        hen_eval.total_recuperated_duty,
        hen_eval.total_hot_utility,
        hen_eval.total_cold_utility,
        hen_eval.total_area,
        hen_eval.total_pinch_penalty,
        rpa.energy_penalty_kw,
        rpa.area_penalty_m2,
    );
    if !hen_eval.exchangers.is_empty() {
        md.push_str("\n| № | Аппарат | Q (кВт) | ΔT_LM | F_T | Площадь (м²) | CAPEX ($) |\n| :-: | :--- | ---: | ---: | ---: | ---: | ---: |\n");
        for ex in &hen_eval.exchangers {
            md.push_str(&format!(
                "| {} | {} | {:.2} | {} | {} | {} | {:.0} |\n",
                ex.exchanger_id,
                ex.name,
                ex.duty,
                ex.dt_lm.map(|v| format!("{v:.2}")).unwrap_or_else(|| "—".into()),
                ex.ft_factor.map(|v| format!("{v:.3}")).unwrap_or_else(|| "—".into()),
                ex.area.map(|v| format!("{v:.2}")).unwrap_or_else(|| "—".into()),
                ex.capital_cost
            ));
        }
    }
    md
}

fn kpi_box(label: &str, value: &str) -> String {
    format!("<div class=\"kpi\"><div class=\"lbl\">{label}</div><div class=\"val\">{value}</div></div>")
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
