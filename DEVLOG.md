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
* [ ] Создать приватный репозиторий GitHub `Shyrokow/hinttoR` и запушить `main` и `dev`.
* [ ] Следующий этап: поднять **каркас Tauri v2 + React/TS (MVP UI)** + позже сверить табличные формулы стоимости в `Ghidra`.
