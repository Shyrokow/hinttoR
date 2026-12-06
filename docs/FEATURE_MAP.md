# Карта функционала и UI оригинального Hint 2.2 (`IntEn.exe`)

Извлечено из PE-ресурсов (`RT_MENU`, `RT_DIALOG`, `RT_STRING`) файла `Hint/IntEn.exe` (Hint Version 2.2, May 2007, C++/MFC).

## 1. Внешние ActiveX-зависимости оригинала (подлежат полной замене)
| Файл | Назначение в оригинале | Замена в `hinttoR` |
| :--- | :--- | :--- |
| `Cascada.ocx` | Визуализация теплового каскада | Нативный компонент UI + расчёт в `hint-core` |
| `ExtMSFlexGrid.ocx` + `Msflxgrd.ocx` | Таблицы потоков, ТО, утилит | Современная таблица (TanStack Table / AG Grid) |
| `ExtScript.ocx` + `msscript.ocx` | Вычисление пользовательских формул $H(T)$ | Безопасный парсер выражений на Rust (`meval`/`evalexpr`) |
| `Mschrt20.ocx` | Графики кривых и анализа $\Delta T_{\min}$ | Интерактивные графики (ECharts / Plotly) |
| `ScrollCtrl.ocx` | Скроллинг диаграммы сетки | Интерактивный Canvas/SVG с pan & zoom |
| `Msinet.ocx` | Рассылка/обратная связь 2007 г. | Не переносится |

---

## 2. Полная структура главного меню (`Menu 129`)

### `File` / `Edit` / `View`
* **File:** New, Open (`.int`), Save, Save As, Print, Print Preview, Printer Setup, Recent Files, Exit.
* **Edit:** Undo, Redo, Copy.
* **View:** Toolbars (Standard, Main, Diagram, Loops & Paths, Integrity Areas), Status Bar, **Stream Table**, **Object Viewer**.

### `Streams` (Потоки)
* **Add / Delete** (линейные $m \cdot c_p = \text{const}$ и нелинейные $H = f(T)$, $T = f(H)$).
* **Split:** New, Modify, Delete, Calculate temperatures.
* **Cascade** (Problem Table Algorithm, $\Delta T_{\min}$, минимальные горячие/холодные утилиты, пинч).
* **Feasibility:** Above Pinch, Below Pinch, Feasible Matches Table, «Use feasibility dialogs to define heat exchangers».
* **Area Target** (целевая площадь теплообмена).
* **Cost Target** (целевые капитальные, эксплуатационные и суммарные затраты).
* **Integrity Areas** (зоны целостности — группировка потоков).
* **Properties** (температуры, $h$, физические свойства, корреляции стоимости).

### `Heat Exchangers` (Теплообменники)
* **Add / Delete / Modify / Properties / Format**.
* **Errors** (проверка термодинамических и топологических ошибок).
* **Area & Cost** (расчёт площади и стоимости каждого ТО).
* **Results / Table** (сводные таблицы и детальные результаты по ТО).
* **Remaining Problem** (Remaining Problem Analysis — оценка штрафа на площадь/энергию).
* **Matches across the pinch** (поиск переноса тепла через пинч).

### `Utilities` (Утилиты)
* **Add / Delete / Properties / Table**.
* **Combine** (комбинирование нескольких уровней горячих/холодных утилит).
* **Cost** (расчёт эксплуатационных затрат, \$/год).
* **Show** (отображение на диаграммах).

### `Loops & Paths` (Петли и пути)
* **Add / Analysis** (перераспределение тепловой нагрузки по петле/пути и влияние на стоимость).
* **NAM & Maximum Tree** (Node Adjacency Matrix — матрица смежности узлов, экспорт в `.dat`).
* **Search / Previous / Next** (поиск и навигация по петлям и путям).
* **Disturbances** (Disturbances Transmission Matrix — матрица передачи возмущений).

### `Diagram` (Диаграммы)
* **Основные:** Composite Curves, Composite Curves with Utilities, Grand Composite Curve (GCC), Available Temperature Difference, **Grid Diagram**.
* **Эксергетические:** Exergy Composite Curves, Exergy Grand Composite Curves, Available Exergy.
* **Анализ по $\Delta T_{\min}$:** Energy Targets, Area Target, Pinch Temperature, Minimum Number of Heat Exchangers, Cost Targets (Operating / Capital / Total Cost), **More Plots** (произвольные оси X/Y).
* **Loops & Paths:** Cost Analysis in a Loop or Path.
* **Форматирование и экспорт:** Format, Export, Save.

### `Tools` (Инструменты)
* **Optimization:** Optimum $\Delta T_{\min}$.
* **Sensitivity:** Анализ чувствительности по дереву параметров (`Range` / `User-defined points`).
* **Exergy Analysis:** Эксергетический анализ ($T_{\text{amb}}$ в K).
* **Autosave** и **Report** (конструктор отчёта по всем разделам).

---

## 3. Ключевые диалоги с нетривиальными формулами (кандидаты на сверку в Ghidra)
1. **ID 306 / 307 / 308 — `Cost Correlation Estimation Wizard` (3 шага):** тип теплообменника, интервал применимости, материал конструкции, рабочее давление, базовый индекс стоимости завода 1999 г.
2. **ID 267 — `Lang Factor`:** коэффициенты Ланга по типу технологического процесса.
3. **ID 153 / 155 / 272 — `Area Target`, `Cost Target`, `Area and Cost`:** точные формулы расчёта площади (Bath formula / поправочный коэффициент $F_T$ / число корпусов) и годовых затрат.
4. **ID 156 — `Heat Transfer Coefficients`:** оценка $h$ по физическим свойствам.
5. **ID 249 / 317 — `Exergy Analysis`:** расчёт эксергии потоков и целей.
6. **ID 250 / 252 / 261 — `Sensitivity Analysis` & `Calculation Sequence`.**
