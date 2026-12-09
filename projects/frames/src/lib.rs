//! A small frame index for finding useful analogies.
//!
//! FRAMES treats analogies as structured entries: a familiar source situation,
//! target situations where it helps, action cues, evidence boundaries, and
//! warnings for misuse.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameKind {
    Status,
    Coordination,
    Momentum,
    Risk,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameStatus {
    Accepted,
    AcceptedWithCaveat,
    Candidate,
    Draft,
    Held,
    Deprecated,
    Rejected,
    AntiPattern,
}

impl FrameStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Accepted => "accepted",
            Self::AcceptedWithCaveat => "accepted_with_caveat",
            Self::Candidate => "candidate",
            Self::Draft => "draft",
            Self::Held => "held",
            Self::Deprecated => "deprecated",
            Self::Rejected => "rejected",
            Self::AntiPattern => "anti_pattern",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimStrength {
    Heuristic,
}

impl ClaimStrength {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Heuristic => "heuristic",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskBand {
    Low,
    Medium,
}

impl RiskBand {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorityModel {
    Peer,
    Steward,
    Operator,
    ProtectedParty,
    Owner,
    Reviewer,
}

impl AuthorityModel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Peer => "peer",
            Self::Steward => "steward",
            Self::Operator => "operator",
            Self::ProtectedParty => "protected party",
            Self::Owner => "owner",
            Self::Reviewer => "reviewer",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplicationPack {
    Product,
    Operations,
    Leadership,
    Learning,
    AiAgent,
}

impl ApplicationPack {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Product => "product",
            Self::Operations => "operations",
            Self::Leadership => "leadership",
            Self::Learning => "learning",
            Self::AiAgent => "AI-agent",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisibilityMode {
    DefaultSearch,
    CatalogReview,
    AntiPatternReview,
    DocsCatalogPreview,
    ExplanationMode,
}

impl VisibilityMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DefaultSearch => "default_search",
            Self::CatalogReview => "catalog_review",
            Self::AntiPatternReview => "anti_pattern_review",
            Self::DocsCatalogPreview => "docs_catalog_preview",
            Self::ExplanationMode => "explanation_mode",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LifecycleFilter<'a> {
    pub mode: VisibilityMode,
    pub allowed_statuses: &'a [FrameStatus],
    pub include_docs_catalog: bool,
    pub include_draft: bool,
    pub include_held: bool,
    pub include_rejected: bool,
    pub explain_suppressed: bool,
}

const ACCEPTED_ONLY: &[FrameStatus] = &[FrameStatus::Accepted];
const REVIEW_STATUSES: &[FrameStatus] = &[
    FrameStatus::AcceptedWithCaveat,
    FrameStatus::Candidate,
    FrameStatus::Draft,
    FrameStatus::Held,
    FrameStatus::Deprecated,
    FrameStatus::Rejected,
    FrameStatus::AntiPattern,
];
const ANTI_PATTERN_ONLY: &[FrameStatus] = &[FrameStatus::AntiPattern];
const DOCS_CATALOG_PREVIEW_STATUSES: &[FrameStatus] = &[FrameStatus::AcceptedWithCaveat];

impl<'a> LifecycleFilter<'a> {
    pub const fn default_search() -> Self {
        Self {
            mode: VisibilityMode::DefaultSearch,
            allowed_statuses: ACCEPTED_ONLY,
            include_docs_catalog: false,
            include_draft: false,
            include_held: false,
            include_rejected: false,
            explain_suppressed: false,
        }
    }

    pub const fn explanation_mode() -> Self {
        Self {
            mode: VisibilityMode::ExplanationMode,
            allowed_statuses: ACCEPTED_ONLY,
            include_docs_catalog: false,
            include_draft: false,
            include_held: false,
            include_rejected: false,
            explain_suppressed: true,
        }
    }

    pub const fn catalog_review() -> Self {
        Self {
            mode: VisibilityMode::CatalogReview,
            allowed_statuses: REVIEW_STATUSES,
            include_docs_catalog: true,
            include_draft: true,
            include_held: true,
            include_rejected: true,
            explain_suppressed: true,
        }
    }

    pub const fn anti_pattern_review() -> Self {
        Self {
            mode: VisibilityMode::AntiPatternReview,
            allowed_statuses: ANTI_PATTERN_ONLY,
            include_docs_catalog: false,
            include_draft: false,
            include_held: false,
            include_rejected: true,
            explain_suppressed: true,
        }
    }

    pub const fn docs_catalog_preview() -> Self {
        Self {
            mode: VisibilityMode::DocsCatalogPreview,
            allowed_statuses: DOCS_CATALOG_PREVIEW_STATUSES,
            include_docs_catalog: true,
            include_draft: false,
            include_held: false,
            include_rejected: false,
            explain_suppressed: true,
        }
    }
}

impl Default for LifecycleFilter<'_> {
    fn default() -> Self {
        Self::default_search()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultClass {
    Suggested,
    Alternate,
    Fallback,
    Suppressed,
    ReviewOnly,
}

impl ResultClass {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Suggested => "suggested",
            Self::Alternate => "alternate",
            Self::Fallback => "fallback",
            Self::Suppressed => "suppressed",
            Self::ReviewOnly => "review_only",
        }
    }

