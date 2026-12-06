# Архитектура `Hitori` (ранее `hinttoR`, v2 — Engineering Workstation Architecture)

> **Статус:** **реализована в v2** (ветки `feat/core-v2-upgrade` и `feat/ui-workstation-v2`, вмержены в `dev`, **23/23 теста PASS**, **0 предупреждений `clippy`**, **0 ошибок TypeScript**, собран автономный `hinttoR.exe` v2). Основана на аудите оригинала HINT 2.2 ([HINT_ORIGINAL_SPEC.md](HINT_ORIGINAL_SPEC.md)) и синтезе теории пинч-анализа ([THEORY_DIGEST.md](THEORY_DIGEST.md)).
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

## 4. Покрытие модулей `hint-core` v2 (Статус реализации)

Ядро `hint-core` обновлено до v2 (**23/23 теста проходят, 0 предупреждений `clippy`**), все ключевые пробелы v1 закрыты:

| Модуль / Возможность | Реализовано в v2 | Остаток / Бэклог | Статус |
| :--- | :--- | :--- | :-: |
| **`legacy_int.rs`** | Истинный **212-байтный заголовок**, экономика (`op_cost`, `h_util`, `interest_rate`, `lang_factor`, `payback_years`), 20 физсвойств, `CP1251`, кусочно-линейные потоки, автоопределение `°C`/`K` | После сверки `Serialize` в Ghidra — чтение сохранённых ТО/утилит и обратный экспорт `.int` | **Готово (чтение)** |
| **`pinch.rs`** | PTA, потоковые вклады $\Delta T_i$, детектор пороговых задач ($\Delta T_{\text{порог}}$), выделение **карманов рекуперации БСК**, **DFP**, фильтрация по **`Integrity Areas`** | — | **Готово** |
| **`utilities.rs`** | Множественные уровни утилит, UGCC, автоподгонка `fit_utilities_to_gcc`, детекция **утилитных пинчей**, расчёт печи (`evaluate_furnace`) | — | **Готово** |
| **`targeting.rs`** | Bath Area 1–1 и 1–2 ($F_k$), точное число секций 1–2 (**Ahmad–Smith** + $A_{\text{секц,max}}$), разбиение CAPEX AP/BP, $\phi$-веса для разнородных материалов, детектор топологических скачков | — | **Готово** |
| **`hen.rs`** | Постановка ТО (`AbovePinch`/`BelowPinch`/`FromInlets`), сплиты, $F_T$, RPA, 3 золотых правила, **$T$-$Q$ профили ТО**, **DFP-сегменты**, проверка зон целостности | Параметрическая привязка температур к выходу соседнего ТО (Dialog 138) | **Готово** |
| **`thermal.rs` + `cost_catalog.rs`** | Все **10 корреляций теплоотдачи HINT** (`Nu`/`h`), поверочный расчёт стенки/загрязнений (НПЗ), **23 типа ТО**, 14 материалов ($F_M$), 5 давлений ($F_P$), **CEPCI 1999 = `390.6`**, **Lang Factor** (9 статей × 3 типа) | Точечная сверка констант 22 типов ТО в Ghidra | **Готово** |
| **`loops.rs`** | NAM (+ `.dat`), MaxTree, поиск петель и путей, `apply_shift`, `analyze_shift_cost`, **Матрица передачи возмущений (`DisturbancesMatrix`)** | — | **Готово** |
| **`exergy.rs`** | Фактор Карно $\eta_c$, $T_{LM}$, **Exergy CC**, **Exergy GCC**, $\sigma T_0$ и таблица `Target vs Installed` (`Rational Efficiency`) по ТО (сверена с Табл. 8.2 Смита) | — | **Готово** |
| **`retrofit.rs`** | Кривая `Площадь — Энергия` $A(E)$, эффективность $\alpha$ (`ConstantAlpha`/`IncrementalAlpha`), срок окупаемости, диагностика **Сетевого пинча** и 4 структурные модификации | — | **Готово** |
| **`sensitivity.rs` + `report.rs`** | Параметрический анализ чувствительности + эластичности, подсказки **Plus/Minus** по потокам, генератор 6-секционных **HTML / Markdown** отчётов | — | **Готово** |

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

1. **Фаза A — Документация и аудит (`docs/theory-audit-and-architecture`) — ВЫПОЛНЕНО:**
   - `docs/THEORY_DIGEST.md`, `docs/HINT_ORIGINAL_SPEC.md`, `docs/INT_FORMAT.md`, `docs/ARCHITECTURE.md`, `docs/UI_UX_SPEC.md`, обновлённые `README.md` и `DEVLOG.md`.
2. **Фаза B — Апгрейд ядра `hint-core` v2 (`feat/core-v2-upgrade`) — ВЫПОЛНЕНО:**
   - Истинный 212-байтный парсер `.int` + экономика и 20 физсвойств;
   - Потоковые $\Delta T_i$, пороговые задачи, карманы БСК, множественные утилиты и утилитные пинчи;
   - Целеуказание числа секций 1–2 ($N_{\text{секц}}$ Ahmad–Smith), AP/BP CAPEX, $\phi$-веса, DFP, $T$-$Q$ профили аппаратов;
   - Модули `thermal.rs`, `cost_catalog.rs`, `exergy.rs`, `retrofit.rs`, `sensitivity.rs`, `report.rs`, `disturbances` в `loops.rs` + 23 теста (включая 7 эталонных тестов по Смиту 2000) и 22 IPC-команды в `src-tauri/`.
3. **Фаза C — Полная пересборка рабочей станции UI v2 (`feat/ui-workstation-v2`) — ВЫПОЛНЕНО:**
   - Каркас Desktop Workbench (светлая тема Engineering Paper + тёмная тема, MenuBar, Toolbar, сворачиваемые доки `Проводник`, `Инспектор`, `Нижний док`, `StatusBar`, `Undo/Redo`, `Split View`);
   - Новая **интерактивная Grid Diagram** с прямым соединением потоков, подсветкой $CP$-реализуемости, визуальными ветвями сплитов, шинами утилит и контурами петель;
   - Единый движок графиков `ScientificChart` (8 инженерных диаграмм + $T$-$Q$ профиль ТО в инспекторе);
   - 6 модальных мастеров (`h`, Поверочный расчёт НПЗ, Стоимость + Lang Factor, PDM-помощник, Зоны целостности, Отчёт HTML/MD).
4. **Фаза D — Сборка и верификация релиза — ЧАСТИЧНО ВЫПОЛНЕНО:**
   - [x] Пересборка и верификация автономного `hinttoR.exe` v2 (`--release --features custom-protocol`, 10.2 МБ);
   - [ ] Точечная сверка таблиц стоимости и бинарной сериализации ТО в Ghidra + экспорт обратно в `.int`.
5. **Фаза E (отложено по решению пользователя) — `crates/hint-ai`:**
   - Подключение ИИ-ассистента с tool-calling к уже стабильному ядру и интерфейсу.
