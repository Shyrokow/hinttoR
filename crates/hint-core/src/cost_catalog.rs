//! Cost correlation catalog, Lang Factor breakdown (HINT Dialog 267),
//! Equipment/Material/Pressure estimation wizard (HINT Dialogs 306–308, base CEPCI 1999 = 390.6),
//! and Smith (2000) `φ`-factor weighting for mixed specifications.

use serde::{Deserialize, Serialize};

use crate::model::CostCorrelation;

/// Base Chemical Engineering Plant Cost Index (CEPCI) for year 1999 (verified from `.int` & `IntEn.exe`).
pub const CEPCI_1999_BASE: f64 = 390.6;

/// Process type for Lang Factor selection (HINT Dialog 267).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LangProcessType {
    Fluids,
    FluidsSolids,
    Solids,
}

/// One cost line item inside the Lang Factor breakdown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LangItem {
    pub key: String,
    pub label_ru: String,
    pub factor: f64,
}

/// Full 9-item Lang Factor breakdown matching HINT Dialog 267.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LangFactorBreakdown {
    pub process_type: LangProcessType,
    pub total: f64,
    pub items: Vec<LangItem>,
}

/// Returns the standard HINT 2.2 Lang Factor breakdown for a given process type.
pub fn lang_factor_breakdown(process_type: LangProcessType) -> LangFactorBreakdown {
    let (erection, piping, instr, elec, bldg, storage, site, ancil) = match process_type {
        LangProcessType::Fluids => (0.45, 0.70, 0.20, 0.15, 0.20, 0.20, 0.05, 0.45),
        LangProcessType::FluidsSolids => (0.45, 0.45, 0.15, 0.15, 0.25, 0.20, 0.05, 0.45),
        LangProcessType::Solids => (0.45, 0.20, 0.10, 0.10, 0.25, 0.20, 0.05, 0.45),
    };
    let items = vec![
        LangItem { key: "equipment".into(), label_ru: "Стоимость оборудования (база)".into(), factor: 1.00 },
        LangItem { key: "erection".into(), label_ru: "Монтаж оборудования".into(), factor: erection },
        LangItem { key: "piping".into(), label_ru: "Трубопроводы и обвязка".into(), factor: piping },
        LangItem { key: "instrumentation".into(), label_ru: "КИПиА".into(), factor: instr },
        LangItem { key: "electrical".into(), label_ru: "Электроснабжение".into(), factor: elec },
        LangItem { key: "buildings".into(), label_ru: "Производственные здания".into(), factor: bldg },
        LangItem { key: "storages".into(), label_ru: "Складское и ёмкостное хозяйство".into(), factor: storage },
        LangItem { key: "site".into(), label_ru: "Подготовка площадки".into(), factor: site },
        LangItem { key: "ancillary".into(), label_ru: "Вспомогательные сооружения".into(), factor: ancil },
    ];
    let total: f64 = items.iter().map(|i| i.factor).sum();
    LangFactorBreakdown {
        process_type,
        total,
        items,
    }
}

/// Equipment type catalog entry mirroring HINT's 22 heat exchanger types (`CEstimarCorrCoste1Dlg`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EquipmentTypeEntry {
    pub id: &'static str,
    pub name_en: &'static str,
    pub name_ru: &'static str,
    pub area_min_m2: f64,
    pub area_max_m2: f64,
    /// Base correlation `C = a + b * A^c` (Carbon Steel, 150 psi, 1999 USD).
    pub base_cost: CostCorrelation,
}

/// Construction material multiplier (`F_M`) entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaterialFactorEntry {
    pub id: &'static str,
    pub name_en: &'static str,
    pub name_ru: &'static str,
    pub factor: f64,
}

/// Pressure rating multiplier (`F_P`) entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PressureFactorEntry {
    pub id: &'static str,
    pub label: &'static str,
    pub factor: f64,
}