    pub const fn is_recommendation(self) -> bool {
        matches!(self, Self::Suggested | Self::Alternate | Self::Fallback)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayRule {
    SuppressByDefault,
    ExplainWhenRequested,
    ReviewOnly,
    DocsOnly,
}

impl DisplayRule {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SuppressByDefault => "suppress_by_default",
            Self::ExplainWhenRequested => "explain_when_requested",
            Self::ReviewOnly => "review_only",
            Self::DocsOnly => "docs_only",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewFamily {
    DocsCatalogCandidate,
    Candidate,
    Draft,
    Held,
    Deprecated,
    Rejected,
    AntiPattern,
}

impl ReviewFamily {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DocsCatalogCandidate => "docs_catalog_candidate",
            Self::Candidate => "candidate",
            Self::Draft => "draft",
            Self::Held => "held",
            Self::Deprecated => "deprecated",
            Self::Rejected => "rejected",
            Self::AntiPattern => "anti_pattern",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameEntry {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: FrameKind,
    pub status: FrameStatus,
    pub claim_strength: ClaimStrength,
    pub risk_band: RiskBand,
    pub authority_model: AuthorityModel,
    pub application_packs: &'static [ApplicationPack],
    pub everyday_source: &'static str,
    pub target_situations: &'static [&'static str],
    pub tags: &'static [&'static str],
    pub action_cue: &'static str,
    pub evidence_boundary: &'static str,
    pub failure_mode: &'static str,
    pub related: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReviewFrameEntry {
    pub id: &'static str,
    pub name: &'static str,
    pub status: FrameStatus,
    pub review_family: ReviewFamily,
    pub claim_strength: &'static str,
    pub risk_band: Option<RiskBand>,
    pub authority_model: Option<AuthorityModel>,
    pub application_packs: &'static [ApplicationPack],
    pub source_family: &'static str,
    pub relation_term: &'static str,
    pub target_situations: &'static [&'static str],
    pub tags: &'static [&'static str],
    pub matched_terms: &'static [&'static str],
    pub action_cue: &'static str,
    pub evidence_boundary: &'static str,
    pub misuse_warning: &'static str,
    pub review_decision: &'static str,
    pub decision_reason: &'static str,
    pub rejection_class: &'static str,
    pub violated_boundary: &'static str,
    pub plain_language_fallback: &'static str,
    pub safer_frame: Option<&'static str>,
    pub source_docs: &'static [&'static str],
    pub display_rule: DisplayRule,
    pub review_status: &'static str,
    pub review_date: &'static str,
    pub revisit_trigger: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetRelation {
    PeerTurnTaking,
    ProtectedPartyDuty,
    DirectedAuthority,
    FlowJoining,
    RequiredGate,
    ThresholdSignal,
    PerspectiveRepair,
    AttentionLimit,
    DependencyIntegrity,
    PaceAdjustment,
    StabilizationReentry,
    RecoveryPause,
    RouteAdjustment,
    ReserveTracking,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintRelation {
    Coupling,
    EvidenceMissing,
    AuthorityMissing,
    FactsKnown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtectedValue {
    CustomerSafety,
    IncidentControl,
    SystemStability,
    DecisionQuality,
    DecisionLegitimacy,
    RepairAccountability,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferStrength {
    Structural,
    Partial,
    Dangerous,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferExclusion {
    PeerTurnsUnderOwnerAuthority,
    StrongActorDutyShiftedToProtectedParty,
    SpeedWithoutSafetyGate,
    StatusWithoutEvidence,
    UnsupportedAuthorityGate,
    StoryAfterFactsKnown,
    UnknownTreatedAsStructural,
    PauseWithoutRestartCondition,
    StopWithoutDestination,
    ScarceResourceMissing,
    LoadMissing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RelationMetadata {
    frame_id: &'static str,
    target_relations: &'static [TargetRelation],
    constraint_relations: &'static [ConstraintRelation],
    protected_values: &'static [ProtectedValue],
    transfer_strength: TransferStrength,
    exclusions: &'static [TransferExclusion],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RankBand {
    Strong,
    UsableWithWarning,
    Demoted,
    Suppressed,
}

impl RankBand {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Strong => "strong",
            Self::UsableWithWarning => "usable_with_warning",
            Self::Demoted => "demoted",
            Self::Suppressed => "suppressed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorityFit {
    Matches,
    Compatible,
    Mismatch,
    NotAssessed,
}

impl AuthorityFit {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Matches => "matches",
            Self::Compatible => "compatible",
            Self::Mismatch => "mismatch",
            Self::NotAssessed => "not_assessed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelationDecision {
    RecommendBoundaryFrame,
    RecommendSequence,
    RecommendWithEvidenceWarning,
    ExplainRejection,
    FallbackOnly,
}

impl RelationDecision {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RecommendBoundaryFrame => "recommend-boundary-frame",
            Self::RecommendSequence => "recommend-sequence",
            Self::RecommendWithEvidenceWarning => "recommend-with-evidence-warning",
            Self::ExplainRejection => "explain-rejection",
            Self::FallbackOnly => "fallback-only",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelationQuery<'a> {
    pub base: FrameQuery<'a>,
    pub target_relation: Option<TargetRelation>,
    pub constraint: Option<ConstraintRelation>,
    pub protected_value: Option<ProtectedValue>,
    pub excluded_transfers: &'a [TransferExclusion],
}

impl<'a> RelationQuery<'a> {
    pub const fn new(base: FrameQuery<'a>) -> Self {
        Self {
            base,
            target_relation: None,
            constraint: None,
            protected_value: None,
            excluded_transfers: &[],
        }
    }

    pub const fn with_target_relation(mut self, relation: TargetRelation) -> Self {
        self.target_relation = Some(relation);
        self
    }

    pub const fn with_constraint(mut self, constraint: ConstraintRelation) -> Self {
        self.constraint = Some(constraint);
        self
    }

    pub const fn with_protected_value(mut self, value: ProtectedValue) -> Self {
        self.protected_value = Some(value);
        self
    }

    pub const fn with_excluded_transfers(mut self, exclusions: &'a [TransferExclusion]) -> Self {
        self.excluded_transfers = exclusions;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FrameQuery<'a> {
    pub situation: &'a str,
    pub desired_kind: Option<FrameKind>,
    pub authority_model: Option<AuthorityModel>,
    pub risk_band: Option<RiskBand>,
    pub application_pack: Option<ApplicationPack>,
    pub tags: &'a [&'a str],
}

impl<'a> FrameQuery<'a> {
    pub const fn new(situation: &'a str) -> Self {
        Self {
            situation,
            desired_kind: None,
            authority_model: None,
            risk_band: None,
            application_pack: None,
            tags: &[],
        }
    }

    pub const fn with_kind(mut self, kind: FrameKind) -> Self {
        self.desired_kind = Some(kind);
        self
    }

    pub const fn with_authority_model(mut self, authority_model: AuthorityModel) -> Self {
        self.authority_model = Some(authority_model);
        self
    }

    pub const fn with_risk_band(mut self, risk_band: RiskBand) -> Self {
        self.risk_band = Some(risk_band);
        self
    }

    pub const fn with_application_pack(mut self, application_pack: ApplicationPack) -> Self {
        self.application_pack = Some(application_pack);
        self
    }

    pub const fn with_tags(mut self, tags: &'a [&'a str]) -> Self {
        self.tags = tags;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameCandidate<'a> {
    pub entry: &'a FrameEntry,
    pub score: u16,
    pub match_notes: MatchNotes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SuppressedCandidate<'a> {
    pub candidate_id: &'a str,
    pub candidate_name: &'a str,
    pub status: FrameStatus,
    pub matched_reason: &'a str,
    pub rejection_class: &'a str,
    pub violated_boundary: &'a str,
    pub safer_frame: Option<&'a str>,
    pub plain_language_fallback: &'a str,
    pub source_docs: &'a [&'a str],
    pub display_rule: DisplayRule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReviewCandidate<'a> {
    pub entry: &'a ReviewFrameEntry,
    pub result_class: ResultClass,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FrameSearchReport<'a> {
    pub suggestions: Vec<FrameCandidate<'a>>,
    pub fallbacks: Vec<&'a str>,
    pub suppressed: Vec<SuppressedCandidate<'a>>,
    pub review_only: Vec<ReviewCandidate<'a>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RelationSearchReport<'a> {
    pub suggestions: Vec<RelationCandidate<'a>>,
    pub fallbacks: Vec<&'a str>,
    pub suppressed: Vec<SuppressedCandidate<'a>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelationCandidate<'a> {
    pub candidate: FrameCandidate<'a>,
    pub relation_score: i16,
    pub rank_band: RankBand,
    pub matched_relations: Vec<&'a str>,
    pub authority_fit: AuthorityFit,
    pub decision: RelationDecision,
    pub warnings: Vec<&'a str>,
    pub plain_language_fallback: Option<&'a str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MatchNotes {
    pub kind_match: bool,
    pub situation_hits: u8,
    pub tag_hits: u8,
    pub name_hit: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct FrameIndex {
    entries: &'static [FrameEntry],
}

impl Default for FrameIndex {
    fn default() -> Self {
        Self::new()
    }
}

impl FrameIndex {
    pub const fn new() -> Self {
        Self {
            entries: STARTER_CATALOG,
        }
    }

    pub const fn entries(&self) -> &'static [FrameEntry] {
        self.entries
    }

    pub const fn review_entries(&self) -> &'static [ReviewFrameEntry] {
        REVIEW_CATALOG
    }

    pub fn get(&self, id: &str) -> Option<&'static FrameEntry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    pub fn review_entry(&self, id: &str) -> Option<&'static ReviewFrameEntry> {
        review_entry_by_id(id)
    }

    pub fn review_by_family(&self, family: ReviewFamily) -> Vec<&'static ReviewFrameEntry> {
        REVIEW_CATALOG
            .iter()
            .filter(|entry| entry.review_family == family)
            .collect()
    }

    pub fn by_kind(&self, kind: FrameKind) -> Vec<&'static FrameEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.kind == kind)
            .collect()
    }

    pub fn with_tag(&self, tag: &str) -> Vec<&'static FrameEntry> {
        self.entries
            .iter()
            .filter(|entry| contains_ignore_ascii_case(entry.tags, tag))
            .collect()
    }

    pub fn by_status(&self, status: FrameStatus) -> Vec<&'static FrameEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.status == status)
            .collect()
    }

    pub fn by_claim_strength(&self, claim_strength: ClaimStrength) -> Vec<&'static FrameEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.claim_strength == claim_strength)
            .collect()
    }

    pub fn by_risk_band(&self, risk_band: RiskBand) -> Vec<&'static FrameEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.risk_band == risk_band)
            .collect()
    }

