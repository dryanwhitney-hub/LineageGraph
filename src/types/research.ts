export interface ExternalArchiveLinks {
  matricula_url: string | null;
  archion_url: string | null;
  familysearch_url: string | null;
  meyers_url: string | null;
}

export type GapType = 'MISSING_PARENTS' | 'MISSING_DEATH' | 'MISSING_PLACE' | 'CHILD_GAP';
export type TaskStatus = 'open' | 'in_progress' | 'completed' | 'ignored';
export type PriorityLabel = 'urgent' | 'high' | 'medium' | 'low';
export type ScopeType =
  | 'all'
  | 'proband_ancestors'
  | 'proband_descendants'
  | 'single_person'
  | 'person_ancestors'
  | 'person_descendants'
  | 'person_ids';

export type SuggestionKind = 'association' | 'duplicate' | 'relationship';
export type TargetScope = 'main_tree' | 'isolated_branch';
export type SuggestedRelation =
  | 'same_person'
  | 'main_is_parent'
  | 'isolated_is_parent'
  | 'sibling_or_spouse'
  | 'associated';
export type IsolatedBranchStatus = 'open' | 'separate' | 'ignored';
export type IsolatedBranchNameKind = 'singleton' | 'surname' | 'unnamed';

export type PortalAccessType = 'free' | 'free_registration' | 'subscription' | 'freemium';

export interface ResearchPortalConfig {
  id: string;
  name: string;
  category: string;
  description_de: string;
  description_en: string;
  access_type: PortalAccessType;
  enabled: boolean;
  url_template: string;
  icon?: string;
}

export interface ResearchSettings {
  max_age_years?: number;
  child_gap_years?: number;
  portals?: ResearchPortalConfig[];
}

export interface ResearchTaskDto {
  id: string;
  person_id: string;
  person_name: string;
  person_birth_date: string | null;
  person_birth_place: string | null;
  person_death_date: string | null;
  person_death_place: string | null;
  person_sex: string | null;
  proband_code: string | null;
  generation: number | null;
  gap_type: GapType | string;
  title: string;
  description: string;
  advice: string;
  archive_hint: string | null;
  links: ExternalArchiveLinks;
  priority_score: number;
  priority_label: PriorityLabel | string;
  status: TaskStatus | string;
  notes: string | null;
  context_json: string;
  created_at: string;
  updated_at: string;
}

export interface ResearchStatsDto {
  total_gaps: number;
  open_count: number;
  in_progress_count: number;
  completed_count: number;
  ignored_count: number;
  missing_parents_count: number;
  missing_death_count: number;
  missing_place_count: number;
  child_gap_count: number;
}


export interface ResearchScope {
  scope_type: ScopeType;
  proband_id?: string | null;
  person_id?: string | null;
  person_ids?: string[] | null;
}

export interface BranchPersonSummary {
  id: string;
  name: string;
  birth_date: string | null;
  death_date: string | null;
  birth_place: string | null;
  death_place: string | null;
  sex: string | null;
  generation_in_branch: number;
  is_married_in: boolean;
}

export interface BranchEdgeDto {
  from_id: string;
  to_id: string;
  kind: 'parent_child' | 'spouse' | string;
}

export interface MatchReasonItem {
  code: string;
  text_param: string | null;
  diff_years: number | null;
}

export interface SuggestedConnection {
  isolated_person_id: string;
  isolated_person_name: string;
  main_person_id: string;
  main_person_name: string;
  match_reason: string;
  confidence_score: number;
  suggestion_kind: SuggestionKind | string;
  target_scope: TargetScope | string;
  target_branch_id: number | null;
  suggested_relation: SuggestedRelation | string;
  reason_items: MatchReasonItem[];
}

export interface IsolatedBranchDto {
  id: number;
  anchor_person_id: string;
  name: string;
  name_kind: IsolatedBranchNameKind | string;
  name_value: string;
  person_count: number;
  generation_depth: number;
  root_ancestors: BranchPersonSummary[];
  married_in_spouses: BranchPersonSummary[];
  persons: BranchPersonSummary[];
  edges: BranchEdgeDto[];
  earliest_year: number | null;
  latest_year: number | null;
  top_places: string[];
  top_surnames: string[];
  suggested_connections: SuggestedConnection[];
  best_confidence_score: number;
  is_configured_tree: boolean;
  configured_root_ids: string[];
  status: IsolatedBranchStatus | string;
  notes: string | null;
}

export interface IsolatedBranchesResultDto {
  total_persons: number;
  total_components: number;
  main_tree_person_count: number;
  main_tree_earliest_year: number | null;
  main_tree_latest_year: number | null;
  global_earliest_year: number | null;
  global_latest_year: number | null;
  isolated_branches_count: number;
  isolated_individuals_count: number;
  isolated_persons_total: number;
  branches_with_suggestions_count: number;
  configured_other_trees_count: number;
  ignored_or_separate_count: number;
  branches: IsolatedBranchDto[];
}
