export interface Rect {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

export interface CostCorrelation {
  a: number;
  b: number;
  c: number;
}

export interface TempEnthalpyPoint {
  temperature: number;
  enthalpy: number;
}

export type StreamKind = "Hot" | "Cold";
export type UtilityKind = "Hot" | "Cold";

export interface Stream {
  id: number;
  name: string;
  is_phase_change: boolean;
  h: number;
  cost: CostCorrelation;
  points: TempEnthalpyPoint[];
  diagram_rect: Rect;
}

export interface Project {
  format_version: number;
  dt_min: number;
  default_cost_1: CostCorrelation;
  default_cost_2: CostCorrelation;
  diagram_bounds: Rect;
  diagram_font: string;
  streams: Stream[];
  trailing_bytes_len: number;
}

export interface Utility {
  id: number;
  name: string;
  kind: UtilityKind;
  t_supply: number;
  t_target: number;
  h: number;
  unit_cost: number;
  cost: CostCorrelation;
}

export interface StreamSplit {
  stream_id: number;
  fractions: number[];
}

export type ExchangerSide =
  | { ProcessStream: { stream_id: number; branch: number | null } }
  | { Utility: { utility_id: number } };

export type ExchangerKind = "Recuperative" | "Heater" | "Cooler" | "Invalid";

export type ExchangerSpec =
  | { Duty: number }
  | { HotOutletTemp: number }
  | { ColdOutletTemp: number }
  | "TickOff";

export type PlacementMode = "AbovePinch" | "BelowPinch" | "FromInlets";

export interface HeatExchanger {
  id: number;
  name: string;
  hot: ExchangerSide;
  cold: ExchangerSide;
  duty: number;
  t_hot_in: number;
  t_hot_out: number;
  t_cold_in: number;
  t_cold_out: number;
  shells: number;
  cost_override: CostCorrelation | null;
}

export interface UtilitySpec {
  t_supply: number;
  t_target: number;
  h: number;
  unit_cost: number;
}

export interface CostModel {
  exchanger_cost: CostCorrelation;
  interest_rate: number;
  lifetime_years: number;
  lang_factor: number;
  hot_utility: UtilitySpec | null;
  cold_utility: UtilitySpec | null;
}

export interface WorkspaceDocument {
  title: string;
  project: Project;
  utilities: Utility[];
  splits: StreamSplit[];
  exchangers: HeatExchanger[];
  cost_model: CostModel;
}

export interface CascadeInterval {
  t_high_shifted: number;
  t_low_shifted: number;
  sum_cp_hot: number;
  sum_cp_cold: number;
  delta_h: number;
}

export interface CurvePoint {
  enthalpy: number;
  temperature: number;
}

export interface PinchResult {
  dt_min: number;
  q_hot_min: number;
  q_cold_min: number;
  pinch_temperatures_shifted: number[];
  intervals: CascadeInterval[];
  grand_composite_curve: CurvePoint[];
  hot_composite_curve: CurvePoint[];
  cold_composite_curve: CurvePoint[];
}

export interface UnitTargets {
  hot_streams_above: number;
  cold_streams_above: number;
  hot_streams_below: number;
  cold_streams_below: number;
  n_min_above: number;
  n_min_below: number;
  n_min_mer: number;
  n_min_overall: number;
}

export interface TargetSummary {
  dt_min: number;
  q_hot_min: number;
  q_cold_min: number;
  t_pinch_hot: number | null;
  t_pinch_cold: number | null;
  units: UnitTargets;
  area_min: number;
  operating_cost: number;
  capital_cost_total: number;
  capital_cost_annual: number;
  total_annual_cost: number;
}

export interface AreaInterval {
  h_low: number;
  h_high: number;
  t_hot_low: number;
  t_hot_high: number;
  t_cold_low: number;
  t_cold_high: number;
  dt_lm: number;
  area: number;
}

export interface AreaTargetResult {
  total_area: number;
  includes_utilities: boolean;
  intervals: AreaInterval[];
}

export interface PinchStreamInfo {
  stream_id: number;
  name: string;
  kind: StreamKind;
  mcp: number | null;
}

export interface MatchFeasibility {
  hot_stream_id: number;
  cold_stream_id: number;
  hot_mcp: number | null;
  cold_mcp: number | null;
  feasible: boolean;
  reason: string;
}

export interface SideFeasibility {
  side: "Above" | "Below";
  hot_streams_at_pinch: PinchStreamInfo[];
  cold_streams_at_pinch: PinchStreamInfo[];
  count_criterion_met: boolean;
  split_recommendation: string | null;
  matches: MatchFeasibility[];
}

export interface FeasibilityReport {
  t_pinch_hot: number | null;
  t_pinch_cold: number | null;
  above: SideFeasibility;
  below: SideFeasibility;
}

export type IssueSeverity = "Error" | "Warning";

export interface HenIssue {
  severity: IssueSeverity;
  exchanger_id: number | null;
  stream_id: number | null;
  code: string;
  message: string;
}

export interface ExchangerResult {
  exchanger_id: number;
  name: string;
  kind: ExchangerKind;
  duty: number;
  dt_hot_end: number;
  dt_cold_end: number;
  dt_lm: number | null;
  ft_factor: number | null;
  u_overall: number;
  area: number | null;
  capital_cost: number;
  operating_cost: number;
  cross_pinch_heat: number;
  utility_pinch_penalty: number;
  issues: HenIssue[];
}

export interface StreamNetworkStatus {
  stream_id: number;
  name: string;
  kind: StreamKind;
  required_duty: number;
  assigned_duty: number;
  remaining_duty: number;
  is_complete: boolean;
  over_assigned: boolean;
  remaining_intervals: [number, number][];
}

export interface NetworkEvaluation {
  dt_min: number;
  pinch: PinchResult;
  exchangers: ExchangerResult[];
  streams: StreamNetworkStatus[];
  total_recuperated_duty: number;
  total_hot_utility: number;
  total_cold_utility: number;
  total_area: number;
  total_capital_cost: number;
  total_operating_cost: number;
  total_annual_cost: number;
  total_cross_pinch_heat: number;
  total_utility_pinch_penalty: number;
  total_pinch_penalty: number;
  is_complete: boolean;
  has_errors: boolean;
  issues: HenIssue[];
}

export interface RemainingProblemResult {
  original_q_hot_min: number;
  original_q_cold_min: number;
  original_area_min: number;
  remaining_pinch: PinchResult;
  remaining_area_min: number;
  projected_q_hot: number;
  projected_q_cold: number;
  projected_area: number;
  energy_penalty_kw: number;
  area_penalty_m2: number;
}

export type GraphNode = { ProcessStream: number } | { Utility: number };

export interface NodeAdjacencyMatrix {
  nodes: GraphNode[];
  labels: string[];
  matrix: number[][];
  num_exchangers: number;
  connected_components: number;
  independent_loops_count: number;
}

export interface MaximumTree {
  tree_exchanger_ids: number[];
  chord_exchanger_ids: number[];
}

export interface ShiftStep {
  exchanger_id: number;
  sign: number;
}

export interface HeatLoadLoop {
  steps: ShiftStep[];
  max_shift_positive: number;
  breaks_exchanger_positive: number;
  max_shift_negative: number;
  breaks_exchanger_negative: number;
}

export interface HeatLoadPath {
  hot_utility_id: number;
  cold_utility_id: number;
  steps: ShiftStep[];
  max_shift_positive: number;
  max_shift_negative: number;
}

export interface ShiftCostPoint {
  delta_q: number;
  min_approach_dt: number;
  thermodynamically_valid: boolean;
  satisfies_dt_min: boolean;
  num_exchangers: number;
  total_hot_utility: number;
  total_cold_utility: number;
  total_area: number;
  operating_cost: number;
  capital_cost_annual: number;
  total_annual_cost: number;
}

export interface WorkspaceAnalysis {
  document: WorkspaceDocument;
  pinch: PinchResult;
  targets: TargetSummary;
  process_area: AreaTargetResult;
  feasibility: FeasibilityReport;
  hen_eval: NetworkEvaluation;
  remaining_problem: RemainingProblemResult;
  nam: NodeAdjacencyMatrix;
  nam_dat: string;
  max_tree: MaximumTree;
  loops: HeatLoadLoop[];
  paths: HeatLoadPath[];
}

export interface SampleFileInfo {
  name: string;
  path: string;
  size_bytes: number;
}

export interface DtMinSweepResponse {
  points: TargetSummary[];
  optimum: TargetSummary;
}

export interface PlaceExchangerRequest {
  name: string;
  mode: PlacementMode;
  hot: ExchangerSide;
  cold: ExchangerSide;
  t_hot_anchor: number | null;
  t_cold_anchor: number | null;
  spec: ExchangerSpec;
  shells: number;
}

export function streamSupplyT(s: Stream): number {
  return s.points[0]?.temperature ?? 0;
}

export function streamTargetT(s: Stream): number {
  return s.points[s.points.length - 1]?.temperature ?? 0;
}

export function streamDeltaH(s: Stream): number {
  if (s.points.length < 2) return 0;
  return s.points[s.points.length - 1].enthalpy - s.points[0].enthalpy;
}

export function streamKind(s: Stream): StreamKind {
  const dh = streamDeltaH(s);
  if (dh < 0) return "Hot";
  if (dh > 0) return "Cold";
  return streamSupplyT(s) >= streamTargetT(s) ? "Hot" : "Cold";
}

export function streamMcp(s: Stream): number | null {
  const dt = Math.abs(streamSupplyT(s) - streamTargetT(s));
  if (dt < 1e-9) return null;
  return Math.abs(streamDeltaH(s)) / dt;
}