    pub fn by_authority_model(&self, authority_model: AuthorityModel) -> Vec<&'static FrameEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.authority_model == authority_model)
            .collect()
    }

    pub fn with_application_pack(&self, pack: ApplicationPack) -> Vec<&'static FrameEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.application_packs.contains(&pack))
            .collect()
    }

    pub fn related_to(&self, id: &str) -> Vec<&'static FrameEntry> {
        let Some(entry) = self.get(id) else {
            return Vec::new();
        };

        entry
            .related
            .iter()
            .filter_map(|related_id| self.get(related_id))
            .collect()
    }

    pub fn search(&self, query: &FrameQuery<'_>) -> Vec<FrameCandidate<'static>> {
        let mut candidates: Vec<_> = self
            .entries
            .iter()
            .filter_map(|entry| score_entry(entry, query))
            .collect();

        candidates.sort_by(|left, right| {
            right
                .score
                .cmp(&left.score)
                .then_with(|| left.entry.name.cmp(right.entry.name))
        });
        candidates
    }

    pub fn search_top(&self, query: &FrameQuery<'_>, limit: usize) -> Vec<FrameCandidate<'static>> {
        self.search(query).into_iter().take(limit).collect()
    }

    pub fn search_with_lifecycle(
        &self,
        query: &FrameQuery<'_>,
        lifecycle: &LifecycleFilter<'_>,
    ) -> FrameSearchReport<'static> {
        let suggestions = if lifecycle.allowed_statuses.contains(&FrameStatus::Accepted) {
            self.search(query)
        } else {
            Vec::new()
        };

        let matched_suppressed = suppressed_for_query(query);
        let fallbacks = unique_fallbacks(&matched_suppressed);
        let suppressed = if lifecycle.explain_suppressed || lifecycle.include_rejected {
            matched_suppressed
        } else {
            Vec::new()
        };
        let review_only = review_entries_for_lifecycle(query, lifecycle);

        FrameSearchReport {
            suggestions,
            fallbacks,
            suppressed,
            review_only,
        }
    }

    pub fn search_with_relations(
        &self,
        query: &RelationQuery<'_>,
    ) -> RelationSearchReport<'static> {
        let suppressed = relation_suppressed_for_query(query);
        let hard_stop_ids: Vec<_> = suppressed
            .iter()
            .map(|candidate| candidate.candidate_id)
            .collect();
        let loose_base = FrameQuery {
            authority_model: None,
            ..query.base.clone()
        };

        let mut suggestions: Vec<_> = self
            .entries
            .iter()
            .filter_map(|entry| relation_candidate_for_entry(entry, &loose_base, query))
            .filter(|candidate| !hard_stop_ids.contains(&candidate.entry.id))
            .filter_map(|candidate| relation_candidate(candidate, query))
            .collect();

        suggestions.sort_by(|left, right| {
            right
                .relation_score
                .cmp(&left.relation_score)
                .then_with(|| right.candidate.score.cmp(&left.candidate.score))
                .then_with(|| left.candidate.entry.name.cmp(right.candidate.entry.name))
        });

        let fallbacks = if suggestions.is_empty() {
            relation_fallbacks(query, &suppressed)
        } else {
            Vec::new()
        };

        RelationSearchReport {
            suggestions,
            fallbacks,
            suppressed,
        }
    }
}