/// Returns all 22 HINT equipment types with standard order-of-magnitude 1999 cost correlations.
pub fn equipment_catalog() -> Vec<EquipmentTypeEntry> {
    vec![
        EquipmentTypeEntry { id: "default_st", name_en: "Default - Shell and Tube Heat Exchanger", name_ru: "По умолчанию — кожухотрубчатый ТО", area_min_m2: 10.0, area_max_m2: 1000.0, base_cost: CostCorrelation { a: 4600.0, b: 920.0, c: 0.70 } },
        EquipmentTypeEntry { id: "st_fh_s", name_en: "Shell/Tube, Floating Head, Small", name_ru: "Кожухотрубчатый, плавающая головка (малый)", area_min_m2: 10.0, area_max_m2: 100.0, base_cost: CostCorrelation { a: 8000.0, b: 680.0, c: 0.78 } },
        EquipmentTypeEntry { id: "st_fh_m", name_en: "Shell/Tube, Floating Head, Medium", name_ru: "Кожухотрубчатый, плавающая головка (средний)", area_min_m2: 100.0, area_max_m2: 500.0, base_cost: CostCorrelation { a: 12000.0, b: 610.0, c: 0.80 } },
        EquipmentTypeEntry { id: "st_fh_l", name_en: "Shell/Tube, Floating Head, Large", name_ru: "Кожухотрубчатый, плавающая головка (крупный)", area_min_m2: 500.0, area_max_m2: 2000.0, base_cost: CostCorrelation { a: 18000.0, b: 540.0, c: 0.82 } },
        EquipmentTypeEntry { id: "st_fu_s", name_en: "Shell/Tube, Fixed/U, Small", name_ru: "Кожухотрубчатый, неподв. решётка / U-обр. (малый)", area_min_m2: 10.0, area_max_m2: 100.0, base_cost: CostCorrelation { a: 6000.0, b: 560.0, c: 0.76 } },
        EquipmentTypeEntry { id: "st_fu_m", name_en: "Shell/Tube, Fixed/U, Medium", name_ru: "Кожухотрубчатый, неподв. решётка / U-обр. (средний)", area_min_m2: 100.0, area_max_m2: 500.0, base_cost: CostCorrelation { a: 9500.0, b: 510.0, c: 0.78 } },
        EquipmentTypeEntry { id: "st_fu_l", name_en: "Shell/Tube, Fixed/U, Large", name_ru: "Кожухотрубчатый, неподв. решётка / U-обр. (крупный)", area_min_m2: 500.0, area_max_m2: 2000.0, base_cost: CostCorrelation { a: 15000.0, b: 460.0, c: 0.80 } },
        EquipmentTypeEntry { id: "plate", name_en: "Plate Heat Exchanger", name_ru: "Пластинчатый теплообменник", area_min_m2: 5.0, area_max_m2: 1000.0, base_cost: CostCorrelation { a: 2500.0, b: 420.0, c: 0.72 } },
        EquipmentTypeEntry { id: "dp_s", name_en: "Double Pipe, Small", name_ru: "Труба в трубе (малый)", area_min_m2: 1.0, area_max_m2: 20.0, base_cost: CostCorrelation { a: 1500.0, b: 780.0, c: 0.65 } },
        EquipmentTypeEntry { id: "dp_l", name_en: "Double Pipe, Large", name_ru: "Труба в трубе (крупный)", area_min_m2: 20.0, area_max_m2: 100.0, base_cost: CostCorrelation { a: 3200.0, b: 690.0, c: 0.68 } },
        EquipmentTypeEntry { id: "air_cooled", name_en: "Air Cooled, Bare Tube Area", name_ru: "Аппарат воздушного охлаждения (АВО)", area_min_m2: 20.0, area_max_m2: 1000.0, base_cost: CostCorrelation { a: 14000.0, b: 720.0, c: 0.76 } },
        EquipmentTypeEntry { id: "cond_vt", name_en: "Condenser, Vertical Tube, Small", name_ru: "Конденсатор вертикальнотрубный", area_min_m2: 10.0, area_max_m2: 200.0, base_cost: CostCorrelation { a: 7500.0, b: 620.0, c: 0.75 } },
        EquipmentTypeEntry { id: "reboiler", name_en: "Reboiler", name_ru: "Кипятильник / Ребойлер", area_min_m2: 20.0, area_max_m2: 800.0, base_cost: CostCorrelation { a: 11000.0, b: 760.0, c: 0.78 } },
        EquipmentTypeEntry { id: "kettle", name_en: "Kettle Reboiler", name_ru: "Кипятильник с паровым пространством (Kettle)", area_min_m2: 20.0, area_max_m2: 800.0, base_cost: CostCorrelation { a: 14500.0, b: 840.0, c: 0.80 } },
        EquipmentTypeEntry { id: "evap_vt", name_en: "Evaporator, Vertical Tube", name_ru: "Выпарной аппарат вертикальнотрубный", area_min_m2: 20.0, area_max_m2: 1500.0, base_cost: CostCorrelation { a: 16000.0, b: 950.0, c: 0.78 } },
        EquipmentTypeEntry { id: "evap_ht", name_en: "Evaporator, Horizontal Tube", name_ru: "Выпарной аппарат горизонтальнотрубный", area_min_m2: 20.0, area_max_m2: 1000.0, base_cost: CostCorrelation { a: 14000.0, b: 890.0, c: 0.77 } },
        EquipmentTypeEntry { id: "evap_fc", name_en: "Evaporator, Forced Circulation", name_ru: "Выпарной аппарат с принудительной циркуляцией", area_min_m2: 30.0, area_max_m2: 1500.0, base_cost: CostCorrelation { a: 24000.0, b: 1250.0, c: 0.80 } },
        EquipmentTypeEntry { id: "evap_ff_s", name_en: "Evaporator, Falling Film, Small", name_ru: "Плёночный выпарной аппарат (малый)", area_min_m2: 10.0, area_max_m2: 200.0, base_cost: CostCorrelation { a: 15000.0, b: 1100.0, c: 0.76 } },
        EquipmentTypeEntry { id: "evap_ff_l", name_en: "Evaporator, Falling Film, Large", name_ru: "Плёночный выпарной аппарат (крупный)", area_min_m2: 200.0, area_max_m2: 2000.0, base_cost: CostCorrelation { a: 28000.0, b: 980.0, c: 0.79 } },
        EquipmentTypeEntry { id: "evap_af", name_en: "Evaporator, Agitated Film", name_ru: "Роторно-плёночный выпарной аппарат", area_min_m2: 2.0, area_max_m2: 60.0, base_cost: CostCorrelation { a: 32000.0, b: 4200.0, c: 0.72 } },
        EquipmentTypeEntry { id: "wh_s", name_en: "Water Heater, Small", name_ru: "Водоподогреватель (малый)", area_min_m2: 5.0, area_max_m2: 100.0, base_cost: CostCorrelation { a: 3500.0, b: 480.0, c: 0.72 } },
        EquipmentTypeEntry { id: "wh_l", name_en: "Water Heater, Large", name_ru: "Водоподогреватель (крупный)", area_min_m2: 100.0, area_max_m2: 800.0, base_cost: CostCorrelation { a: 7200.0, b: 430.0, c: 0.75 } },
        EquipmentTypeEntry { id: "tank_h", name_en: "Tank Heater", name_ru: "Подогреватель в резервуаре", area_min_m2: 5.0, area_max_m2: 200.0, base_cost: CostCorrelation { a: 3000.0, b: 520.0, c: 0.70 } },
    ]
}

