# Дневник разработки `hinttoR` (DEVLOG)

Здесь фиксируется вся история исследования оригинала, архитектурные решения, прогресс и следующие шаги.

---

## 2026-12-06 — День 1: Разведка оригинала, ресурсов `IntEn.exe` и формата `.int`

### Что сделано
1. **Идентификация программы:**
   * Изучена папка `Hint/` (`IntEn.exe`, 4 кастомных `.ocx`, 4 стандартных Microsoft ActiveX `.ocx`).
   * По метаданным PE (`Aplicación MFC IntEn`, `Dpto. Ingeniería Química`, `ProyectoCascada`) программа однозначно определена как **HINT Version 2.2 (May 2007)** — образовательное ПО для пинч-анализа и синтеза сетей теплообменников (Ángel Martín & Fidel A. Mato, Universidad de Valladolid, Испания).
2. **Извлечение структуры UI без запуска/декомпиляции:**
   * Написан Python-парсер PE-секции `.rsrc` для `IntEn.exe`.
   * Выгружены все **11 меню** и **87 диалоговых окон** (сохранено в [docs/FEATURE_MAP.md](docs/FEATURE_MAP.md)).
3. **Анализ формата проектных файлов `.int`:**
   * Проанализированы 9 реальных `.int`-файлов (выпарка, ректификация, сахарное производство, газофракционирование — от 1 до 17 потоков).
   * Установлено, что `.int` — бинарная сериализация **MFC `CArchive`**.
   * Подтверждена структура: **224-байтный заголовок** (версия `22`, `num_streams`, $\Delta T_{\min}$, дефолтные коэффициенты стоимости $a, b, c$, границы диаграммы) + **массив потоков** (322 байта на линейный поток + `CString` в `Windows-1251`) + блок `LOGFONT` (`Arial`) + опциональные блоки утилит/теплообменников.
   * Подробная спецификация записана в [docs/INT_FORMAT.md](docs/INT_FORMAT.md).
