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
* [ ] Установить **Visual Studio Build Tools (Desktop development with C++)** для линковщика `link.exe` и прогнать `cargo test -- --nocapture`.
* [ ] Скачать и распаковать `Ghidra` (понадобится на этапе сверки нетривиальных формул).
* [ ] Подготовить эталонные Golden-результаты из оригинального HINT 2.2 для `1.int` и остальных примеров.