fn relation_candidate_for_entry(
    entry: &'static FrameEntry,
    loose_base: &FrameQuery<'_>,
    query: &RelationQuery<'_>,
) -> Option<FrameCandidate<'static>> {
    let metadata = relation_metadata_by_id(entry.id)?;
    if !relation_metadata_relevant(metadata, query) {
        return None;
    }

    Some(score_entry(entry, loose_base).unwrap_or(FrameCandidate {
        entry,
        score: 0,
        match_notes: MatchNotes::default(),
    }))
}

fn relation_metadata_relevant(metadata: &RelationMetadata, query: &RelationQuery<'_>) -> bool {
    if let Some(target_relation) = query.target_relation {
        return metadata.target_relations.contains(&target_relation)
            || query
                .excluded_transfers
                .iter()
                .any(|exclusion| metadata.exclusions.contains(exclusion))
            || relation_composes_with_target(metadata, target_relation, query);
    }

    query
        .constraint
        .is_some_and(|constraint| metadata.constraint_relations.contains(&constraint))
        || query
            .protected_value
            .is_some_and(|value| metadata.protected_values.contains(&value))
        || query
            .excluded_transfers
            .iter()
            .any(|exclusion| metadata.exclusions.contains(exclusion))
}

fn relation_composes_with_target(
    metadata: &RelationMetadata,
    target_relation: TargetRelation,
    query: &RelationQuery<'_>,
) -> bool {
    target_relation == TargetRelation::PaceAdjustment
        && query.constraint == Some(ConstraintRelation::Coupling)
        && query.protected_value == Some(ProtectedValue::SystemStability)
        && metadata
            .target_relations
            .contains(&TargetRelation::FlowJoining)
        && metadata
            .constraint_relations
            .contains(&ConstraintRelation::Coupling)
        || target_relation == TargetRelation::StabilizationReentry
            && metadata.frame_id == "merge-lane"
        || target_relation == TargetRelation::RecoveryPause
            && metadata.frame_id == "shoulder-pull-off"
        || target_relation == TargetRelation::RouteAdjustment
            && metadata.frame_id == "shoulder-pull-off"
        || target_relation == TargetRelation::ReserveTracking
            && metadata.frame_id == "red-yellow-green"
}

fn score_entry(
    entry: &'static FrameEntry,
    query: &FrameQuery<'_>,
) -> Option<FrameCandidate<'static>> {
    if query
        .authority_model
        .is_some_and(|model| entry.authority_model != model)
    {
        return None;
    }

    if query
        .risk_band
        .is_some_and(|risk_band| entry.risk_band != risk_band)
    {
        return None;
    }

    if query
        .application_pack
        .is_some_and(|pack| !entry.application_packs.contains(&pack))
    {
        return None;
    }

    let mut score = 0;
    let mut notes = MatchNotes::default();

    if query.desired_kind == Some(entry.kind) {
        score += 20;
        notes.kind_match = true;
    }

    for target in entry.target_situations {
        if text_overlaps(query.situation, target) {
            score += 12;
            notes.situation_hits = notes.situation_hits.saturating_add(1);
        }
    }

    for tag in query.tags {
        if contains_ignore_ascii_case(entry.tags, tag) {
            score += 8;
            notes.tag_hits = notes.tag_hits.saturating_add(1);
        }
    }

    if contains_word(query.situation, entry.name) {
        score += 6;
        notes.name_hit = true;
    }

    if score == 0 {
        return None;
    }

    Some(FrameCandidate {
        entry,
        score,
        match_notes: notes,
    })
}

fn relation_candidate(
    candidate: FrameCandidate<'static>,
    query: &RelationQuery<'_>,
) -> Option<RelationCandidate<'static>> {
    let metadata = relation_metadata_by_id(candidate.entry.id)?;
    let mut relation_score = candidate.score as i16;
    let mut matched_relations = Vec::new();
    let mut warnings = Vec::new();

    if let Some(relation) = query.target_relation {
        if metadata.target_relations.contains(&relation) {
            relation_score += 40;
            matched_relations.push(target_relation_name(relation));
        }
    }

    if let Some(constraint) = query.constraint {
        if metadata.constraint_relations.contains(&constraint) {
            relation_score += 24;
            matched_relations.push(constraint_relation_name(constraint));
        }
    }

    if let Some(value) = query.protected_value {
        if metadata.protected_values.contains(&value) {
            relation_score += 20;
            matched_relations.push(protected_value_name(value));
        } else if value == ProtectedValue::CustomerSafety {
            relation_score -= 30;
            push_unique_warning(&mut warnings, "protected-value warning");
        }
    }

    for exclusion in query.excluded_transfers {
        if metadata.exclusions.contains(exclusion) {
            relation_score -= transfer_exclusion_penalty(*exclusion);
            push_unique_warning(&mut warnings, transfer_exclusion_warning(*exclusion));
        }
    }

    relation_score += match metadata.transfer_strength {
        TransferStrength::Structural => 12,
        TransferStrength::Partial => 4,
        TransferStrength::Dangerous => -80,
    };

    let authority_fit = relation_authority_fit(candidate.entry.authority_model, query);
    match authority_fit {
        AuthorityFit::Matches => relation_score += 10,
        AuthorityFit::Compatible => relation_score += 4,
        AuthorityFit::Mismatch => {
            relation_score -= 40;
            push_unique_warning(&mut warnings, "authority warning");
        }
        AuthorityFit::NotAssessed => {}
    }

    add_relation_warnings(&mut warnings, metadata, query);

    let rank_band = relation_rank_band(relation_score, &warnings);
    let decision = relation_decision(metadata, query, rank_band);

    Some(RelationCandidate {
        candidate,
        relation_score,
        rank_band,
        matched_relations,
        authority_fit,
        decision,
        warnings,
        plain_language_fallback: relation_static_fallback(query),
    })
}