4. **Архитектура и документация:**
   * Выбран целевой стек: **Rust (`hint-core` + `hint-ai`) + Tauri v2 (React/TS)** с ИИ-ассистентом через tool-calling к расчётному ядру.
   * Согласована стратегия верификации точности: **Ghidra** (точечное чтение формул/таблиц коэффициентов) + **Golden-тесты** против оригинального HINT 2.2.
   * Созданы [README.md](README.md), [DEVLOG.md](DEVLOG.md), [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [docs/FEATURE_MAP.md](docs/FEATURE_MAP.md), [docs/INT_FORMAT.md](docs/INT_FORMAT.md) и [.gitignore](.gitignore).
5. **Проверка окружения:**
   * Есть: `Git 2.56.1`, `Python 3.12.10`, `Node v26.14.0`.
   * Нужно установить: `Rust (rustup/cargo)`, `OpenJDK 21 + Ghidra`, `MSVC Build Tools` (если отсутствуют).
6. **Научная статья (Martín & Mato, 2008):**
   * Найден точный DOI: `10.1016/j.ece.2007.08.001` (*Education for Chemical Engineers*, Vol. 3, Issue 1, June 2008, pp. e6–e14). Прямого открытого PDF на `uva.es` нет; требуется либо OpenAlex/институциональный доступ, либо ручное добавление PDF в `docs/papers/`.

### Следующие шаги
* [x] Установить `rustup` (`rustc 1.100.1`, `cargo 1.100.1`) и `OpenJDK 21` (`Temurin 21.0.13`) — решена проблема с корневым сертификатом `GlobalSign Root R46` через `certutil`.
* [x] Зафиксировать первый коммит в Git (`main` → `dev`) и создать ветку `feat/hint-core-init` (идентичность `Shyrokow`).
* [x] Поднять Cargo workspace (`crates/hint-core`): модели, декодер `Windows-1251`, парсер `.int`, алгоритм пинч-анализа (PTA, тепловой каскад, фазовые переходы, Composite / Grand Composite Curves) и интеграционные тесты на всех 9 `.int`-файлах (`cargo check --tests` проходит без ошибок и предупреждений).
* [x] Установить **Visual Studio Build Tools 2022 (Desktop development with C++)** и прогнать `cargo test -- --nocapture` — **все 4 теста (включая все 9 реальных `.int`-файлов) успешно пройдены за 0.00с!**
  * `1.int` (12 потоков, $\Delta T_{\min}=18.5$): $Q_{H,\min}=1811.26$ кВт, $Q_{C,\min}=1810.27$ кВт, $T^*_{\text{pinch}}=50.75$ ($60.0 / 41.5$).
  * `Выпарка Быка...IntEn1` (6 потоков, $\Delta T_{\min}=8$): $Q_{H,\min}=395.39$ кВт, $Q_{C,\min}=81.20$ кВт, $T^*_{\text{pinch}}=88.0$ ($92.0 / 84.0$).
  * `Кагальник_1` (17 потоков, $\Delta T_{\min}=15$): $Q_{H,\min}=48899.96$ кВт, $Q_{C,\min}=50595.38$ кВт, $T^*_{\text{pinch}}=76.5$ ($84.0 / 69.0$).
  * `Ректификация Быка` (4 потока, $\Delta T_{\min}=10$): $Q_{H,\min}=78.79$ кВт, $Q_{C,\min}=43.38$ кВт, $T^*_{\text{pinch}}=30.0$ ($35.0 / 25.0$).
* [x] Сверить `1.int` со скриншотом Grid Diagram из оригинального HINT 2.2 и аналитическим балансом: все 12 потоков, пинч `60.0 | 41.5`, $Q_{H,\min} = 1811.263$ кВт и $Q_{C,\min} = 1810.266$ кВт совпали на 100% — закреплено как Golden-тест (`golden_test_1_int_matches_hint_2_2_screenshot_and_exact_balance`).
* [x] Ветка `feat/area-cost-targeting`: реализованы **Area Target** (Bath Formula с поддержкой фазовых переходов и сбалансированных кривых с утилитами), **$N_{\min}$** (Above / Below / MER / Overall), **Cost Target** (CAPEX / OPEX / TAC, аннуитет, Lang Factor), **свипы и оптимизация $\Delta T_{\min}$**, а также **Pinch Feasibility** (проверка критериев числа потоков и $CP$ выше и ниже пинча). Все 8 тестов и `cargo clippy --tests -- -D warnings` проходят чисто.
* [x] Добавлены [docs/GIT_WORKFLOW.md](docs/GIT_WORKFLOW.md) и [docs/DEV_RUNBOOK.md](docs/DEV_RUNBOOK.md) (единый стандарт веток, коммитов и шпаргалка окружения, перенесённые и адаптированные из проекта `site`).
* [x] Создан приватный репозиторий GitHub `Shyrokow/hinttoR` и запушены ветки `main` и `dev`.
* [x] Ветка `feat/core-hen-engine`: реализован полноценный **движок сети теплообменников (`hen.rs`)** по правилам HINT 2.2:
  * постановка **рекуперативных**, **нагревательных (Hot Utility)** и **охлаждающих (Cold Utility)** теплообменников (`place_above_pinch`, `place_below_pinch`, `place_from_inlets`, `add_exchanger_explicit`) со спецификациями `Duty`, `HotOutletTemp`, `ColdOutletTemp` и `TickOff`;
  * **разбиение потоков (`StreamSplit`)** и расчёт температуры смешения ветвей;
  * проверка **всех правил пинч-дизайна** и 2-го начала: `TEMP_CROSSOVER`, `DT_MIN_VIOLATION`, `WRONG_STREAM_KIND`, `OVER_ASSIGNED_DUTY`, **перенос тепла через пинч (`CROSS_PINCH_MATCH`)**, **холодная утилита выше пинча (`COLD_UTILITY_ABOVE_PINCH`)**, **горячая утилита ниже пинча (`HOT_UTILITY_BELOW_PINCH`)**;
  * расчёт $U$, $\Delta T_{\text{LM}}$, поправочного коэффициента $F_T$ для многокорпусных 1-2 ТО (Bowman-Mueller-Nagle), площади, CAPEX и OPEX;
  * **Remaining Problem Analysis** (прогноз энергетического и площадного штрафа для частично собранной сети);
  * протестировано на полной MER-сети с разбиением потоков (Linnhoff 4-stream) и на реальной 3-корпусной выпарной установке из `1.int` (2 рекуперативных + 1 нагреватель + 1 холодильник, штраф энергии = `0.00 кВт`). Итого **14/14 тестов** + строгий `cargo clippy --tests -- -D warnings` чисто.
* [x] Ветка `feat/core-loops-paths`: реализован модуль эволюции сети **Loops & Paths** (`loops.rs`):
  * **NAM (Node Adjacency Matrix)** с экспортом в `.dat` (`Export as .dat`) и подсчётом числа независимых петель по формуле Эйлера ($E - V + C$);
  * **Maximum Spanning Tree / Forest** (приоритет по максимальной тепловой нагрузке);
  * автоматический поиск всех **тепловых петель (`find_loops`)**, включая параллельные 2-аппаратные петли на мультиграфе и циклы длиной $\ge 4$;
  * автоматический поиск всех **тепловых путей (`find_paths`)** от горячей до холодной утилиты;
  * сдвиг тепловой нагрузки **`apply_shift`** (с пересчётом температур по потокам и удалением аппаратов при разрыве петли) и кривая **`analyze_shift_cost`** (`Loops & Paths -> Cost Analysis`).
  * Итого **16/16 тестов** за `0.00 с` и `cargo clippy --tests -- -D warnings` — 0 замечаний.
* [x] Ветка `feat/ui-tauri-mvp`: поднят первый полноценный десктопный интерфейс **Tauri v2 + React 19 + TypeScript + Tailwind v4**:
  * в `hint-core` добавлена полная `serde` / `serde_json` сериализация и модуль [document.rs](crates/hint-core/src/document.rs) (открытый формат `.hint.json`);
  * создан бэкенд `src-tauri/` с 12 IPC-командами, нативными диалогами Open/Save и сгенерированными иконками `icon.png` / `icon.ico`;
  * создан фронтенд `ui/`:
    * **Потоки и утилиты** — редактируемая таблица (UTF-8), утилиты, экономическая модель;
    * **Пинч и графики** — KPI, интерактивные SVG **Composite Curves**, **Grand Composite Curve**, **$\Delta T_{\min}$-свип и оптимизатор**, **Тепловой каскад** (замена `Cascada.ocx`) и **Feasibility**;
    * **Сетка ТО (`Grid Diagram`)** — визуальная схема в стиле HINT с пинч-пунктиром, постановкой рекуперативных/утилитных ТО (`TickOff` / `Q` / `T_out`, `AbovePinch` / `BelowPinch` / `FromInlets`), сплитом потоков, живой диагностикой ошибок и **Remaining Problem Analysis**;
    * **Петли и пути** — матрица `NAM` (+ экспорт `.dat`), `Maximum Tree`, разрыв петель в 1 клик, сдвиг по путям и график `Cost Analysis`.
  * Все проверки пройдены с 0 ошибок и 0 предупреждений: `pnpm --dir ui typecheck && pnpm --dir ui build`, `cargo test --offline --workspace` (16/16), `cargo clippy --offline --workspace --tests -- -D warnings`.
* [ ] Следующий этап: **Этап 5 — ИИ-ассистент (`crates/hint-ai`, ветка `feat/ai-copilot`)** с tool-calling к `hint-core` + точечная сверка табличных формул стоимости/эксергии в Ghidra.
