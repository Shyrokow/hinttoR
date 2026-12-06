import { useEffect, useState } from "react";
import {
  Flame,
  FolderOpen,
  Save,
  TableProperties,
  Activity,
  Network,
  GitBranch,
  Bot,
  FileCode2,
} from "lucide-react";
import {
  analyzeWorkspace,
  applyLoopPathShift,
  isTauriRuntime,
  listSampleIntFiles,
  newDemoWorkspace,
  openIntFile,
  openJsonFile,
  pickOpenFileDialog,
  pickSaveJsonDialog,
  placeExchanger,
  removeExchanger,
  saveJsonFile,
  setStreamSplit,
} from "./api/tauriBridge";
import type {
  PlaceExchangerRequest,
  SampleFileInfo,
  ShiftStep,
  WorkspaceAnalysis,
  WorkspaceDocument,
} from "./types/hint";
import { StreamsView } from "./components/StreamsView";
import { PinchView } from "./components/PinchView";
import { HenView } from "./components/HenView";
import { LoopsView } from "./components/LoopsView";

type TabKey = "streams" | "pinch" | "hen" | "loops" | "ai";

export default function App() {
  const [tab, setTab] = useState<TabKey>("pinch");
  const [analysis, setAnalysis] = useState<WorkspaceAnalysis | null>(null);
  const [samples, setSamples] = useState<SampleFileInfo[]>([]);
  const [status, setStatus] = useState<string>("Загрузка...");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!isTauriRuntime()) {
      setStatus("Откройте через Tauri (`cargo tauri dev`), чтобы подключить Rust-ядро hint-core.");
      return;
    }

    (async () => {
      try {
        const found = await listSampleIntFiles();
        setSamples(found);
        const preferred = found.find((f) => f.name === "1.int") ?? found[0];
        if (preferred) {
          const loaded = await openIntFile(preferred.path);
          setAnalysis(loaded);
          setStatus(`Загружен legacy-проект: ${preferred.name}`);
        } else {
          const demo = await newDemoWorkspace();
          setAnalysis(demo);
          setStatus("Загружен демо-проект Linnhoff 4-stream");
        }
      } catch (e) {
        setError(String(e));
      }
    })();
  }, []);

  const handleOpenDialog = async () => {
    setError(null);
    try {
      const path = await pickOpenFileDialog();
      if (!path) return;
      const loaded = path.toLowerCase().endsWith(".int")
        ? await openIntFile(path)
        : await openJsonFile(path);
      setAnalysis(loaded);
      setStatus(`Открыт файл: ${path}`);
    } catch (e) {
      setError(String(e));
    }
  };

  const handleSaveJson = async () => {
    if (!analysis) return;
    setError(null);
    try {
      const path = await pickSaveJsonDialog(analysis.document.title.replace(/\.int$/i, ""));
      if (!path) return;
      await saveJsonFile(path, analysis.document);
      setStatus(`Сохранено: ${path}`);
    } catch (e) {
      setError(String(e));
    }
  };

  const handleOpenSample = async (path: string, name: string) => {
    setError(null);
    try {
      const loaded = await openIntFile(path);
      setAnalysis(loaded);
      setStatus(`Открыт файл: ${name}`);
    } catch (e) {
      setError(String(e));
    }
  };

  const handleUpdateDocument = async (nextDoc: WorkspaceDocument) => {
    setError(null);
    try {
      const updated = await analyzeWorkspace(nextDoc);
      setAnalysis(updated);
    } catch (e) {
      setError(String(e));
    }
  };

  const handleDtMinChange = (dtMin: number) => {
    if (!analysis || !Number.isFinite(dtMin) || dtMin <= 0) return;
    handleUpdateDocument({
      ...analysis.document,
      project: { ...analysis.document.project, dt_min: dtMin },
    });
  };

  const handlePlaceExchanger = async (req: PlaceExchangerRequest) => {
    if (!analysis) return;
    const updated = await placeExchanger(analysis.document, req);
    setAnalysis(updated);
    setStatus(`Установлен теплообменник: ${req.name}`);
  };

  const handleRemoveExchanger = async (id: number) => {
    if (!analysis) return;
    const updated = await removeExchanger(analysis.document, id);
    setAnalysis(updated);
    setStatus(`Удалён теплообменник #${id}`);
  };

  const handleSetSplit = async (streamId: number, fractions: number[]) => {
    if (!analysis) return;
    const updated = await setStreamSplit(analysis.document, streamId, fractions);
    setAnalysis(updated);
    setStatus(`Обновлено разбиение потока #${streamId}`);
  };

  const handleApplyShift = async (steps: ShiftStep[], deltaQ: number) => {
    if (!analysis) return;
    const updated = await applyLoopPathShift(analysis.document, steps, deltaQ);
    setAnalysis(updated);
    setStatus(`Применён сдвиг ΔQ = ${deltaQ.toFixed(1)} кВт`);
  };

  const navItems: { id: TabKey; label: string; icon: typeof Flame; badge?: string }[] = [
    { id: "streams", label: "Потоки и утилиты", icon: TableProperties },
    { id: "pinch", label: "Пинч и графики", icon: Activity },
    {
      id: "hen",
      label: "Сетка ТО (Grid)",
      icon: Network,
      badge: analysis ? String(analysis.document.exchangers.length) : undefined,
    },
    {
      id: "loops",
      label: "Петли и пути",
      icon: GitBranch,
      badge: analysis && analysis.loops.length > 0 ? String(analysis.loops.length) : undefined,
    },
    { id: "ai", label: "AI Copilot", icon: Bot, badge: "Этап 5" },
  ];

  return (
    <div className="flex h-screen overflow-hidden bg-slate-950 text-slate-100">
      {/* Sidebar */}
      <aside className="flex w-60 shrink-0 flex-col border-r border-slate-800/80 bg-slate-900/60">
        <div className="flex items-center gap-2.5 border-b border-slate-800/80 px-4 py-4">
          <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-gradient-to-br from-orange-500 via-violet-500 to-sky-500 shadow-lg shadow-sky-500/15">
            <Flame className="h-5 w-5 text-white" />
          </div>
          <div>
            <div className="text-sm font-bold tracking-tight text-white">hinttoR</div>
            <div className="text-[11px] text-slate-400">Pinch &amp; HEN · Rust</div>
          </div>
        </div>

        <nav className="flex-1 space-y-1 p-3">
          {navItems.map((item) => {
            const Icon = item.icon;
            const active = tab === item.id;
            return (
              <button
                key={item.id}
                onClick={() => setTab(item.id)}
                className={`flex w-full items-center justify-between rounded-lg px-3 py-2 text-xs font-medium transition ${
                  active
                    ? "bg-sky-500/15 text-sky-300 ring-1 ring-sky-500/30"
                    : "text-slate-400 hover:bg-slate-800/60 hover:text-slate-200"
                }`}
              >
                <span className="flex items-center gap-2.5">
                  <Icon className="h-4 w-4" />
                  {item.label}
                </span>
                {item.badge && (
                  <span className="rounded-full bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-300">
                    {item.badge}
                  </span>
                )}
              </button>
            );
          })}
        </nav>

        {/* Quick-load local .int sample files */}
        {samples.length > 0 && (
          <div className="border-t border-slate-800/80 p-3">
            <div className="mb-1.5 flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wider text-slate-500">
              <FileCode2 className="h-3.5 w-3.5" /> Файлы .int в папке
            </div>
            <div className="max-h-40 space-y-1 overflow-y-auto">
              {samples.map((f) => (
                <button
                  key={f.path}
                  onClick={() => handleOpenSample(f.path, f.name)}
                  className="block w-full truncate rounded px-2 py-1 text-left text-[11px] text-slate-300 hover:bg-slate-800 hover:text-white"
                  title={f.name}
                >
                  {f.name}
                </button>
              ))}
            </div>
          </div>
        )}
      </aside>

      {/* Main Content */}
      <div className="flex flex-1 flex-col overflow-hidden">
        {/* Topbar */}
        <header className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-800/80 bg-slate-900/40 px-5 py-3">
          <div className="min-w-0">
            <h1 className="truncate text-sm font-semibold text-white">
              {analysis?.document.title ?? "hinttoR"}
            </h1>
            <p className="truncate text-[11px] text-slate-400">{status}</p>
          </div>

          <div className="flex flex-wrap items-center gap-2.5 text-xs">
            {analysis && (
              <label className="flex items-center gap-2 rounded-lg border border-slate-800 bg-slate-950 px-2.5 py-1.5">
                <span className="font-medium text-amber-300">ΔT_min (K):</span>
                <input
                  type="number"
                  step="0.5"
                  min="0.5"
                  value={analysis.document.project.dt_min}
                  onChange={(e) => handleDtMinChange(Number(e.target.value))}
                  className="w-16 bg-transparent text-right font-mono font-semibold text-white focus:outline-none"
                />
              </label>
            )}

            <button
              onClick={handleOpenDialog}
              className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800 px-3 py-1.5 font-medium text-slate-100 hover:bg-slate-700"
            >
              <FolderOpen className="h-3.5 w-3.5" /> Открыть .int / .json
            </button>

            <button
              onClick={handleSaveJson}
              disabled={!analysis}
              className="inline-flex items-center gap-1.5 rounded-lg bg-sky-600 px-3 py-1.5 font-medium text-white hover:bg-sky-500 disabled:opacity-40"
            >
              <Save className="h-3.5 w-3.5" /> Сохранить .hint.json
            </button>
          </div>
        </header>

        {/* Scrollable Workspace */}
        <main className="flex-1 overflow-y-auto p-5">
          {error && (
            <div className="mb-4 rounded-xl border border-rose-500/40 bg-rose-500/10 px-4 py-2.5 text-xs text-rose-300">
              Ошибка: {error}
            </div>
          )}

          {!analysis ? (
            <div className="flex h-full items-center justify-center text-sm text-slate-400">
              {status}
            </div>
          ) : (
            <>
              {tab === "streams" && (
                <StreamsView document={analysis.document} onUpdateDocument={handleUpdateDocument} />
              )}
              {tab === "pinch" && (
                <PinchView analysis={analysis} onApplyDtMin={handleDtMinChange} />
              )}
              {tab === "hen" && (
                <HenView
                  analysis={analysis}
                  onPlaceExchanger={handlePlaceExchanger}
                  onRemoveExchanger={handleRemoveExchanger}
                  onSetSplit={handleSetSplit}
                />
              )}
              {tab === "loops" && (
                <LoopsView analysis={analysis} onApplyShift={handleApplyShift} />
              )}
              {tab === "ai" && (
                <div className="mx-auto max-w-2xl rounded-2xl border border-slate-800 bg-slate-900/70 p-6 text-center">
                  <div className="mx-auto mb-3 flex h-12 w-12 items-center justify-center rounded-2xl bg-violet-500/15 text-violet-400">
                    <Bot className="h-6 w-6" />
                  </div>
                  <h2 className="text-base font-semibold text-white">
                    AI Copilot по синтезу теплообменных сетей (Этап 5)
                  </h2>
                  <p className="mt-2 text-xs leading-relaxed text-slate-400">
                    Следующий модуль (`crates/hint-ai`) подключит LLM (Gemini / OpenAI / локальный Ollama) напрямую к
                    инструментам Rust-ядра: проверка пинча, подбор оптимальных пар потоков и разбиений, разрыв петель
                    для снижения CAPEX, импорт таблиц потоков из PDF/Excel и генерация инженерных отчётов.
                  </p>
                </div>
              )}
            </>
          )}
        </main>
      </div>
    </div>
  );
}
