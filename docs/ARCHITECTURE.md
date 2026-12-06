# Архитектура `hinttoR` (v2 — Engineering Workstation Architecture)

> **Статус:** утверждаемая целевая архитектура для чистой пересборки приложения после полного аудита оригинала HINT 2.2 ([HINT_ORIGINAL_SPEC.md](HINT_ORIGINAL_SPEC.md)) и синтеза теории пинч-анализа ([THEORY_DIGEST.md](THEORY_DIGEST.md)).
> **Принцип разделения:** расчётная термодинамика, графика/UI и системный слой ОС строго разделены. Модуль ИИ-ассистента (`crates/hint-ai`) **отложен** до полной реализации и отладки инженерного ядра и рабочей станции.

---

## 1. Высокоуровневая архитектура системы

```mermaid
flowchart TB
    subgraph Frontend["UI Рабочей станции (ui/ — React 19 + TypeScript + Vite + Tailwind v4)"]
        Shell["Desktop Workbench Shell\nMenuBar · Toolbar · Docks · StatusBar"]
        Grid["Interactive Grid Diagram\nSVG/Canvas · Direct Manipulation · Splits · Loops"]
        Charts["ScientificChart Engine\nCC · GCC · Cascade · DFP · SuperTarget · Exergy · Retrofit"]
        Tables["Engineering Data Grids\nStreams · Exchangers · Utilities · Diagnostics · RPA · NAM"]
        Store["Workspace Store + Undo/Redo History"]
    end

    subgraph Bridge["Tauri v2 Runtime (src-tauri/)"]
        IPC["Typed IPC Commands\nProject · Targeting · HEN · Loops · Utilities · Exergy · Retrofit · Export"]
        FS["Native File I/O & Dialogs\n.int · .hint.json · .dat · .svg · .html"]
    end

    subgraph Core["Расчётное ядро (crates/hint-core — 100% pure Rust, no UI deps)"]
        Model["model & document\nStreams (Linear/Latent/Non-Linear) · Utilities · Splits · IntegrityAreas"]
        IO["io / legacy_int\n.int v22 Import & Export · CP1251 · .hint.json"]
        Pinch["pinch & utilities\nPTA · Stream ΔTi · Cascade · CC/GCC · Pockets · Multiple Utilities · Utility Pinch"]
        Target["targeting\nBath Area (1-1 & 1-2) · N_min · N_shells (Ahmad-Smith) · Φ-weighted CAPEX · TAC · Threshold"]
        Thermal["thermal & cost_catalog\n10 HINT Nu Correlations · Wall/Fouling U · 22 HX Cost Models · Lang Factor"]
        Hen["hen & feasibility\nPDM · CP/N Rules · Stream Splits · Parametric Specs · T-Q Profiles · DFP · RPA"]
        Graph["loops & disturbances\nNAM · MaxTree · Loops/Paths · Energy Relaxation · Disturbances Matrix"]
        Adv["exergy · sensitivity · retrofit\nCarnot η_c · Exergy CC/GCC · Sensitivity · Area Efficiency α · Network Pinch"]
        Report["report\nHTML / Markdown Engineering Report Builder"]
    end

    Shell --> Store
    Grid --> Store
    Charts --> Store
    Tables --> Store
    Store <--> IPC
    IPC <--> Core
    FS <--> IO
    FS <--> Report
```

---

## 2. Принципы проектирования

1. **Единый источник истины (Single Source of Truth):**
   - Фронтенд **никогда не дублирует** термодинамические расчёты. Любое изменение проекта (`WorkspaceDocument`) отправляется в Rust через Tauri IPC и возвращает атомарный типизированный снимок `WorkspaceAnalysis` (< 1–3 мс на типовых задачах из 5–50 потоков).
   - История **Undo / Redo** строится на иммутабельных снимках `WorkspaceDocument` на стороне UI-стора — отмена/повтор любого действия (перемещение ТО, сплит, сдвиг по петле, правка потока) гарантированно консистентна.
2. **Точность + преемственность с HINT 2.2:**
   - Полная обратная совместимость со старыми файлами `.int` (импорт, а на следующем этапе и экспорт) с корректной перекодировкой `Windows-1251` → `UTF-8`.
   - Открытый, версионируемый и читаемый формат `.hint.json` для новых проектов.
   - Двойной контур верификации: **Golden-тесты** против оригинального `IntEn.exe` (допуск `1e-4`) + теоретические тесты по примерам из монографии Смита и др. (2000).