/// Returns construction materials & multipliers (`F_M`) matching HINT 2.2.
pub fn material_catalog() -> Vec<MaterialFactorEntry> {
    vec![
        MaterialFactorEntry { id: "cs", name_en: "Carbon Steel", name_ru: "Углеродистая сталь (CS)", factor: 1.00 },
        MaterialFactorEntry { id: "cs_al", name_en: "CS Shell, Aluminum tube", name_ru: "Кожух CS, трубы алюминий", factor: 1.15 },
        MaterialFactorEntry { id: "cs_adm", name_en: "CS Shell, Admiralty tube", name_ru: "Кожух CS, трубы адмиралтейская латунь", factor: 1.25 },
        MaterialFactorEntry { id: "cs_cu", name_en: "CS Shell, Brass/Copper tube", name_ru: "Кожух CS, трубы медь/латунь", factor: 1.30 },
        MaterialFactorEntry { id: "cs_ss304", name_en: "CS Shell, SS 304 Tube", name_ru: "Кожух CS, трубы нерж. сталь SS 304", factor: 1.70 },
        MaterialFactorEntry { id: "cs_ss316", name_en: "CS Shell, SS 316 Tube", name_ru: "Кожух CS, трубы нерж. сталь SS 316", factor: 1.85 },
        MaterialFactorEntry { id: "cs_monel", name_en: "CS Shell, Monel Tube", name_ru: "Кожух CS, трубы монель", factor: 2.30 },
        MaterialFactorEntry { id: "cs_ti", name_en: "CS Shell, Titanium tube", name_ru: "Кожух CS, трубы титан", factor: 2.90 },
        MaterialFactorEntry { id: "cu_brass", name_en: "Copper/Brass", name_ru: "Медь / Латунь", factor: 1.60 },
        MaterialFactorEntry { id: "ss304", name_en: "Stainless Steel, 304", name_ru: "Нержавеющая сталь SS 304", factor: 2.60 },
        MaterialFactorEntry { id: "ss316", name_en: "Stainless Steel, 316", name_ru: "Нержавеющая сталь SS 316", factor: 2.90 },
        MaterialFactorEntry { id: "ss321", name_en: "Stainless Steel, 321", name_ru: "Нержавеющая сталь SS 321", factor: 2.80 },
        MaterialFactorEntry { id: "nickel", name_en: "Nickel", name_ru: "Никель", factor: 4.50 },
        MaterialFactorEntry { id: "titanium", name_en: "Titanium", name_ru: "Титан", factor: 5.50 },
    ]
}