fn relation_suppressed_for_query(query: &RelationQuery<'_>) -> Vec<SuppressedCandidate<'static>> {
    let mut suppressed = suppressed_for_query(&query.base);

    if query.base.authority_model == Some(AuthorityModel::Owner)
        && query.target_relation == Some(TargetRelation::DirectedAuthority)
    {
        suppress_accepted_relation_candidate(
            &mut suppressed,
            "four-way-stop",
            "Four-way stop",
            "peer turn-taking conflicts with owner-directed action",
            "false_authority_transfer",
            "authority",
            "The incident owner should state the decision path and next action.",
        );
        suppress_accepted_relation_candidate(
            &mut suppressed,
            "merge-lane",
            "Merge lane",
            "flow-joining wording conflicts with owner-directed action",
            "false_authority_transfer",
            "authority",
            "The incident owner should state the decision path and next action.",
        );
    }

    suppressed
}

fn suppress_accepted_relation_candidate(
    suppressed: &mut Vec<SuppressedCandidate<'static>>,
    candidate_id: &'static str,
    candidate_name: &'static str,
    matched_reason: &'static str,
    rejection_class: &'static str,
    violated_boundary: &'static str,
    plain_language_fallback: &'static str,
) {
    if suppressed
        .iter()
        .any(|candidate| candidate.candidate_id == candidate_id)
    {
        return;
    }

    suppressed.push(SuppressedCandidate {
        candidate_id,
        candidate_name,
        status: FrameStatus::Accepted,
        matched_reason,
        rejection_class,
        violated_boundary,
        safer_frame: None,
        plain_language_fallback,
        source_docs: &["README.md"],
        display_rule: DisplayRule::ExplainWhenRequested,
    });
}

fn relation_fallbacks(
    query: &RelationQuery<'_>,
    suppressed: &[SuppressedCandidate<'static>],
) -> Vec<&'static str> {
    if let Some(fallback) = relation_static_fallback(query) {
        return vec![fallback];
    }

    unique_fallbacks(suppressed)
}

fn relation_static_fallback(query: &RelationQuery<'_>) -> Option<&'static str> {
    match (
        query.target_relation,
        query.constraint,
        query.protected_value,
    ) {
        (Some(TargetRelation::DirectedAuthority), _, Some(ProtectedValue::IncidentControl)) => {
            Some("The incident owner should state the decision path and next action.")
        }
        (
            Some(TargetRelation::RequiredGate),
            Some(ConstraintRelation::AuthorityMissing),
            Some(ProtectedValue::DecisionLegitimacy),
        ) => Some("This is an unresolved preference or decision-rights issue."),
        (
            Some(TargetRelation::PerspectiveRepair),
            Some(ConstraintRelation::FactsKnown),
            Some(ProtectedValue::RepairAccountability),
        ) => Some("Facts are now known; name harm, repair, and ownership."),
        _ => None,
    }
}

fn relation_authority_fit(
    candidate_authority: AuthorityModel,
    query: &RelationQuery<'_>,
) -> AuthorityFit {
    let Some(authority) = query.base.authority_model else {
        return AuthorityFit::NotAssessed;
    };

    if candidate_authority == authority {
        return AuthorityFit::Matches;
    }

    if query.target_relation == Some(TargetRelation::ProtectedPartyDuty)
        && candidate_authority == AuthorityModel::Peer
    {
        return AuthorityFit::Mismatch;
    }

    if query.target_relation == Some(TargetRelation::DirectedAuthority)
        && candidate_authority == AuthorityModel::Peer
    {
        return AuthorityFit::Mismatch;
    }

    AuthorityFit::Compatible
}

fn relation_rank_band(score: i16, warnings: &[&str]) -> RankBand {
    if warnings.iter().any(|warning| {
        warning.contains("authority")
            || warning.contains("protected-value")
            || warning.contains("buffer")
            || warning.contains("coupling")
            || warning.contains("structural evidence")
            || warning.contains("restart condition")
            || warning.contains("destination")
            || warning.contains("scarce resource")
            || warning.contains("load")
    }) {
        RankBand::Demoted
    } else if score < 0 {
        RankBand::Suppressed
    } else if score >= 80 {
        RankBand::Strong
    } else {
        RankBand::UsableWithWarning
    }
}

fn relation_decision(
    metadata: &RelationMetadata,
    query: &RelationQuery<'_>,
    rank_band: RankBand,
) -> RelationDecision {
    if rank_band == RankBand::Suppressed
        || metadata.transfer_strength == TransferStrength::Dangerous
    {
        if query.target_relation == Some(TargetRelation::RequiredGate) {
            RelationDecision::ExplainRejection
        } else {
            RelationDecision::FallbackOnly
        }
    } else if query.constraint == Some(ConstraintRelation::Coupling) {
        RelationDecision::RecommendSequence
    } else if query.constraint == Some(ConstraintRelation::EvidenceMissing) {
        RelationDecision::RecommendWithEvidenceWarning
    } else if query.target_relation == Some(TargetRelation::StabilizationReentry) {
        RelationDecision::RecommendSequence
    } else {
        RelationDecision::RecommendBoundaryFrame
    }
}

fn add_relation_warnings(
    warnings: &mut Vec<&'static str>,
    metadata: &RelationMetadata,
    query: &RelationQuery<'_>,
) {
    if query.target_relation == Some(TargetRelation::ProtectedPartyDuty)
        && metadata
            .target_relations
            .contains(&TargetRelation::PeerTurnTaking)
    {
        push_unique_warning(warnings, "authority warning");
    }

    if query.constraint == Some(ConstraintRelation::Coupling)
        && metadata.transfer_strength == TransferStrength::Partial
    {
        push_unique_warning(warnings, "coupling risk");
    }

    if query.constraint == Some(ConstraintRelation::EvidenceMissing) {
        push_unique_warning(warnings, "evidence boundary");
        if query.target_relation == Some(TargetRelation::AttentionLimit) {
            push_unique_warning(warnings, "missing signal");
        } else {
            push_unique_warning(warnings, "threshold required");
        }
    }
}

fn push_unique_warning(warnings: &mut Vec<&'static str>, warning: &'static str) {
    if !warnings.contains(&warning) {
        warnings.push(warning);
    }
}

fn target_relation_name(relation: TargetRelation) -> &'static str {
    match relation {
        TargetRelation::PeerTurnTaking => "peer_turn_taking",
        TargetRelation::ProtectedPartyDuty => "protected_party_duty",
        TargetRelation::DirectedAuthority => "directed_authority",
        TargetRelation::FlowJoining => "flow_joining",
        TargetRelation::RequiredGate => "required_gate",
        TargetRelation::ThresholdSignal => "threshold_signal",
        TargetRelation::PerspectiveRepair => "perspective_repair",
        TargetRelation::AttentionLimit => "attention_limit",
        TargetRelation::DependencyIntegrity => "dependency_integrity",
        TargetRelation::PaceAdjustment => "pace_adjustment",
        TargetRelation::StabilizationReentry => "stabilization_reentry",
        TargetRelation::RecoveryPause => "recovery_pause",
        TargetRelation::RouteAdjustment => "route_adjustment",
        TargetRelation::ReserveTracking => "reserve_tracking",
    }
}

fn constraint_relation_name(relation: ConstraintRelation) -> &'static str {
    match relation {
        ConstraintRelation::Coupling => "coupling",
        ConstraintRelation::EvidenceMissing => "evidence_missing",
        ConstraintRelation::AuthorityMissing => "authority_missing",
        ConstraintRelation::FactsKnown => "facts_known",
    }
}