3. **Zero-Friction Standalone дистрибуция:**
   - Десктопный бинарник `hinttoR.exe` собирается как автономный исполняемый файл (`cargo build --release -p hinttor-app --features custom-protocol`), не требующий установки ActiveX, Runtime-фреймворков или регистрации `.ocx` в реестре Windows 11.
4. **Оффлайн-устойчивость сборки:**
   - Минимум внешних зависимостей в `hint-core` (`serde`, `serde_json` — без тяжёлых сетевых/C-библиотек). Научная графика и Grid Diagram пишутся на чистом TypeScript/SVG/Canvas с полным контролем внешнего вида и векторного экспорта.

---

## 3. Детальная структура Cargo Workspace

```text
hinttoR/
├── Cargo.toml                  # Workspace: crates/hint-core, src-tauri
├── crates/
│   └── hint-core/              # Независимая библиотека расчётов (Rust 2024)
│       ├── src/
│       │   ├── lib.rs
│       │   ├── model.rs        # Project, Stream (linear/latent/piecewise/expr), PhysicalProps, Utility, IntegrityArea
│       │   ├── document.rs     # WorkspaceDocument (.hint.json v2, миграция из v1)
│       │   ├── cp1251.rs       # Декодер/кодер Windows-1251 <-> UTF-8
│       │   ├── legacy_int.rs   # Парсер и (v2) экспортёр .int v22 (истинный 212-байтный заголовок)
│       │   ├── pinch.rs        # PTA, stream-specific ΔT_i, Heat Cascade, CC, GCC, карманы, пороговые задачи
│       │   ├── utilities.rs    # [NEW] Множественные утилиты, UGCC, Combine/Fit, утилитные пинчи, КПД печи
│       │   ├── thermal.rs      # [NEW] 10 корреляций Nu/h (HINT), стенка/загрязнения, U, F_T(R,P)
│       │   ├── cost_catalog.rs # [NEW] 22 типа ТО, 26 материалов, 5 давлений, CEPCI, Lang Factor, φ-веса
│       │   ├── targeting.rs    # Bath Area (1-1 и 1-2), N_min, N_shells (Ahmad-Smith), AP/BP CAPEX, Super-Targeting
│       │   ├── feasibility.rs  # PDM Above/Below Pinch, CP-таблица, матрица пар, авто-подсказка сплитов, CP-отношения
│       │   ├── hen.rs          # Сетка ТО, параметрические привязки, сплиты, T-Q профили, DFP, диагностика, RPA
│       │   ├── loops.rs        # NAM (+ .dat), MaxTree, Loops & Paths, сдвиг ΔQ, Cost Analysis, Disturbances Matrix
│       │   ├── exergy.rs       # [NEW] Carnot η_c, Exergy CC/GCC, σT_0, таблица необратимости по ТО
│       │   ├── retrofit.rs     # [NEW] Площадь-Энергия A(E), эффективность α (const/inc), окупаемость, Network Pinch
│       │   ├── sensitivity.rs  # [NEW] Параметрический анализ сети + Plus/Minus диагностика
│       │   └── report.rs       # [NEW] Генератор структурированных HTML / Markdown отчётов
│       └── tests/
│           ├── sample_int_files.rs   # Golden-тесты на 9 реальных .int-файлах
│           └── smith_textbook.rs     # [NEW] Эталонные примеры из Смита (2000): 1-2 секции, БСК, DFP, RPA, Exergy, Retrofit
├── src-tauri/                  # Тонкий десктопный хост Tauri v2
│   ├── src/
│   │   ├── lib.rs              # Регистрация IPC-команд и плагинов
│   │   ├── commands/           # Разбито по доменам: io.rs, analysis.rs, hen.rs, loops.rs, tools.rs
│   │   └── main.rs
│   └── tauri.conf.json
├── ui/                         # Новая рабочая станция (см. docs/UI_UX_SPEC.md)
└── docs/                       # Полная инженерная и проектная документация
```

---

## 4. Аудит текущего состояния `hint-core` и план доработок (Gap Analysis)

Существующее ядро `hint-core` уже обладает крепким фундаментом (**16/16 тестов проходят, 0 предупреждений `clippy`**), но аудит оригинала и теории выявил конкретные пробелы, которые нужно закрыть при пересборке:

| Модуль / Возможность | Текущий статус (v1) | Что нужно доработать в v2 | Приоритет |
| :--- | :--- | :--- | :-: |
| **`legacy_int.rs`** | Читает потоки со сдвигом заголовка 224 Б (теряет `op_cost`, `lang_factor`, `payback`, 20 физсвойств, утилиты/ТО) | Перевести на истинный **212-байтный заголовок**, читать экономику, `h_util`, 20 физсвойств; после сверки `Serialize` в Ghidra — добавить утилиты/ТО и экспорт `.int` | **P0** |
| **`pinch.rs`** | PTA, каскад, фазовые переходы, СК, БСК (глобальный $\Delta T_{\min}$) | Добавить **индивидуальные потоковые вклады $\Delta T_i$**, детекцию **пороговых задач ($\Delta T_{\text{порог}}$)**, выделение **карманов рекуперации БСК** и фильтрацию по **`Integrity Areas`** | **P0** |
| **`utilities.rs`** | Одиночная горячая и холодная утилита в `CostModel` | **Множественные уровни утилит** (пар ОВД/ВД/СД/НД, печь с $T_{\text{теор}}/T_{\text{росы}}$, ОВ, хладагенты), **UGCC**, автоподгонка `Fit to process GCC`, **утилитные пинчи** | **P0** |
| **`targeting.rs`** | Bath Area (1-1), $N_{\min}$, глобальный CAPEX, $\Delta T_{\min}$ sweep/opt | Добавить **1–2 поправку $F_k$** в формулу Бата, **целеуказание числа секций $N_{\text{секц}}$ (Ahmad–Smith)**, **$A_{\text{секц,max}}$**, разбиение CAPEX **Above/Below Pinch**, **$\phi$-веса** для разных материалов, детектор **топологических ловушек** | **P0** |
| **`hen.rs`** | Постановка ТО (`AbovePinch`/`BelowPinch`/`FromInlets`), сплиты, $F_T$, RPA, 3 золотых правила | Добавить **параметрические привязки температур** (как в HINT Dialog 138: к `T_pinch`, к выходу/входу другого ТО), **индивидуальные $T$-$Q$ профили ТО** (для инспектора), **данные для Driving Force Plot (DFP)**, проверку перекрытия температурных интервалов и зон целостности, **сдвиг по температурному диапазону сплита** | **P0** |
| **`thermal.rs` + `cost_catalog.rs`** | Не реализовано | **10 корреляций теплоотдачи HINT** (`Nu`/`h`), тепловой расчёт стенки и загрязнений ($1/U = 1/\alpha_1 + r_1 + \delta/\lambda + r_2 + 1/\alpha_2$ из НПЗ-кейса), **22 типа ТО**, **Lang Factor** (9 статей × 3 типа производств), CEPCI-индексация | **P1** |
| **`loops.rs`** | NAM (+ `.dat`), MaxTree, поиск петель и путей, `apply_shift`, `analyze_shift_cost` | Добавить **матрицу передачи возмущений (`Disturbances Transmission Matrix`)** и визуальную привязку к новым параметрическим спецификациям | **P1** |
| **`exergy.rs`** | Не реализовано | Фактор Карно $\eta_c = 1 - T_0/T$, $T_{LM}$, **Exergy CC**, **Exergy GCC**, расчёт $\sigma T_0$ и таблица `Target vs Installed` (`Rational Efficiency`) по каждому ТО | **P1** |
| **`retrofit.rs`** | Не реализовано | Кривая `Площадь — Энергия` $A(E)$, эффективность $\alpha$ (постоянная и инкрементальная), расчёт срока окупаемости $\tau_{\text{ок}}$, диагностика **Сетевого пинча ($R_{\max}$)** и чек-лист 4 структурных модификаций | **P2** |
| **`sensitivity.rs` + `report.rs`** | Не реализовано | Анализ чувствительности по дереву параметров (`2..150` точек), подсказки **Plus/Minus** по потокам, генератор HTML/Markdown-отчётов | **P2** |

---

## 5. Контракт IPC (`src-tauri` ↔ `ui`)

