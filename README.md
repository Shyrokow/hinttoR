# hinttoR

Современное кроссплатформенное переосмысление легаси-приложения **HINT 2.2** (*Heat Integration*, Universidad de Valladolid, 2000–2007) для **пинч-анализа (Pinch Analysis)** и синтеза сетей теплообменников (**HEN**) — на **Rust + Tauri v2** с интеграцией **ИИ-ассистента**.

## Цели проекта
1. **Полная замена легаси-стека** (Win32 C++/MFC + устаревшие ActiveX `.ocx` 1998–2006 гг.) на нативный 64-битный движок на **Rust** и современный UI на **Tauri v2**.
2. **Точность расчётов 1-в-1 с оригиналом** (подтверждается точечным реверсом формул через Ghidra и автоматическими Golden-тестами на реальных проектах).
3. **Совместимость со старыми файлами `.int`** (импорт legacy-проектов с декодированием `Windows-1251` → `UTF-8`) + новый открытый формат `.hint.json`.
4. **Интеграция ИИ** в разработку и оптимизацию теплообменных систем (tool-calling к расчётному ядру `hint-core`, проверка правил пинча, генерация вариантов HEN, импорт таблиц, отчёты).

---

## Документация проекта
* [DEVLOG.md](DEVLOG.md) — хронологический дневник разработки (решения, находки, прогресс).
* [docs/GIT_WORKFLOW.md](docs/GIT_WORKFLOW.md) — правила веток (`feat/core-...`, `feat/ui-...`, `feat/ai-...`), Conventional Commits и чек-лист перед `git push`.
* [docs/DEV_RUNBOOK.md](docs/DEV_RUNBOOK.md) — шпаргалка быстрого запуска сборки, тестов и правил окружения.
* [docs/FEATURE_MAP.md](docs/FEATURE_MAP.md) — полная карта функционала и UI оригинального `IntEn.exe` (11 меню, 87 диалогов).
* [docs/INT_FORMAT.md](docs/INT_FORMAT.md) — спецификация бинарного формата файлов `.int`.
* [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — архитектура `hint-core` / `hint-ai` / `Tauri v2` и дорожная карта.
* `docs/papers/` — научные статьи и справочные материалы (вкл. Martín & Mato, *Education for Chemical Engineers*, 2008, DOI: `10.1016/j.ece.2007.08.001`).

---

## Необходимые инструменты (Windows)
Для работы над проектом понадобятся:
1. **Git** — уже установлен (`git 2.56+`).
2. **Node.js** — уже установлен (`v26.14+`) для фронтенда Tauri.
3. **Python 3.12** — уже установлен (вспомогательные скрипты анализа `.int` и ресурсов).
4. **Rust (`rustup` + `cargo`)** — установить с [rustup.rs](https://rustup.rs/) (или `winget install Rustlang.Rustup`).
5. **Visual Studio Build Tools (C++ Desktop workload)** — требуются для компиляции Rust и Tauri на Windows (если ещё не установлены).
6. **Ghidra + OpenJDK 21** — для точечного чтения формул и таблиц коэффициентов из `Hint/IntEn.exe`:
   * OpenJDK 21: `winget install EclipseAdoptium.Temurin.21.JDK`
   * Ghidra: скачать релиз с [github.com/NationalSecurityAgency/ghidra/releases](https://github.com/NationalSecurityAgency/ghidra/releases).

---

## Правила работы с Git и ветками

Когда проект перейдёт в фазу активной разработки и будет залит в репозиторий, используем чёткую модель веток (**Git Flow Lite**):

### Основные ветки (защищённые)
* `main` — только стабильные, проверенные релизы (теги `v0.1.0`, `v0.2.0` и т.д.). Прямые коммиты в `main` запрещены.
* `dev` — основная интеграционная ветка разработки. Все фичи вливаются сюда через Pull Request (или `--no-ff` merge) после прохождения `cargo test` и `cargo clippy`.

### Рабочие ветки (создаются от `dev`)
* `feat/<краткое-название>` — новая функциональность (например: `feat/int-parser`, `feat/pinch-cascade`, `feat/grid-diagram`, `feat/ai-copilot`).
* `fix/<краткое-название>` — исправление багов (например: `fix/cp1251-stream-names`, `fix/lmtd-equal-dt`).
* `docs/<краткое-название>` — документация, спецификации формата, дневник (например: `docs/int-format-spec`).
* `refactor/<краткое-название>` — рефакторинг без изменения поведения.
* `test/<краткое-название>` — добавление Golden-тестов и эталонных кейсов.

### Формат коммитов (Conventional Commits)
`<тип>(<область>): <краткое описание>`
* `feat(core): implement Problem Table Algorithm and heat cascade`
* `feat(parser): decode 322-byte linear stream records from .int`
* `fix(core): handle isothermal phase-change streams in composite curves`
* `docs(devlog): add entry for .int header analysis`
* `test(core): add golden test against Hint 2.2 for 1.int`

> **Важно:** оригинальные бинарники (`Hint/`) и приватные/учебные `.int`-файлы не стоит коммитить в публичный репозиторий (см. `.gitignore`), чтобы не нарушать лицензии и не раздувать историю Git.