fn protected_value_name(value: ProtectedValue) -> &'static str {
    match value {
        ProtectedValue::CustomerSafety => "customer safety",
        ProtectedValue::IncidentControl => "incident control",
        ProtectedValue::SystemStability => "system stability",
        ProtectedValue::DecisionQuality => "decision quality",
        ProtectedValue::DecisionLegitimacy => "decision legitimacy",
        ProtectedValue::RepairAccountability => "repair accountability",
    }
}

fn transfer_exclusion_warning(exclusion: TransferExclusion) -> &'static str {
    match exclusion {
        TransferExclusion::PeerTurnsUnderOwnerAuthority => "relation conflict",
        TransferExclusion::StrongActorDutyShiftedToProtectedParty => "protected-value warning",
        TransferExclusion::SpeedWithoutSafetyGate => "buffer evidence required",
        TransferExclusion::StatusWithoutEvidence => "evidence boundary",
        TransferExclusion::UnsupportedAuthorityGate => "false authority transfer",
        TransferExclusion::StoryAfterFactsKnown => "repair required",
        TransferExclusion::UnknownTreatedAsStructural => "structural evidence required",
        TransferExclusion::PauseWithoutRestartCondition => "restart condition required",
        TransferExclusion::StopWithoutDestination => "destination required",
        TransferExclusion::ScarceResourceMissing => "scarce resource required",
        TransferExclusion::LoadMissing => "load required",
    }
}

fn transfer_exclusion_penalty(exclusion: TransferExclusion) -> i16 {
    match exclusion {
        TransferExclusion::StatusWithoutEvidence => 0,
        TransferExclusion::UnknownTreatedAsStructural => 60,
        TransferExclusion::PauseWithoutRestartCondition => 60,
        TransferExclusion::StopWithoutDestination => 60,
        TransferExclusion::ScarceResourceMissing => 60,
        TransferExclusion::LoadMissing => 60,
        TransferExclusion::PeerTurnsUnderOwnerAuthority
        | TransferExclusion::StrongActorDutyShiftedToProtectedParty
        | TransferExclusion::SpeedWithoutSafetyGate => 60,
        TransferExclusion::UnsupportedAuthorityGate | TransferExclusion::StoryAfterFactsKnown => {
            100
        }
    }
}

fn contains_ignore_ascii_case(haystack: &[&str], needle: &str) -> bool {
    haystack
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(needle))
}

fn contains_word(text: &str, phrase: &str) -> bool {
    let text = text.to_ascii_lowercase();
    let phrase = phrase.to_ascii_lowercase();
    text.contains(&phrase)
}

fn text_overlaps(left: &str, right: &str) -> bool {
    let right = right.to_ascii_lowercase();
    left.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| word.len() >= 4)
        .map(str::to_ascii_lowercase)
        .any(|word| right.contains(&word))
}

