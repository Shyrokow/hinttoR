# Архитектура `hinttoR` (Rust + Tauri v2 + ИИ)

## 1. Общая схема

```mermaid
flowchart LR
    UI["Frontend (Tauri v2 + React + TS)\nGrid Diagram (Canvas/SVG)\nPlots (ECharts/Plotly)\nAI Copilot Panel"]
    IPC["Tauri IPC Commands"]
    CORE["crates/hint-core (Rust)\nPinch / Cascade / Area & Cost\nHEN / Loops & Paths / Exergy\n.int Importer & .hint.json"]
    AI["crates/hint-ai (Rust)\nLLM Provider (Gemini / OpenAI / Ollama)\nTool-Calling к hint-core\nПарсинг таблиц и отчёты"]

    UI <--> IPC
    IPC <--> CORE
    IPC <--> AI
    AI <--> CORE
```

---

## 2. Модули Cargo Workspace

### `crates/hint-core` — расчётное ядро (без зависимостей от UI)
* `model`: `Project`, `Stream` (линейные/нелинейные/фазовый переход), `Split`, `HeatExchanger`, `Utility`, `CostCorrelation`, `IntegrityArea`.
* `io`:
  * `legacy_int` — парсер бинарных файлов `.int` (`byteorder` + `encoding_rs` для `Windows-1251` → `UTF-8`);
  * `json` — современный формат `.hint.json` (`serde_json`).
* `pinch`: Problem Table Algorithm (PTA), тепловой каскад, поиск пинча (включая множественные пинчи), Composite Curves, Grand Composite Curve, Available $\Delta T$.
* `targeting`: Area Target (Bath formula), Cost Target (CAPEX / OPEX / Total Cost, Lang Factor, корреляции стоимости), $\Delta T_{\min}$-свипы и оптимизация (распараллеливание через `rayon`).
* `hen`: проверка реализуемости (Above/Below Pinch), расчёт теплообменников (LMTD, $F_T$, площадь, стоимость), Remaining Problem Analysis, поиск переноса тепла через пинч.
* `graph`: Node Adjacency Matrix (NAM), максимальное дерево, поиск петель и путей (`Loops & Paths`), матрица передачи возмущений.
* `exergy` & `sensitivity`: эксергетический анализ ($T_{\text{amb}}$), анализ чувствительности.

### `crates/hint-ai` — ИИ-ассистент инженера
Главный принцип: **LLM не считает термодинамику «в уме»**, а работает через **Tool-Calling** поверх `hint-core`:
* **Со-проектирование HEN:** ИИ получает текущее состояние проекта, вызывает `check_feasibility`, `find_cross_pinch`, `simulate_exchanger`, предлагает оптимальные пары потоков/разбиения и объясняет инженерный смысл.
* **Оптимизация:** помогает анализировать компромиссы CAPEX vs OPEX, петли и пути, подбор утилит.
* **Умный импорт:** извлечение таблицы потоков из Excel / CSV / текста / PDF / скриншота напрямую в `Project`.
* **Отчёты:** генерация структурированных инженерных и учебных отчётов в Markdown/PDF.

### `src-tauri` + `ui`
* `src-tauri` — тонкий слой Tauri v2 (IPC-команды, файловые диалоги, хранение API-ключей, стриминг ответов ИИ).
* `ui` — React + TypeScript + Tailwind:
  * интерактивная **Grid Diagram** (Canvas/SVG с drag-and-drop теплообменников, зумом, подсветкой пинча и нарушений);
  * графики кривых (Composite, GCC, $\Delta T_{\min}$, Exergy);
  * встроенная боковая панель **AI Copilot**.

---

## 3. Стратегия верификации точности
1. **Ghidra (точечный реверс):** используется для сверки конкретных формул и встроенных таблиц коэффициентов из `Hint/IntEn.exe` (мастер стоимости 1999 г., Lang Factor, оценка $h$, эксергия, нелинейные потоки).
2. **Golden-тесты:** результаты `hint-core` автоматически сверяются с эталонными расчётами оригинального HINT 2.2 на реальных `.int`-файлах с допуском `1e-4`.

---

## 4. Дорожная карта
1. **Этап 0 (сейчас):** установка инструментов (`rustup`, `Ghidra` + JDK), завершение спецификации `.int`, инициализация Git (`main`/`dev`).
2. **Этап 1 (MVP ядра):** `hint-core` — парсер `.int`, PTA, каскад, Composite/GCC, Golden-тесты.
3. **Этап 2 (MVP UI):** Tauri v2 — загрузка `.int`, таблица потоков, каскад, интерактивные графики.
4. **Этап 3 (HEN + Экономика):** интерактивная Grid Diagram, теплообменники, утилиты, Area/Cost Targeting, Loops & Paths (сверка формул через Ghidra).
5. **Этап 4 (ИИ):** подключение `hint-ai` (API + Ollama), tool-calling, умный импорт, генерация отчётов.
6. **Этап 5 (Полный паритет):** нелинейные потоки, эксергия, Sensitivity Analysis, Integrity Areas.
