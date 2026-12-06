import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import type {
  CostModel,
  DtMinSweepResponse,
  PlaceExchangerRequest,
  SampleFileInfo,
  ShiftCostPoint,
  ShiftStep,
  Stream,
  WorkspaceAnalysis,
  WorkspaceDocument,
} from "../types/hint";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function listSampleIntFiles(): Promise<SampleFileInfo[]> {
  return invoke<SampleFileInfo[]>("list_sample_int_files");
}

export async function openIntFile(path: string): Promise<WorkspaceAnalysis> {
  return invoke<WorkspaceAnalysis>("open_int_file", { path });
}

export async function openJsonFile(path: string): Promise<WorkspaceAnalysis> {
  return invoke<WorkspaceAnalysis>("open_json_file", { path });
}

export async function saveJsonFile(path: string, document: WorkspaceDocument): Promise<void> {
  return invoke<void>("save_json_file", { path, document });
}

export async function newDemoWorkspace(): Promise<WorkspaceAnalysis> {
  return invoke<WorkspaceAnalysis>("new_demo_workspace");
}

export async function analyzeWorkspace(document: WorkspaceDocument): Promise<WorkspaceAnalysis> {
  return invoke<WorkspaceAnalysis>("analyze_workspace", { document });
}

export async function sweepDtMin(
  streams: Stream[],
  dtStart: number,
  dtEnd: number,
  steps: number,
  costModel: CostModel
): Promise<DtMinSweepResponse> {
  return invoke<DtMinSweepResponse>("sweep_dt_min_cmd", {
    streams,
    dtStart,
    dtEnd,
    steps,
    costModel,
  });
}

export async function placeExchanger(
  document: WorkspaceDocument,
  req: PlaceExchangerRequest
): Promise<WorkspaceAnalysis> {
  return invoke<WorkspaceAnalysis>("place_exchanger_cmd", { document, req });
}

export async function removeExchanger(
  document: WorkspaceDocument,
  exchangerId: number
): Promise<WorkspaceAnalysis> {
  return invoke<WorkspaceAnalysis>("remove_exchanger_cmd", { document, exchangerId });
}

export async function setStreamSplit(
  document: WorkspaceDocument,
  streamId: number,
  fractions: number[]
): Promise<WorkspaceAnalysis> {
  return invoke<WorkspaceAnalysis>("set_stream_split_cmd", { document, streamId, fractions });
}

export async function applyLoopPathShift(
  document: WorkspaceDocument,
  steps: ShiftStep[],
  deltaQ: number
): Promise<WorkspaceAnalysis> {
  return invoke<WorkspaceAnalysis>("apply_loop_path_shift_cmd", { document, steps, deltaQ });
}

export async function analyzeShiftCost(
  document: WorkspaceDocument,
  steps: ShiftStep[],
  dqStart: number,
  dqEnd: number,
  numPoints: number
): Promise<ShiftCostPoint[]> {
  return invoke<ShiftCostPoint[]>("analyze_shift_cost_cmd", {
    document,
    steps,
    dqStart,
    dqEnd,
    numPoints,
  });
}

export async function pickOpenFileDialog(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    filters: [
      { name: "HINT Projects", extensions: ["int", "json"] },
      { name: "Legacy HINT 2.2 (.int)", extensions: ["int"] },
      { name: "hinttoR JSON (.hint.json)", extensions: ["json"] },
    ],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickSaveJsonDialog(defaultName: string): Promise<string | null> {
  const selected = await save({
    defaultPath: defaultName.endsWith(".hint.json") ? defaultName : `${defaultName}.hint.json`,
    filters: [{ name: "hinttoR JSON", extensions: ["json"] }],
  });
  return typeof selected === "string" ? selected : null;
}