fn unique_fallbacks(suppressed: &[SuppressedCandidate<'static>]) -> Vec<&'static str> {
    let mut fallbacks = Vec::new();
    for candidate in suppressed {
        if !fallbacks.contains(&candidate.plain_language_fallback) {
            fallbacks.push(candidate.plain_language_fallback);
        }
    }
    fallbacks
}

fn review_entries_for_lifecycle(
    query: &FrameQuery<'_>,
    lifecycle: &LifecycleFilter<'_>,
) -> Vec<ReviewCandidate<'static>> {
    if matches!(
        lifecycle.mode,
        VisibilityMode::DefaultSearch | VisibilityMode::ExplanationMode
    ) {
        return Vec::new();
    }

    REVIEW_CATALOG
        .iter()
        .filter(|entry| review_entry_allowed(entry, lifecycle))
        .filter(|entry| review_entry_matches_query(entry, query))
        .map(|entry| ReviewCandidate {
            entry,
            result_class: ResultClass::ReviewOnly,
        })
        .collect()
}

fn review_entry_allowed(entry: &ReviewFrameEntry, lifecycle: &LifecycleFilter<'_>) -> bool {
    match lifecycle.mode {
        VisibilityMode::CatalogReview => lifecycle.allowed_statuses.contains(&entry.status),
        VisibilityMode::AntiPatternReview => entry.review_family == ReviewFamily::AntiPattern,
        VisibilityMode::DocsCatalogPreview => {
            entry.review_family == ReviewFamily::DocsCatalogCandidate
                && lifecycle.allowed_statuses.contains(&entry.status)
        }
        VisibilityMode::DefaultSearch | VisibilityMode::ExplanationMode => false,
    }
}

fn review_entry_matches_query(entry: &ReviewFrameEntry, query: &FrameQuery<'_>) -> bool {
    if query
        .authority_model
        .is_some_and(|model| entry.authority_model != Some(model))
    {
        return false;
    }

    if query
        .risk_band
        .is_some_and(|risk_band| entry.risk_band != Some(risk_band))
    {
        return false;
    }

    if query
        .application_pack
        .is_some_and(|pack| !entry.application_packs.contains(&pack))
    {
        return false;
    }

    if query
        .tags
        .iter()
        .any(|tag| !contains_ignore_ascii_case(entry.tags, tag))
    {
        return false;
    }

    let situation = query.situation.trim();
    if situation.is_empty() {
        return true;
    }

    contains_word(situation, entry.id)
        || contains_word(situation, entry.name)
        || entry
            .matched_terms
            .iter()
            .any(|term| contains_word(situation, term))
        || entry
            .target_situations
            .iter()
            .any(|target| text_overlaps(situation, target))
}

fn suppressed_for_query(query: &FrameQuery<'_>) -> Vec<SuppressedCandidate<'static>> {
    let mut suppressed: Vec<_> = REVIEW_SUPPRESSION_RULES
        .iter()
        .filter_map(|rule| rule.to_suppressed(query))
        .collect();

    suppressed.extend(
        ACCEPTED_SUPPRESSION_RULES
            .iter()
            .filter(|rule| rule.matches(query))
            .map(|rule| rule.report),
    );

    suppressed
}

#[derive(Debug, Clone, Copy)]
struct ReviewSuppressionRule {
    review_id: &'static str,
    terms: &'static [&'static str],
    authority_model: Option<AuthorityModel>,
    application_pack: Option<ApplicationPack>,
    matched_reason: &'static str,
    rejection_class: Option<&'static str>,
    violated_boundary: Option<&'static str>,
    plain_language_fallback: Option<&'static str>,
    source_docs: Option<&'static [&'static str]>,
    display_rule: Option<DisplayRule>,
}

impl ReviewSuppressionRule {
    fn to_suppressed(self, query: &FrameQuery<'_>) -> Option<SuppressedCandidate<'static>> {
        if !self.matches(query) {
            return None;
        }

        let entry = review_entry_by_id(self.review_id)?;
        Some(SuppressedCandidate {
            candidate_id: entry.id,
            candidate_name: entry.name,
            status: entry.status,
            matched_reason: self.matched_reason,
            rejection_class: self.rejection_class.unwrap_or(entry.rejection_class),
            violated_boundary: self.violated_boundary.unwrap_or(entry.violated_boundary),
            safer_frame: entry.safer_frame,
            plain_language_fallback: self
                .plain_language_fallback
                .unwrap_or(entry.plain_language_fallback),
            source_docs: self.source_docs.unwrap_or(entry.source_docs),
            display_rule: self.display_rule.unwrap_or(entry.display_rule),
        })
    }

    fn matches(self, query: &FrameQuery<'_>) -> bool {
        if self
            .authority_model
            .is_some_and(|model| query.authority_model != Some(model))
        {
            return false;
        }

        if self
            .application_pack
            .is_some_and(|pack| query.application_pack != Some(pack))
        {
            return false;
        }

        self.terms
            .iter()
            .any(|term| contains_word(query.situation, term))
    }
}

#[derive(Debug, Clone, Copy)]
struct AcceptedSuppressionRule {
    terms: &'static [&'static str],
    authority_model: Option<AuthorityModel>,
    application_pack: Option<ApplicationPack>,
    report: SuppressedCandidate<'static>,
}

impl AcceptedSuppressionRule {
    fn matches(self, query: &FrameQuery<'_>) -> bool {
        if self
            .authority_model
            .is_some_and(|model| query.authority_model != Some(model))
        {
            return false;
        }

        if self
            .application_pack
            .is_some_and(|pack| query.application_pack != Some(pack))
        {
            return false;
        }

        self.terms
            .iter()
            .any(|term| contains_word(query.situation, term))
    }
}

fn review_entry_by_id(id: &str) -> Option<&'static ReviewFrameEntry> {
    REVIEW_CATALOG.iter().find(|entry| entry.id == id)
}

#[allow(dead_code)]
fn relation_metadata_by_id(id: &str) -> Option<&'static RelationMetadata> {
    RELATION_METADATA
        .iter()
        .find(|metadata| metadata.frame_id == id)
}

#[allow(dead_code)]
const RELATION_METADATA: &[RelationMetadata] = &[
    RelationMetadata {
        frame_id: "four-way-stop",
        target_relations: &[TargetRelation::PeerTurnTaking],
        constraint_relations: &[],
        protected_values: &[],
        transfer_strength: TransferStrength::Structural,
        exclusions: &[
            TransferExclusion::PeerTurnsUnderOwnerAuthority,
            TransferExclusion::StrongActorDutyShiftedToProtectedParty,
        ],
    },
    RelationMetadata {
        frame_id: "crosswalk-yield",
        target_relations: &[TargetRelation::ProtectedPartyDuty],
        constraint_relations: &[],
        protected_values: &[ProtectedValue::CustomerSafety],
        transfer_strength: TransferStrength::Structural,
        exclusions: &[],
    },
    RelationMetadata {
        frame_id: "merge-lane",
        target_relations: &[TargetRelation::FlowJoining],
        constraint_relations: &[],
        protected_values: &[],
        transfer_strength: TransferStrength::Partial,
        exclusions: &[
            TransferExclusion::PeerTurnsUnderOwnerAuthority,
            TransferExclusion::SpeedWithoutSafetyGate,
        ],
    },
    RelationMetadata {
        frame_id: "red-yellow-green",
        target_relations: &[TargetRelation::ThresholdSignal],
        constraint_relations: &[ConstraintRelation::EvidenceMissing],
        protected_values: &[ProtectedValue::DecisionQuality],
        transfer_strength: TransferStrength::Structural,
        exclusions: &[
            TransferExclusion::StatusWithoutEvidence,
            TransferExclusion::ScarceResourceMissing,
        ],
    },
];