/// Returns all 5 HINT pressure ratings & multipliers (`F_P`).
pub fn pressure_catalog() -> Vec<PressureFactorEntry> {
    vec![
        PressureFactorEntry { id: "150", label: "150 psi (≈ 10 бар)", factor: 1.00 },
        PressureFactorEntry { id: "300", label: "300 psi (≈ 20 бар)", factor: 1.10 },
        PressureFactorEntry { id: "450", label: "450 psi (≈ 31 бар)", factor: 1.18 },
        PressureFactorEntry { id: "600", label: "600 psi (≈ 41 бар)", factor: 1.25 },
        PressureFactorEntry { id: "900", label: "900 psi (≈ 62 бар)", factor: 1.40 },
    ]
}

/// Computes scaled `CostCorrelation { a, b, c }` for the Cost Correlation Wizard.
pub fn estimate_cost_correlation(
    equipment_id: &str,
    material_id: &str,
    pressure_id: &str,
    cepci_current: f64,
) -> Result<CostCorrelation, String> {
    let eq = equipment_catalog()
        .into_iter()
        .find(|e| e.id == equipment_id)
        .ok_or_else(|| format!("Unknown equipment type '{equipment_id}'"))?;
    let fm = material_catalog()
        .into_iter()
        .find(|m| m.id == material_id)
        .map(|m| m.factor)
        .unwrap_or(1.0);
    let fp = pressure_catalog()
        .into_iter()
        .find(|p| p.id == pressure_id)
        .map(|p| p.factor)
        .unwrap_or(1.0);

    let index_ratio = (cepci_current.max(100.0)) / CEPCI_1999_BASE;
    let multiplier = fm * fp * index_ratio;
    Ok(CostCorrelation {
        a: eq.base_cost.a * multiplier,
        b: eq.base_cost.b * multiplier,
        c: eq.base_cost.c,
    })
}

/// Computes Smith (2000, eq. 4.49–4.51) `φ`-factor for mixed cost specifications:
/// `φ_j = (b_1 / b_2)^(1 / c_1) * (A_avg)^(1 - c_2 / c_1)`
/// so that modified film coefficient `h*_j = φ_j * h_j` weights expensive materials/pressures in Bath Area.
pub fn mixed_spec_phi_factor(
    base: CostCorrelation,
    special: CostCorrelation,
    avg_unit_area: f64,
) -> f64 {
    if base.b <= 1e-9 || special.b <= 1e-9 || base.c <= 1e-9 {
        return 1.0;
    }
    let ratio_part = (base.b / special.b).powf(1.0 / base.c);
    let exp_diff = 1.0 - (special.c / base.c);
    if exp_diff.abs() < 1e-9 || avg_unit_area <= 1e-9 {
        ratio_part
    } else {
        ratio_part * avg_unit_area.powf(exp_diff)
    }
}