Чтобы интерфейс работал мгновенно и без лишних round-trip'ов:
1. **Единая команда расчёта `analyze_workspace(document, options)`** возвращает полный объект `WorkspaceAnalysis` (каскад, СК, БСК + карманы, утилитные пинчи, целеуказание 1-1/1-2, DFP, реализуемость, оценка сети + $T$-$Q$ профили всех ТО, диагностика, RPA, NAM, петли/пути, эксергия при включении).
2. **Тяжёлые / параметрические команды вызываются по запросу:**
   - `sweep_dt_min_cmd` — кривые супертаргетинга и поиск $\Delta T_{\min,\text{opt}}$ / $\Delta T_{\text{порог}}$;
   - `fit_utilities_gcc_cmd` — автоматическое распределение множественных утилит по БСК;
   - `estimate_htc_cmd` / `estimate_cost_correlation_cmd` — мастера $h$ и стоимости;
   - `analyze_shift_cost_cmd` — кривая стоимости по петле/пути;
   - `run_sensitivity_cmd` — параметрический прогон чувствительности;
   - `analyze_retrofit_cmd` — целеуказание реконструкции и диагностика сетевого пинча;
   - `export_report_cmd` / `export_int_cmd` — экспорт отчёта и файлов.
3. **Команды мутации с валидацией в Rust:** `place_exchanger_cmd`, `update_exchanger_cmd`, `remove_exchanger_cmd`, `set_stream_split_cmd`, `apply_loop_path_shift_cmd`, `auto_calculate_split_temps_cmd`.

---

## 6. Дорожная карта пересборки приложения (Phased Rebuild Plan)

Вся работа ведётся в ветках от `dev` по [docs/GIT_WORKFLOW.md](GIT_WORKFLOW.md):

1. **Фаза A — Документация и аудит (текущий этап, ветка `docs/theory-audit-and-architecture`):**
   - `docs/THEORY_DIGEST.md`, `docs/HINT_ORIGINAL_SPEC.md`, `docs/INT_FORMAT.md`, `docs/ARCHITECTURE.md`, `docs/UI_UX_SPEC.md`, обновлённые `README.md` и `DEVLOG.md`.
2. **Фаза B — Апгрейд ядра `hint-core` v2 (`feat/core-v2-upgrade`):**
   - Истинный 212-байтный парсер `.int` + экономика и 20 физсвойств;
   - Потоковые $\Delta T_i$, пороговые задачи, карманы БСК, множественные утилиты и утилитные пинчи;
   - Целеуказание числа секций 1–2 ($N_{\text{секц}}$ Ahmad–Smith), AP/BP CAPEX, $\phi$-веса, DFP, $T$-$Q$ профили аппаратов;
   - Модули `thermal.rs` (10 корреляций + стенка/загрязнения), `cost_catalog.rs` (22 типа + Lang Factor), `exergy.rs`, `retrofit.rs` (кривая $A(E)$ и $\alpha$), `disturbances` в `loops.rs`.
   - Покрытие unit- и Golden-тестами по `1.int` и примерам Смита (2000).
3. **Фаза C — Полная пересборка рабочей станции UI v2 (`feat/ui-workstation-v2`):**
   - Каркас Desktop Workbench (светлая тема Engineering Paper + переключатель тёмной темы, MenuBar, Toolbar, сворачиваемые доки `Проводник`, `Инспектор`, `Нижний док`, `StatusBar`, `Undo/Redo`, `Split View`);
   - Новая **интерактивная Grid Diagram** с прямым соединением потоков (`Ctrl+клик`), подсветкой $CP$-реализуемости, визуальными ветвями сплитов, показом утилит и контуров петель;
   - Единый движок графиков `ScientificChart` (СК, БСК с карманами и слайдерами утилит, Каскад, DFP с аппаратами, 4-панельный Супертаргетинг, Kemper-сравнение, Эксергия, Реконструкция, $T$-$Q$ профиль ТО в инспекторе);
   - Модальные мастера ($h$, Стоимость, Lang Factor, Нелинейные потоки, Отчёт HTML/MD).
4. **Фаза D — Сборка и верификация релиза (`feat/release-v2-exe`):**
   - Пересборка автономного `hinttoR.exe` (`--release --features custom-protocol`);
   - Точечная сверка таблиц стоимости и сериализации в Ghidra + прогон контрольных проектов.
5. **Фаза E (отложено по решению пользователя) — `crates/hint-ai`:**
   - Подключение ИИ-ассистента с tool-calling к уже стабильному ядру и интерфейсу.