const REVIEW_SUPPRESSION_RULES: &[ReviewSuppressionRule] = &[];

const ACCEPTED_SUPPRESSION_RULES: &[AcceptedSuppressionRule] = &[AcceptedSuppressionRule {
    terms: &["incident response", "direct the next action"],
    authority_model: Some(AuthorityModel::Owner),
    application_pack: Some(ApplicationPack::Operations),
    report: SuppressedCandidate {
        candidate_id: "four-way-stop",
        candidate_name: "Four-way stop",
        status: FrameStatus::Accepted,
        matched_reason: "turn-order wording matches the query",
        rejection_class: "false_authority_transfer",
        violated_boundary: "authority",
        safer_frame: None,
        plain_language_fallback:
            "The incident owner should state the decision path and next action.",
        source_docs: &["README.md"],
        display_rule: DisplayRule::ExplainWhenRequested,
    },
}];

pub const REVIEW_CATALOG: &[ReviewFrameEntry] = &[];

pub const STARTER_CATALOG: &[FrameEntry] = &[
    FrameEntry {
        id: "red-yellow-green",
        name: "Red / yellow / green",
        kind: FrameKind::Status,
        status: FrameStatus::Accepted,
        claim_strength: ClaimStrength::Heuristic,
        risk_band: RiskBand::Medium,
        authority_model: AuthorityModel::Operator,
        application_packs: &[
            ApplicationPack::Product,
            ApplicationPack::Operations,
            ApplicationPack::Leadership,
            ApplicationPack::AiAgent,
        ],
        everyday_source: "Traffic signal",
        target_situations: &["progress readiness", "release health", "operational status"],
        tags: &["status", "readiness", "progress", "gate"],
        action_cue: "Stop, watch, or proceed.",
        evidence_boundary: "Check which threshold changed and what would move the status.",
        failure_mode: "Hides why status changed unless paired with evidence.",
        related: &[],
    },
    FrameEntry {
        id: "four-way-stop",
        name: "Four-way stop",
        kind: FrameKind::Coordination,
        status: FrameStatus::Accepted,
        claim_strength: ClaimStrength::Heuristic,
        risk_band: RiskBand::Medium,
        authority_model: AuthorityModel::Peer,
        application_packs: &[
            ApplicationPack::Product,
            ApplicationPack::Operations,
            ApplicationPack::Leadership,
            ApplicationPack::AiAgent,
        ],
        everyday_source: "Drivers negotiating turn order",
        target_situations: &[
            "peer teams sharing constrained attention",
            "coordination turn order",
        ],
        tags: &["coordination", "priority", "turn-order", "handoff"],
        action_cue: "Pause, read priority, signal intent, then proceed visibly.",
        evidence_boundary: "Check whether parties are peers or one owner has authority.",
        failure_mode: "Breaks when authority, urgency, or safety rules are not equal.",
        related: &["merge-lane", "crosswalk-yield"],
    },
    FrameEntry {
        id: "crosswalk-yield",
        name: "Crosswalk yield",
        kind: FrameKind::Coordination,
        status: FrameStatus::Accepted,
        claim_strength: ClaimStrength::Heuristic,
        risk_band: RiskBand::Medium,
        authority_model: AuthorityModel::ProtectedParty,
        application_packs: &[
            ApplicationPack::Product,
            ApplicationPack::Operations,
            ApplicationPack::Leadership,
        ],
        everyday_source: "Pedestrian priority at a crossing",
        target_situations: &["protecting vulnerable users", "downstream review capacity"],
        tags: &["coordination", "safety", "vulnerability", "priority"],
        action_cue: "The stronger actor absorbs delay before optimizing throughput.",
        evidence_boundary: "Name the protected value and who has the duty to slow down.",
        failure_mode: "Can be patronizing if a person or team is labeled as weak.",
        related: &["four-way-stop", "merge-lane"],
    },
    FrameEntry {
        id: "merge-lane",
        name: "Merge lane",
        kind: FrameKind::Coordination,
        status: FrameStatus::Accepted,
        claim_strength: ClaimStrength::Heuristic,
        risk_band: RiskBand::Medium,
        authority_model: AuthorityModel::Peer,
        application_packs: &[
            ApplicationPack::Product,
            ApplicationPack::Operations,
            ApplicationPack::AiAgent,
        ],
        everyday_source: "Joining moving traffic",
        target_situations: &[
            "integrating work into an active system",
            "joining roadmap in flight",
        ],
        tags: &["coordination", "integration", "timing", "handoff"],
        action_cue: "Match speed, signal intent, find a gap, and join predictably.",
        evidence_boundary: "Check whether timing is enough or explicit approval is required.",
        failure_mode: "Can understate the need for explicit approval gates.",
        related: &["four-way-stop", "crosswalk-yield"],
    },
];

#[cfg(test)]
mod public_scope_tests {
    use super::*;

    #[test]
    fn starter_catalog_has_only_the_four_public_entries() {
        let index = FrameIndex::new();
        let ids: Vec<_> = index.entries().iter().map(|entry| entry.id).collect();
        assert_eq!(
            ids,
            [
                "red-yellow-green",
                "four-way-stop",
                "crosswalk-yield",
                "merge-lane"
            ]
        );
        assert!(index.review_entries().is_empty());
        for entry in index.entries() {
            assert!(entry.related.iter().all(|related| ids.contains(related)));
            assert_eq!(entry.claim_strength, ClaimStrength::Heuristic);
        }
    }

    #[test]
    fn coordination_query_prefers_the_peer_turn_taking_frame() {
        let query = FrameQuery::new("two teams need turn order around constrained attention")
            .with_kind(FrameKind::Coordination)
            .with_tags(&["priority"]);
        let matches = FrameIndex::new().search_top(&query, 1);
        assert_eq!(matches[0].entry.id, "four-way-stop");
    }
}
