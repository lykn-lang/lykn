pub mod func_check;
mod lexical_owners;
mod local_types;
pub(crate) use local_types::{DeclarationId, ResolvedType};
pub mod maranget;
pub mod match_check;
mod match_subject;
mod parametric_construction;
pub mod pattern;
pub mod prelude;
#[allow(dead_code)]
mod producer_verification;
mod resolved_consumers;
pub use producer_verification::closure::{
    ClosureBuild, ClosureEdge, ClosureInputs, ClosureProduct, ClosureUnit, producer_imports,
};
pub use producer_verification::{
    Assertions, Options as ProducerOptions, ProducerCompiler, Profile,
};
pub use resolved_consumers::{analyze_resolved_consumer, source_imports};
pub mod scope;
mod type_names;
pub mod type_registry;

use crate::ast::sexpr::{AnnotationOccurrenceId, SExpr};
use crate::ast::surface::{ClassMemberForm, Pattern, SurfaceForm, ThreadingStep, TypeAnnotation};
use crate::binding::{BindingKind, binding_names_in_pattern};
use crate::diagnostics::{Diagnostic, Severity};
use crate::reader::source_loc::Span;
use lexical_owners::FunctionLocator;
use lexical_owners::{FieldLocator, LexicalOwners, ModuleBindingLocator, OwnerFacts};
use local_types::LocalTypes;
use scope::ScopeTracker;
use std::collections::{HashMap, HashSet};
use std::fmt;
pub(crate) use type_names::BuiltinDtsType;
use type_registry::TypeRegistry;

/// A surface program and the registry produced by successful semantic analysis.
///
/// The fields are private so emitters cannot accidentally combine forms with a
/// registry from another analysis run.
///
/// # Examples
///
/// ```
/// use lykn_lang::{analysis::analyze, classifier, emitter, reader, resolver};
///
/// let parsed = reader::read("(bind answer 42)")?;
/// let resolved = resolver::resolve(&parsed);
/// let forms = classifier::classify(&resolved).expect("source classifies");
/// let unit = analyze(forms).expect("source analyzes");
/// let kernel = emitter::emit(&unit, false)?;
/// assert!(!kernel.is_empty());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// Construction is intentionally restricted to [`analyze`].
/// This example supplies valid values for every field, so privacy is the only
/// reason the construction is rejected.
///
/// ```compile_fail,E0451
/// use lykn_lang::{analysis::{analyze, AnalyzedUnit}, ast::surface::SurfaceForm};
/// let original: AnalyzedUnit = analyze(Vec::<SurfaceForm>::new()).unwrap();
/// let _forged = AnalyzedUnit { forms: Vec::<SurfaceForm>::new(), ..original };
/// ```
#[derive(Debug)]
pub struct AnalyzedUnit {
    fp_calls: parametric_construction::FpCalls,
    forms: Vec<SurfaceForm>,
    type_registry: TypeRegistry,
    local_types: LocalTypes,
    public_type_names: HashMap<String, String>,
    lexical_owners: OwnerFacts,
    diagnostics: Vec<Diagnostic>,
    producer_unit: bool,
}

impl AnalyzedUnit {
    /// Return optional, definition-local contract spellings keyed by clause span.
    /// This query does not change inference or the analyzed unit.
    pub fn return_annotations(&self) -> Vec<(crate::reader::source_loc::Span, String)> {
        let collected = collect_analysis_inputs_with_graph(
            &self.forms,
            true,
            None,
            false,
            InterfaceMode::Ordinary,
        );
        parametric_construction::return_annotations(&self.forms, &collected)
    }

    pub(crate) fn fp_calls(&self) -> &parametric_construction::FpCalls {
        &self.fp_calls
    }
    pub(crate) fn is_producer_unit(&self) -> bool {
        self.producer_unit
    }

    pub(crate) fn resolved_owner_name(&self, id: &DeclarationId) -> Option<&str> {
        (0..self.forms.len()).find_map(|ordinal| {
            let owner = self.local_types.owner_at(ordinal)?;
            (owner.declaration == *id)
                .then(|| self.local_types.source_owner_name(&owner, &self.forms))
                .flatten()
        })
    }

    pub(crate) fn resolved_owner_ordinal(&self, id: &DeclarationId) -> Option<usize> {
        (0..self.forms.len()).find(|ordinal| {
            self.local_types
                .owner_at(*ordinal)
                .is_some_and(|owner| owner.declaration == *id)
        })
    }

    pub(crate) fn resolved_field_type(
        &self,
        ordinal: usize,
        case: &str,
        field: &str,
    ) -> Option<&ResolvedType> {
        let owner = self.local_types.owner_at(ordinal)?;
        self.local_types
            .generic_graph
            .as_ref()?
            .owners
            .iter()
            .find(|g| g.owner == owner)?
            .fields
            .iter()
            .find(|f| f.constructor == case && f.field == field)
            .map(|f| &f.ty)
    }
    /// Returns the forms that were analyzed, in source order.
    pub fn forms(&self) -> &[SurfaceForm] {
        &self.forms
    }

    /// Returns the successful analysis diagnostics in original order.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    pub(crate) fn type_registry(&self) -> &TypeRegistry {
        &self.type_registry
    }

    pub(crate) fn declared_type_at(
        &self,
        source_ordinal: usize,
    ) -> Option<local_types::TypeDeclaration<'_>> {
        self.local_types
            .declaration_at_forms(&self.forms, source_ordinal)
    }

    pub(crate) fn is_parametric_type_at(&self, source_ordinal: usize) -> bool {
        self.local_types.is_generic_at(source_ordinal)
    }

    pub(crate) fn active_local_type_at(&self, source_ordinal: usize) -> bool {
        self.local_types.is_active_at(source_ordinal)
    }

    pub(crate) fn frozen_outer_type_at(&self, source_ordinal: usize) -> bool {
        self.local_types.is_frozen_outer_at(source_ordinal)
    }

    pub(crate) fn public_local_type_at(&self, source_ordinal: usize) -> bool {
        self.local_types.is_public_export_at(source_ordinal)
    }

    /// Returns the emitted TypeScript name for an active local type owner,
    /// when `name` resolves to that exact source declaration.
    pub(crate) fn public_type_name(&self, name: &str) -> Option<&str> {
        self.public_type_names.get(name).map(String::as_str)
    }

    /// Whether the exact named local type is both explicitly exported and
    /// selected by the frozen-outer profile.
    pub fn is_public_frozen_outer_owner(&self, name: &str) -> bool {
        self.forms.iter().enumerate().any(|(ordinal, _)| {
            self.local_types
                .declaration_at_forms(&self.forms, ordinal)
                .is_some_and(|declaration| declaration.name == name)
                && self.local_types.is_frozen_outer_at(ordinal)
                && self.local_types.is_public_export_at(ordinal)
        })
    }

    pub(crate) fn root_export_is_local_case(&self, source_ordinal: usize, name: &str) -> bool {
        let Some(owner) = self.local_types.owner_at(source_ordinal) else {
            return false;
        };
        self.local_types
            .case_for_owner(&owner, name, &self.forms)
            .is_some()
            && self.lexical_owners.root_binding(name).is_none()
    }

    /// Returns active local type declarations in source declaration order.
    pub(crate) fn active_local_type_ordinals(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.forms.len()).filter(|ordinal| self.local_types.is_active_at(*ordinal))
    }

    /// Resolves the nominal owner of one authentic annotation occurrence,
    /// returning its declaration ordinal only when that private owner has
    /// already been activated by a qualified Source use.
    pub(crate) fn active_annotation_owner_ordinal(
        &self,
        occurrence: AnnotationOccurrenceId,
    ) -> Option<usize> {
        let owner = self.lexical_owners.annotation_owner(occurrence)?;
        let ordinal = self.local_types.owner_source_ordinal(owner)?;
        (self.local_types.is_active_at(ordinal) || self.local_types.is_external(ordinal))
            .then_some(ordinal)
    }

    pub(crate) fn active_annotation_owners(
        &self,
    ) -> impl Iterator<Item = (AnnotationOccurrenceId, usize)> + '_ {
        self.lexical_owners
            .annotation_owners()
            .filter_map(|(occurrence, owner)| {
                let ordinal = self.local_types.owner_source_ordinal(owner)?;
                self.local_types
                    .is_active_at(ordinal)
                    .then_some(ordinal)
                    .or_else(|| self.local_types.is_external(ordinal).then_some(ordinal))
                    .map(|ordinal| (occurrence, ordinal))
            })
    }

    pub(crate) fn qualified_pattern_specs(&self) -> Vec<(u64, usize, String, Vec<String>)> {
        self.lexical_owners
            .qualified_pattern_cases()
            .filter_map(|(id, case)| {
                Some((
                    id,
                    self.local_types.owner_source_ordinal(&case.owner)?,
                    self.local_types.case_name(case, &self.forms)?.to_owned(),
                    self.local_types.case_field_names(case, &self.forms)?,
                ))
            })
            .collect()
    }

    pub(crate) fn imported_adt_bindings(
        &self,
    ) -> Vec<(String, String, crate::type_interfaces::Export, usize)> {
        self.local_types
            .imported()
            .iter()
            .filter_map(|binding| {
                Some((
                    binding.local.clone(),
                    binding.specifier.clone(),
                    binding.export.clone(),
                    self.local_types.owner_source_ordinal(&binding.owner)?,
                ))
            })
            .collect()
    }
    pub(crate) fn imported_case_uses(
        &self,
    ) -> Vec<(crate::ast::sexpr::QualifiedCallId, usize, String)> {
        self.lexical_owners
            .emission_cases()
            .filter_map(|(id, case)| {
                let ordinal = self.local_types.owner_source_ordinal(&case.owner)?;
                self.local_types.is_external(ordinal).then_some(())?;
                Some((
                    id,
                    ordinal,
                    self.local_types.case_name(case, &self.forms)?.to_owned(),
                ))
            })
            .collect()
    }

    pub(crate) fn external_field_owner_ordinal(
        &self,
        ordinal: usize,
        case: usize,
        field: usize,
    ) -> Option<usize> {
        self.local_types.owner_source_ordinal(
            self.local_types
                .external_field_owner(ordinal, case, field)?,
        )
    }

    pub(crate) fn external_type_ordinals(&self) -> impl Iterator<Item = usize> + '_ {
        self.local_types.external_ordinals()
    }
    pub(crate) fn interface_exports(&self) -> &[crate::type_interfaces::Export] {
        self.local_types.current_exports()
    }

    pub(crate) fn captured_field_type_name(
        &self,
        source_ordinal: usize,
        constructor_index: usize,
        field_index: usize,
    ) -> Option<&str> {
        let owner = self.lexical_owners.field_owner(FieldLocator {
            source_ordinal,
            constructor_index,
            field_index,
        })?;
        self.local_types.source_owner_name(owner, &self.forms)
    }

    pub(crate) fn captured_function_type_name(
        &self,
        source_ordinal: usize,
        annotation: &str,
    ) -> Option<&str> {
        let owner = self
            .lexical_owners
            .function_owner(&FunctionLocator::root(source_ordinal), annotation)?;
        self.local_types.source_owner_name(owner, &self.forms)
    }

    pub(crate) fn captured_module_binding_type_name(
        &self,
        source_ordinal: usize,
        pair: usize,
    ) -> Option<&str> {
        let owner = self
            .lexical_owners
            .module_binding_owner(ModuleBindingLocator {
                source_ordinal,
                pair,
            })?;
        self.local_types.source_owner_name(owner, &self.forms)
    }

    /// Resolve one name in a binding's complete type application at its
    /// original lexical site, including nested type arguments.
    pub(crate) fn captured_module_binding_type_argument_name(
        &self,
        source_ordinal: usize,
        pair: usize,
        name: &str,
    ) -> Option<&str> {
        let owner = self.lexical_owners.module_binding_type_owner(
            ModuleBindingLocator {
                source_ordinal,
                pair,
            },
            name,
        )?;
        self.local_types.source_owner_name(owner, &self.forms)
    }
}

/// Diagnostics from an analysis run that did not produce an [`AnalyzedUnit`].
///
/// The diagnostic slice retains every original diagnostic, including warnings
/// and informational messages. Its display form renders errors in source
/// analysis order.
#[derive(Debug)]
pub struct AnalysisFailure {
    diagnostics: Vec<Diagnostic>,
}

impl AnalysisFailure {
    /// Returns all diagnostics from the failed analysis, in original order.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}

impl fmt::Display for AnalysisFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for diagnostic in self
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.severity == Severity::Error)
        {
            if !first {
                writeln!(f)?;
            }
            write!(f, "{diagnostic}")?;
            first = false;
        }
        Ok(())
    }
}

impl std::error::Error for AnalysisFailure {}

/// Run all analysis passes and return an owned unit only when no errors occur.
///
/// The input vector is retained by the successful unit, so emitters consume
/// only forms paired with the registry generated from those same forms.
///
/// # Errors
///
/// Returns every diagnostic if one or more errors were found; otherwise
/// warnings and informational diagnostics are retained by the returned unit.
///
/// ```compile_fail
/// use lykn_lang::{analysis::type_registry::TypeRegistry, ast::surface::SurfaceForm, emitter};
/// # let forms: Vec<SurfaceForm> = Vec::new();
/// let registry = TypeRegistry::default();
/// let _ = emitter::emit(&forms, &registry, false);
/// ```
pub fn analyze(forms: Vec<SurfaceForm>) -> Result<AnalyzedUnit, AnalysisFailure> {
    analyze_inner(forms, false, None, false, InterfaceMode::Ordinary)
}

/// Analyze forms classified from a strict `.lykn` Source unit.
///
/// In addition to the checks performed by [`analyze`], this entry point
/// validates direct, statically owned qualified ADT applications. Callers
/// must pass the same expanded and strictly classified forms that they intend
/// to emit; generic or lax analysis should continue to use [`analyze`].
///
/// # Errors
///
/// Returns all analysis diagnostics, including unknown qualified cases,
/// zero-field case calls, and fixed-arity mismatches.
pub fn analyze_strict_source(forms: Vec<SurfaceForm>) -> Result<AnalyzedUnit, AnalysisFailure> {
    analyze_inner(forms, true, None, false, InterfaceMode::Ordinary)
}

/// Analyze strict Source against an explicit, validated v1 interface graph.
pub fn analyze_strict_source_with_interfaces(
    forms: Vec<SurfaceForm>,
    graph: &crate::type_interfaces::TypeGraph,
) -> Result<AnalyzedUnit, AnalysisFailure> {
    analyze_inner(forms, true, None, false, InterfaceMode::V1(graph))
}

/// Analyze strict Source with one exact private owner selected for
/// the experimental frozen-outer producer profile.
///
/// The selected owner is activated even when Source has no qualified use of
/// it. Public owners are rejected by analysis. Direct generic owners use the
/// existing bounded L2 construction checks and retain their erased runtime
/// boundary.
pub fn analyze_strict_source_with_frozen_outer(
    forms: Vec<SurfaceForm>,
    owner_name: &str,
) -> Result<AnalyzedUnit, AnalysisFailure> {
    analyze_inner(
        forms,
        true,
        Some(owner_name),
        false,
        InterfaceMode::Ordinary,
    )
}

/// Analyze an explicitly exported monomorphic owner for the isolated F1.2
/// frozen-outer package route.
pub fn analyze_strict_source_with_exported_frozen_outer(
    forms: Vec<SurfaceForm>,
    owner_name: &str,
) -> Result<AnalyzedUnit, AnalysisFailure> {
    analyze_inner(forms, true, Some(owner_name), true, InterfaceMode::Ordinary)
}

#[derive(Clone, Copy)]
enum InterfaceMode<'a> {
    Ordinary,
    V1(&'a crate::type_interfaces::TypeGraph),
    Resolved(
        &'a crate::type_interfaces::TypeGraph,
        &'a crate::type_interfaces::versioned::InterfaceGraph,
        Option<&'a HashSet<(u32, u32)>>,
        Option<
            &'a std::collections::BTreeMap<
                crate::type_interfaces::OwnerRef,
                crate::type_interfaces::versioned::CallableRef,
            >,
        >,
    ),
    Producer,
    ProducerFrozen,
}

impl<'a> InterfaceMode<'a> {
    fn graph(self) -> Option<&'a crate::type_interfaces::TypeGraph> {
        match self {
            Self::V1(graph) | Self::Resolved(graph, ..) => Some(graph),
            Self::Ordinary | Self::Producer | Self::ProducerFrozen => None,
        }
    }
}

fn analyze_inner(
    forms: Vec<SurfaceForm>,
    strict_source: bool,
    frozen_outer_owner: Option<&str>,
    allow_frozen_outer_export: bool,
    mode: InterfaceMode<'_>,
) -> Result<AnalyzedUnit, AnalysisFailure> {
    let graph = mode.graph();
    let mut collected = collect_analysis_inputs_with_graph(
        &forms,
        strict_source,
        frozen_outer_owner,
        allow_frozen_outer_export,
        mode,
    );
    let (observations, profile_diagnostics) = frozen_outer_owner
        .and_then(|owner_name| {
            forms.iter().enumerate().find_map(|(ordinal, _)| {
                let declaration = collected
                    .local_types
                    .declaration_at_forms(&forms, ordinal)?;
                if declaration.name != owner_name
                    || !collected.local_types.is_frozen_outer_at(ordinal)
                {
                    return None;
                }
                let owner = collected.local_types.owner_at(ordinal)?;
                Some(match_subject::observe_forms_with_frozen_owner(
                    &forms, &collected, &owner, owner_name,
                ))
            })
        })
        .unwrap_or_else(|| match_subject::observe_forms_with_frozen_locals(&forms, &collected));
    collected.diagnostics.extend(profile_diagnostics);
    let mut fp_calls = Default::default();
    if strict_source {
        let (diagnostics, calls) = parametric_construction::check(
            &forms,
            &collected,
            &observations,
            match mode {
                InterfaceMode::Resolved(_, graph, ..) => Some(graph),
                _ => None,
            },
            match mode {
                InterfaceMode::Resolved(_, _, refs, _) => refs,
                _ => None,
            },
            match mode {
                InterfaceMode::Resolved(_, _, _, operations) => operations,
                _ => None,
            },
            matches!(mode, InterfaceMode::Resolved(_, _, None, None)),
        );
        collected.diagnostics.extend(diagnostics);
        fp_calls = calls;
    }
    let mut match_observations = observations.into_iter().peekable();

    // Phase 2: Checks + scope tracking
    for (source_ordinal, form) in forms.iter().enumerate() {
        let mut proved_direct_root = false;
        while match_observations
            .peek()
            .is_some_and(|observation| observation.root_ordinal == source_ordinal)
        {
            let Some(mut observation) = match_observations.next() else {
                break;
            };
            if matches!(
                observation.proof,
                match_subject::SubjectProof::Proven { .. }
            ) {
                proved_direct_root |= observation.path.is_empty();
                collected
                    .diagnostics
                    .append(&mut observation.pending_diagnostics);
            }
            if let Some(diagnostic) = observation.explicit_any_diagnostic.take() {
                collected.diagnostics.push(diagnostic);
            }
        }
        if !proved_direct_root {
            if graph.is_some() && matches!(form, SurfaceForm::Match { .. }) {
                collected
                    .diagnostics
                    .extend(match_check::check_interface_match(
                        form,
                        &collected.registry,
                        &collected.local_types,
                        &collected.lexical_owners,
                        &forms,
                    ));
            } else if matches!(form, SurfaceForm::Match { .. }) {
                collected
                    .diagnostics
                    .extend(match_check::check_match_with_local_types(
                        form,
                        &collected.registry,
                        &collected.local_types,
                        &collected.lexical_owners,
                        &forms,
                    ));
            } else {
                collected.diagnostics.extend(form.check(
                    &collected.registry,
                    &collected.local_types,
                    &forms,
                ));
            }
        }
        form.track_scope(&mut collected.scope);
    }

    for name in exported_runtime_names(&forms) {
        collected.scope.mark_exported(&name);
    }

    collected
        .diagnostics
        .extend(collected.scope.collect_diagnostics());

    if collected
        .diagnostics
        .iter()
        .any(|d| d.severity == Severity::Error)
    {
        return Err(AnalysisFailure {
            diagnostics: collected.diagnostics,
        });
    }

    let public_type_names = (0..forms.len())
        .filter(|ordinal| collected.local_types.is_active_at(*ordinal))
        .filter_map(|ordinal| {
            let declaration = collected
                .local_types
                .declaration_at_forms(&forms, ordinal)?;
            Some((
                declaration.name.to_string(),
                crate::codegen::names::to_js_identifier(declaration.name),
            ))
        })
        .collect();

    Ok(AnalyzedUnit {
        fp_calls,
        forms,
        type_registry: collected.registry,
        local_types: collected.local_types,
        public_type_names,
        lexical_owners: collected.lexical_owners.finish(),
        diagnostics: collected.diagnostics,
        producer_unit: matches!(
            mode,
            InterfaceMode::Producer | InterfaceMode::ProducerFrozen
        ),
    })
}

struct CollectedAnalysisInputs {
    registry: TypeRegistry,
    scope: ScopeTracker,
    diagnostics: Vec<Diagnostic>,
    local_types: LocalTypes,
    lexical_owners: LexicalOwners,
}

#[cfg(test)]
fn collect_analysis_inputs(
    forms: &[SurfaceForm],
    strict_source: bool,
    frozen_outer_owner: Option<&str>,
    allow_frozen_outer_export: bool,
) -> CollectedAnalysisInputs {
    collect_analysis_inputs_with_graph(
        forms,
        strict_source,
        frozen_outer_owner,
        allow_frozen_outer_export,
        InterfaceMode::Ordinary,
    )
}

fn collect_analysis_inputs_with_graph(
    forms: &[SurfaceForm],
    strict_source: bool,
    frozen_outer_owner: Option<&str>,
    allow_frozen_outer_export: bool,
    mode: InterfaceMode<'_>,
) -> CollectedAnalysisInputs {
    let graph = mode.graph();
    let mut scope = ScopeTracker::new();
    let mut diagnostics = Vec::new();
    let mut local_types = LocalTypes::default();
    let mut forward_owners = std::collections::HashMap::new();

    // Collect exact local identities before building the compatibility
    // registry. Strict Source owner selection consumes those identities in
    // the existing lexical walk; it does not parse member spellings again.
    for (source_ordinal, form) in forms.iter().enumerate() {
        if let Some(declaration) = local_types::direct_type(form) {
            match local_types.register(declaration, source_ordinal) {
                Ok(()) => {
                    if let Some(owner) = local_types.owner_at(source_ordinal) {
                        forward_owners.insert(declaration.name.to_string(), owner);
                    }
                }
                Err(mut type_diagnostics) => {
                    if !declaration.parameters.is_empty() {
                        for diagnostic in &mut type_diagnostics {
                            if diagnostic.message.contains("normalized type owner")
                                || diagnostic.message.contains("normalized case key")
                            {
                                diagnostic.message =
                                    format!("parametric type owner: {}", diagnostic.message);
                            }
                        }
                    }
                    diagnostics.append(&mut type_diagnostics);
                }
            }
        }
    }

    if let Some(graph) = graph {
        diagnostics.extend(local_types.install_graph(graph, forms));
        diagnostics.extend(local_types.install_imports(graph, forms));
    }
    if !matches!(mode, InterfaceMode::Ordinary) {
        for ordinal in 0..forms.len() {
            if let Some(owner) = local_types.owner_at(ordinal) {
                local_types.activate_private_owner(&owner, forms);
            }
        }
        for imported in local_types.imported() {
            forward_owners.insert(imported.local.clone(), imported.owner.clone());
        }
    }
    if strict_source {
        diagnostics.extend(local_types::resolve_generic_types(
            forms,
            &mut local_types,
            matches!(
                mode,
                InterfaceMode::Producer | InterfaceMode::ProducerFrozen
            ),
        ));
    }
    if let InterfaceMode::Resolved(_, graph, ..) = mode {
        diagnostics.extend(local_types.install_resolved_generics(graph));
    }

    let mut lexical_owners = LexicalOwners::new(forward_owners.clone(), strict_source);
    lexical_owners.set_import_owners(
        local_types
            .imported()
            .iter()
            .map(|binding| (binding.local.clone(), binding.owner.clone()))
            .collect(),
    );
    for (source_ordinal, form) in forms.iter().enumerate() {
        lexical_owners.observe_form(forms, source_ordinal, form, &local_types);
    }
    diagnostics.extend(lexical_owners.take_nested_function_diagnostics());
    diagnostics.extend(lexical_owners.take_nested_declaration_diagnostics());
    if strict_source {
        diagnostics.extend(lexical_owners.validate_qualified_calls(&local_types, forms));
        diagnostics.extend(lexical_owners.validate_qualified_patterns(&local_types, forms));
        lexical_owners.activate_qualified_private_owners(&mut local_types, forms);
        diagnostics.extend(private_case_export_diagnostics(
            forms,
            &local_types,
            &lexical_owners,
        ));
    }
    if matches!(mode, InterfaceMode::ProducerFrozen)
        || (frozen_outer_owner.is_none()
            && matches!(mode, InterfaceMode::Ordinary | InterfaceMode::Resolved(..)))
    {
        local_types.freeze_local_cases();
    }
    diagnostics.extend(resolve_public_type_exports(
        forms,
        strict_source,
        &mut local_types,
        &lexical_owners,
        frozen_outer_owner.filter(|_| allow_frozen_outer_export),
    ));
    if let Some(graph) = graph {
        if !matches!(mode, InterfaceMode::Resolved(..)) {
            diagnostics.extend(validate_interface_source(
                graph,
                forms,
                &local_types,
                &lexical_owners,
            ));
        }
        let mut checked = HashSet::new();
        let mut missing_guards = Vec::new();
        for (_, owner) in lexical_owners.annotation_owners() {
            if checked.insert(owner.clone())
                && let Some(field_owner) = local_types.inaccessible_guard_field(owner, forms)
            {
                let name = local_types.owner_name(owner, forms).unwrap_or("?");
                missing_guards.push(format!("typeInterfaces: full guard for '{name}' requires the token for '{field_owner}'; import that owner or check inside the producer"));
            }
        }
        missing_guards.sort();
        diagnostics.extend(missing_guards.into_iter().map(|message| Diagnostic {
            severity: Severity::Error,
            message,
            span: Span::default(),
            suggestion: None,
        }));
    }
    if let Some(owner_name) = frozen_outer_owner {
        diagnostics.extend(select_frozen_outer_owner(
            forms,
            owner_name,
            &mut local_types,
            &lexical_owners,
            allow_frozen_outer_export,
            matches!(
                mode,
                InterfaceMode::Producer | InterfaceMode::ProducerFrozen
            ),
        ));
    }

    // Preserve full owner metadata for activated declarations while omitting
    // their legacy flat constructor projection. All other lanes continue to
    // use the existing registry and scope rules.
    let mut registry = TypeRegistry::default();
    prelude::register_prelude_types(&mut registry);
    for (source_ordinal, form) in forms.iter().enumerate() {
        let Some(declaration) = local_types::direct_type(form) else {
            continue;
        };
        let Some(type_def) = local_types.type_def_at(forms, source_ordinal) else {
            continue;
        };
        if local_types.is_active_at(source_ordinal) || !declaration.parameters.is_empty() {
            if let Some(diagnostic) = crate::binding::validate_reserved_binding(
                declaration.name,
                BindingKind::Bind,
                declaration.name_span,
            ) {
                diagnostics.push(diagnostic);
            }
            if local_types.is_active_at(source_ordinal) {
                for constructor in declaration.constructors {
                    let mut field_keys = std::collections::HashSet::new();
                    for field in &constructor.fields {
                        let field_key = crate::codegen::names::to_js_identifier(&field.name);
                        let message = if field_key == "tag" {
                            Some(format!(
                                "type '{}' case '{}' reserves field name 'tag'",
                                declaration.name, constructor.name
                            ))
                        } else if !field_keys.insert(field_key) {
                            Some(format!(
                                "type '{}' case '{}' has duplicate or normalized-colliding field '{}'",
                                declaration.name, constructor.name, field.name
                            ))
                        } else {
                            None
                        };
                        if let Some(message) = message {
                            diagnostics.push(Diagnostic {
                                severity: Severity::Error,
                                message,
                                span: field.name_span,
                                suggestion: None,
                            });
                        }
                    }
                }
            }
            registry.register_type_without_case_bindings(type_def);
        } else {
            let cases = local_types.cases_at(source_ordinal);
            if let Err(diagnostic) = registry.register_type_with_local_cases(type_def, cases) {
                diagnostics.push(diagnostic);
            }
            if declaration.parameters.is_empty() {
                for constructor in declaration.constructors {
                    scope.introduce(&constructor.name, constructor.name_span, false, true);
                }
            }
        }
        if !declaration.inline_export {
            if local_types.is_generic_at(source_ordinal) {
                // Generic owners are static metadata, not source bindings.
            } else if local_types.is_active_at(source_ordinal) {
                scope.introduce_runtime_namespace(declaration.name, declaration.name_span);
            } else {
                scope.introduce(declaration.name, declaration.name_span, false, false);
            }
        }
    }

    CollectedAnalysisInputs {
        registry,
        scope,
        diagnostics,
        local_types,
        lexical_owners,
    }
}

fn validate_interface_source(
    graph: &crate::type_interfaces::TypeGraph,
    forms: &[SurfaceForm],
    local: &LocalTypes,
    lexical: &LexicalOwners,
) -> Vec<Diagnostic> {
    use crate::ast::sexpr::SExpr;
    use crate::type_interfaces::{FieldType, Visibility};
    use std::collections::BTreeSet;
    let Some(module) = graph.module(graph.current_module_id()) else {
        return Vec::new();
    };
    let mut diagnostics = Vec::new();
    let mut error = |message: String, span: Span| {
        diagnostics.push(Diagnostic {
            severity: Severity::Error,
            message: format!("typeInterfaces: {message}"),
            span,
            suggestion: None,
        })
    };
    let mut imports = BTreeSet::new();
    for form in forms {
        let SurfaceForm::KernelPassthrough { raw, .. } = form else {
            continue;
        };
        let Some(parts) = raw.as_list() else { continue };
        match parts.first().and_then(SExpr::as_form_head) {
            Some("import") => match parts.get(1) {
                Some(SExpr::String { value, .. }) => {
                    imports.insert(value.as_str());
                }
                _ => error(
                    "static import requires a literal module specifier".into(),
                    raw.span(),
                ),
            },
            // Reexports request a module just as imports do. Ordinary value
            // names and aliases still create an edge even without ADT exports.
            Some("export") => {
                if let Some(SExpr::String { value, .. }) = parts.get(1) {
                    imports.insert(value.as_str());
                }
            }
            _ => {}
        }
    }
    let declared_imports = module
        .imports
        .iter()
        .map(|i| i.specifier.as_str())
        .collect::<BTreeSet<_>>();
    if imports != declared_imports {
        error(
            "current module imports and reexports do not match source specifiers".into(),
            Span::default(),
        );
    }
    let source_declarations = (0..forms.len())
        .filter_map(|ordinal| {
            local
                .declaration_at_forms(forms, ordinal)
                .map(|decl| (ordinal, decl))
        })
        .collect::<Vec<_>>();
    if source_declarations.len() != module.type_definitions.len() {
        error(
            "current module type definitions do not match source declarations".into(),
            Span::default(),
        );
    }
    for definition in &module.type_definitions {
        let Some((ordinal, decl)) = source_declarations
            .iter()
            .find(|(_, decl)| decl.name == definition.name)
        else {
            continue;
        };
        if !decl.parameters.is_empty() {
            error(
                format!("v1 owner {:?} cannot have type parameters", definition.name),
                decl.name_span,
            );
        }
        if decl.constructors.len() != definition.cases.len() {
            error(
                format!("case set for {:?} does not match source", definition.name),
                decl.name_span,
            );
            continue;
        }
        for (case_index, (source, case)) in
            decl.constructors.iter().zip(&definition.cases).enumerate()
        {
            if source.name != case.name || source.fields.len() != case.fields.len() {
                error(
                    format!("case {:?} does not match source", case.name),
                    source.name_span,
                );
                continue;
            }
            for (field_index, (source, field)) in source.fields.iter().zip(&case.fields).enumerate()
            {
                let matches_type = match &field.ty {
                    FieldType::Builtin { keyword } => {
                        source.type_ann.name == *keyword && BuiltinDtsType::parse(keyword).is_some()
                    }
                    FieldType::Adt { owner_ref } => lexical
                        .field_owner(FieldLocator {
                            source_ordinal: *ordinal,
                            constructor_index: case_index,
                            field_index,
                        })
                        .is_some_and(|owner| Some(owner) == local.graph_owner(owner_ref).as_ref()),
                };
                if source.name != field.name || !matches_type {
                    error(
                        format!(
                            "field {:?} of {:?} does not match source",
                            field.name, case.name
                        ),
                        source.name_span,
                    );
                }
            }
        }
    }
    let mut source_exports = BTreeSet::new();
    for (ordinal, decl) in &source_declarations {
        if local.is_public_export_at(*ordinal) {
            source_exports.insert(decl.name.to_owned());
        }
    }
    for form in forms {
        if let SurfaceForm::Exports { names, .. } = form {
            for name in names.iter().filter_map(SExpr::as_atom) {
                if local.imported().iter().any(|i| i.local == name) {
                    source_exports.insert(name.to_owned());
                }
            }
        }
    }
    let graph_exports = module
        .exports
        .iter()
        .map(|e| e.name.clone())
        .collect::<BTreeSet<_>>();
    if source_exports != graph_exports {
        error(
            "current module ADT exports do not match source".into(),
            Span::default(),
        );
    }
    for export in &module.exports {
        let expected = local.graph_owner(&export.owner_ref);
        let actual = local
            .imported()
            .iter()
            .find(|i| i.local == export.name)
            .map(|i| i.owner.clone())
            .or_else(|| {
                source_declarations
                    .iter()
                    .find(|(_, d)| d.name == export.name)
                    .and_then(|(ordinal, _)| local.owner_at(*ordinal))
            })
            .or_else(|| {
                lexical
                    .root_binding(&export.name)
                    .and_then(|(_, _, owner)| owner.cloned())
            });
        if expected.is_none() || expected != actual {
            error(
                format!("export {:?} does not name its source owner", export.name),
                Span::default(),
            );
        }
        if export.owner_ref.module_id == module.module_id
            && let Some(definition) = graph.definition(&export.owner_ref)
        {
            let name = crate::codegen::names::to_js_identifier(&definition.name);
            if definition.visibility != Visibility::Public
                || export.namespace_export != name
                || export.owner_token_export != format!("__lykn_adt_v1_owner_{name}")
                || definition.cases.iter().any(|case| {
                    export.case_exports.get(&case.name)
                        != Some(&format!(
                            "__lykn_adt_v1_case_{name}_{}",
                            crate::codegen::names::to_js_identifier(&case.name)
                        ))
                })
            {
                error(
                    format!(
                        "export {:?} does not match generated source ABI names",
                        export.name
                    ),
                    Span::default(),
                );
            }
        }
    }
    for definition in &module.type_definitions {
        let exported = module
            .exports
            .iter()
            .any(|e| e.owner_ref == definition.owner_ref);
        if exported != (definition.visibility == Visibility::Public) {
            error(
                format!(
                    "visibility of {:?} does not match source exports",
                    definition.name
                ),
                Span::default(),
            );
        }
    }
    diagnostics
}

fn select_frozen_outer_owner(
    forms: &[SurfaceForm],
    owner_name: &str,
    local_types: &mut LocalTypes,
    lexical_owners: &LexicalOwners,
    allow_public_export: bool,
    producer: bool,
) -> Vec<Diagnostic> {
    let candidates = forms
        .iter()
        .enumerate()
        .filter_map(|(ordinal, _)| {
            let declaration = local_types.declaration_at_forms(forms, ordinal)?;
            (declaration.name == owner_name).then(|| {
                (
                    ordinal,
                    (declaration.inline_export, declaration.name_span),
                    local_types.owner_at(ordinal),
                )
            })
        })
        .collect::<Vec<_>>();
    let fallback_span = candidates
        .first()
        .map_or_else(Span::default, |(_, declaration, _)| declaration.1);
    let error = |message: String, span| Diagnostic {
        severity: Severity::Error,
        message,
        span,
        suggestion: None,
    };
    let [(ordinal, declaration, Some(owner))] = candidates.as_slice() else {
        return vec![error(
            if candidates.is_empty() {
                format!(
                    "frozen-outer-v2 owner `{owner_name}` is not a direct local type declaration"
                )
            } else {
                format!("frozen-outer-v2 owner `{owner_name}` is ambiguous")
            },
            fallback_span,
        )];
    };
    if declaration.0 || (local_types.is_public_export_at(*ordinal) && !allow_public_export) {
        return vec![error(
            format!(
                "frozen-outer-v2 owner `{owner_name}` cannot be publicly exported on this route"
            ),
            declaration.1,
        )];
    }
    let requests_generic_type_export = forms.iter().any(|form| {
        let SurfaceForm::Exports { type_names, .. } = form else {
            return false;
        };
        type_names
            .iter()
            .any(|name| name.as_atom() == Some(owner_name))
    });
    if !producer && local_types.is_generic_at(*ordinal) && requests_generic_type_export {
        return vec![error(
            format!(
                "frozen-outer-v2 generic owner `{owner_name}` cannot be publicly exported on this route"
            ),
            declaration.1,
        )];
    }
    let escapes_through_export = forms.iter().any(|form| {
        let SurfaceForm::Exports { names, .. } = form else {
            return false;
        };
        names.iter().any(|exported| {
            let Some(name) = exported.as_atom() else {
                return false;
            };
            name == owner_name && lexical_owners.root_binding(name).is_none()
                || lexical_owners
                    .root_binding(name)
                    .and_then(|(_, _, alias_owner)| alias_owner)
                    .is_some_and(|alias_owner| alias_owner == owner)
        })
    });
    if escapes_through_export {
        return vec![error(
            format!(
                "frozen-outer-v2 owner `{owner_name}` cannot escape through a public value export"
            ),
            declaration.1,
        )];
    }
    if !local_types.activate_frozen_outer_owner(owner, forms) {
        return vec![error(
            format!(
                "frozen-outer-v2 owner `{owner_name}` could not be selected as a private local type"
            ),
            declaration.1,
        )];
    }
    Vec::new()
}

fn resolve_public_type_exports(
    forms: &[SurfaceForm],
    strict_source: bool,
    local_types: &mut LocalTypes,
    lexical_owners: &LexicalOwners,
    frozen_outer_v2_owner: Option<&str>,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut requested = std::collections::HashSet::new();
    let mut selected = Vec::<(String, usize)>::new();
    let mut selected_spans = std::collections::HashMap::<String, Span>::new();
    for form in forms {
        let SurfaceForm::Exports { type_names, .. } = form else {
            continue;
        };
        for requested_name in type_names {
            let Some(name) = requested_name.as_atom() else {
                continue;
            };
            if !strict_source {
                diagnostics.push(Diagnostic {
                    severity: Severity::Error,
                    message: "declared-type exports are supported only in top-level strict Source"
                        .to_string(),
                    span: requested_name.span(),
                    suggestion: None,
                });
                continue;
            }
            if !requested.insert(name.to_string()) {
                diagnostics.push(Diagnostic {
                    severity: Severity::Error,
                    message: format!("type owner '{name}' is requested for export more than once"),
                    span: requested_name.span(),
                    suggestion: None,
                });
                continue;
            }
            let owner = forms.iter().enumerate().find_map(|(ordinal, _)| {
                let declaration = local_types.declaration_at_forms(forms, ordinal)?;
                (declaration.name == name)
                    .then(|| local_types.owner_at(ordinal))
                    .flatten()
            });
            let Some(owner) = owner else {
                diagnostics.push(Diagnostic {
                    severity: Severity::Error,
                    message: format!(
                        "type export '{name}' must name an exact top-level local type declaration"
                    ),
                    span: requested_name.span(),
                    suggestion: None,
                });
                continue;
            };
            let Some(ordinal) = local_types.owner_source_ordinal(&owner) else {
                continue;
            };
            if local_types.owner_is_inline_export(&owner, forms) {
                diagnostics.push(Diagnostic {
                    severity: Severity::Error,
                    message: format!(
                        "type export '{name}' cannot be combined with its inline type export"
                    ),
                    span: requested_name.span(),
                    suggestion: None,
                });
                continue;
            }
            local_types.mark_public_export(&owner);
            selected.push((name.to_string(), ordinal));
            selected_spans.insert(name.to_string(), requested_name.span());
        }
    }

    let mut abi_names = std::collections::HashMap::<String, Span>::new();
    for (owner_name, ordinal) in &selected {
        let owner_key = crate::codegen::names::to_js_identifier(owner_name);
        let Some(span) = selected_spans.get(owner_name).copied() else {
            continue;
        };
        let version = if local_types.is_frozen_outer_at(*ordinal)
            || frozen_outer_v2_owner == Some(owner_name.as_str())
        {
            "v2"
        } else {
            "v1"
        };
        let mut names = vec![
            owner_key.clone(),
            format!("__lykn_adt_{version}_owner_{owner_key}"),
        ];
        if let Some(declaration) = local_types.declaration_at_forms(forms, *ordinal) {
            names.extend(declaration.constructors.iter().map(|case| {
                format!(
                    "__lykn_adt_{version}_case_{owner_key}_{}",
                    crate::codegen::names::to_js_identifier(&case.name)
                )
            }));
        }
        for emitted_name in names {
            let physical_name = crate::codegen::names::emitted_identifier_key(&emitted_name);
            if let Some(previous) = abi_names.insert(physical_name.clone(), span) {
                diagnostics.push(Diagnostic {
                    severity: Severity::Error,
                    message: format!(
                        "public type export produces duplicate physical binding '{physical_name}'"
                    ),
                    span,
                    suggestion: Some(format!("the conflicting export request is at {previous}")),
                });
            }
            if let Some((source_name, source_span)) =
                lexical_owners
                    .root_binding_names()
                    .find(|(source_name, _)| {
                        crate::codegen::names::emitted_identifier_key(
                            &crate::codegen::names::to_js_identifier(source_name),
                        ) == physical_name
                    })
            {
                diagnostics.push(Diagnostic {
                    severity: Severity::Error,
                    message: format!("public type export ABI binding '{physical_name}' collides with source binding '{source_name}'"),
                    span: source_span,
                    suggestion: Some("rename the source binding or type owner".to_string()),
                });
            }
            for form in forms {
                let SurfaceForm::Exports {
                    names: bare_names, ..
                } = form
                else {
                    continue;
                };
                if let Some(exported) = bare_names.iter().find(|exported| {
                    exported.as_atom().is_some_and(|name| {
                        crate::codegen::names::emitted_identifier_key(
                            &crate::codegen::names::to_js_identifier(name),
                        ) == physical_name
                    })
                }) {
                    diagnostics.push(Diagnostic {
                        severity: Severity::Error,
                        message: format!("bare export '{}' collides with public type export ABI binding '{physical_name}'", exported.as_atom().unwrap_or_default()),
                        span: exported.span(),
                        suggestion: None,
                    });
                }
            }
        }
    }

    for form in forms {
        let SurfaceForm::Exports { names, .. } = form else {
            continue;
        };
        for exported in names {
            let Some(export_name) = exported.as_atom() else {
                continue;
            };
            // Existing root bindings retain precedence, including an
            // independent ordinary binding or a surviving dormant case.
            if lexical_owners.root_binding(export_name).is_some()
                || local_types.has_inactive_case_provider(export_name, forms)
            {
                continue;
            }
            for (owner_name, ordinal) in &selected {
                let Some(declaration) = local_types.declaration_at_forms(forms, *ordinal) else {
                    continue;
                };
                if declaration
                    .constructors
                    .iter()
                    .any(|case| case.name == export_name)
                {
                    diagnostics.push(Diagnostic {
                        severity: Severity::Error,
                        message: format!("legacy case export '{export_name}' cannot be combined with public type export '{owner_name}'"),
                        span: exported.span(),
                        suggestion: None,
                    });
                    break;
                }
            }
        }
    }
    diagnostics
}

/// Reject a named legacy case export only when strict qualified use removes
/// its last source binding. Export resolution uses exact source spellings;
/// JavaScript-name normalization remains a separate emission concern.
fn private_case_export_diagnostics(
    forms: &[SurfaceForm],
    local_types: &LocalTypes,
    lexical_owners: &LexicalOwners,
) -> Vec<Diagnostic> {
    let mut case_exports = std::collections::HashMap::<String, (Option<String>, bool)>::new();
    let mut active_namespaces = std::collections::HashSet::new();
    for source_ordinal in 0..forms.len() {
        let Some(declaration) = local_types.declaration_at_forms(forms, source_ordinal) else {
            continue;
        };
        let Some(cases) = local_types.cases_at(source_ordinal) else {
            continue;
        };
        let active = local_types.is_active_at(source_ordinal);
        if active {
            active_namespaces.insert(declaration.name.to_owned());
        }
        for case in cases {
            let Some(case_name) = local_types.case_name(case, forms) else {
                continue;
            };
            let fact = case_exports.entry(case_name.to_owned()).or_default();
            if active {
                fact.0.get_or_insert_with(|| declaration.name.to_owned());
            } else {
                fact.1 = true;
            }
        }
    }

    let mut diagnostics = Vec::new();

    for form in forms {
        let SurfaceForm::Exports { names, .. } = form else {
            continue;
        };
        for exported in names {
            let Some(export_name) = exported.as_atom() else {
                continue;
            };
            if lexical_owners.root_binding(export_name).is_some() {
                continue;
            }
            if active_namespaces.contains(export_name) {
                continue;
            }

            if let Some((Some(owner), false)) = case_exports.get(export_name) {
                diagnostics.push(Diagnostic {
                    severity: Severity::Error,
                    message: format!("legacy case export '{export_name}' cannot be emitted for active ADT '{owner}'"),
                    span: exported.span(),
                    suggestion: None,
                });
            }
        }
    }

    diagnostics
}

// ---------------------------------------------------------------------------
// Analyze trait — per-form analysis dispatch (DD-20)
// ---------------------------------------------------------------------------

/// Trait for static analysis of surface forms.
///
/// Each phase of analysis is a separate method with a default no-op
/// implementation. Forms that participate in a phase override the
/// relevant method.
trait Analyze {
    /// Phase 2: Run semantic checks (exhaustiveness, overlap, etc.).
    fn check(
        &self,
        _registry: &TypeRegistry,
        _local_types: &LocalTypes,
        _forms: &[SurfaceForm],
    ) -> Vec<Diagnostic> {
        vec![]
    }

    /// Phase 2: Track scope introductions and references.
    fn track_scope(&self, _scope: &mut ScopeTracker) {}
}

impl Analyze for SurfaceForm {
    fn check(
        &self,
        registry: &TypeRegistry,
        _local_types: &LocalTypes,
        _forms: &[SurfaceForm],
    ) -> Vec<Diagnostic> {
        match self {
            SurfaceForm::Func { clauses, .. } if clauses.len() > 1 => {
                func_check::check_func_overlap(self, registry)
            }
            SurfaceForm::Bind {
                name,
                type_ann: Some(ann),
                value,
                span,
            } => check_bind_literal_type(name, ann, value, *span),
            SurfaceForm::BindGroup { bindings, .. } => bindings
                .iter()
                .filter_map(|binding| {
                    binding.type_ann.as_ref().map(|ann| {
                        check_bind_literal_type(&binding.name, ann, &binding.value, binding.span)
                    })
                })
                .flatten()
                .collect(),
            SurfaceForm::Let { bindings, .. } => bindings
                .iter()
                .filter_map(|binding| {
                    binding.type_ann.as_ref().map(|ann| {
                        check_bind_literal_type(&binding.name, ann, &binding.value, binding.span)
                    })
                })
                .flatten()
                .collect(),
            _ => vec![],
        }
    }

    fn track_scope(&self, scope: &mut ScopeTracker) {
        match self {
            SurfaceForm::Bind {
                name, value, span, ..
            } => {
                // Walk the value expression first so references to earlier
                // bindings are recorded before we introduce this one.
                track_references_in_expr(value, scope);
                if let Some(atom) = name.as_atom().filter(|name| *name != "_") {
                    scope.introduce(atom, *span, false, false);
                }
            }
            SurfaceForm::BindGroup { bindings, .. } => {
                for binding in bindings {
                    track_references_in_expr(&binding.value, scope);
                    for site in binding_names_in_pattern(&binding.name, BindingKind::Bind) {
                        scope.introduce(&site.name, site.span, false, false);
                    }
                }
            }
            SurfaceForm::Let { bindings, body, .. } => {
                scope.enter_scope();
                for binding in bindings {
                    track_references_in_expr(&binding.value, scope);
                    for site in binding_names_in_pattern(&binding.name, BindingKind::Bind) {
                        scope.introduce(&site.name, site.span, false, false);
                    }
                }
                track_existing_body(body, scope);
                scope.exit_scope();
            }
            SurfaceForm::Exports { names, .. } => {
                for name in names {
                    if let Some(atom) = name.as_atom() {
                        scope.reference(atom, name.span());
                    }
                }
            }
            SurfaceForm::Func {
                name,
                name_span,
                clauses,
                ..
            } => {
                scope.introduce(name, *name_span, false, false);
                for clause in clauses {
                    scope.enter_scope();
                    for param in &clause.args {
                        for tp in param.typed_params() {
                            if tp.name != "_" {
                                scope.introduce(&tp.name, tp.name_span, false, false);
                            }
                        }
                    }
                    // Walk the body so references to params (and outer
                    // bindings) are recorded inside this scope.
                    track_existing_body(&clause.body, scope);
                    if let Some(pre) = &clause.pre {
                        track_references_in_expr(pre, scope);
                    }
                    if let Some(post) = &clause.post {
                        track_references_in_expr(post, scope);
                    }
                    scope.exit_scope();
                }
            }
            SurfaceForm::Match {
                target, clauses, ..
            } => {
                track_references_in_expr(target, scope);
                for clause in clauses {
                    scope.enter_scope();
                    introduce_pattern_bindings(&clause.pattern, scope);
                    if let Some(guard) = &clause.guard {
                        track_references_in_expr(guard, scope);
                    }
                    track_existing_body(&clause.body, scope);
                    scope.exit_scope();
                }
            }
            SurfaceForm::Cond { clauses, .. } => {
                for clause in clauses {
                    if let Some(test) = &clause.test {
                        track_references_in_expr(test, scope);
                    }
                    track_references_in_expr(&clause.result, scope);
                }
            }
            SurfaceForm::Genfunc {
                name,
                name_span,
                clauses,
                ..
            } => {
                scope.introduce(name, *name_span, false, false);
                for clause in clauses {
                    scope.enter_scope();
                    for param in &clause.args {
                        for tp in param.typed_params() {
                            if tp.name != "_" {
                                scope.introduce(&tp.name, tp.name_span, false, false);
                            }
                        }
                    }
                    track_existing_body(&clause.body, scope);
                    if let Some(pre) = &clause.pre {
                        track_references_in_expr(pre, scope);
                    }
                    if let Some(post) = &clause.post {
                        track_references_in_expr(post, scope);
                    }
                    scope.exit_scope();
                }
            }
            SurfaceForm::Genfn { params, body, .. } => {
                scope.enter_scope();
                for param in params {
                    for tp in param.typed_params() {
                        if tp.name != "_" {
                            scope.introduce(&tp.name, tp.name_span, false, false);
                        }
                    }
                }
                track_existing_body(body, scope);
                scope.exit_scope();
            }
            SurfaceForm::Fn { params, body, .. } | SurfaceForm::Lambda { params, body, .. } => {
                scope.enter_scope();
                for param in params {
                    for tp in param.typed_params() {
                        if tp.name != "_" {
                            scope.introduce(&tp.name, tp.name_span, false, false);
                        }
                    }
                }
                track_existing_body(body, scope);
                scope.exit_scope();
            }
            SurfaceForm::FunctionCall { head, args, .. } => {
                track_call_head(head, args, scope, track_references_in_expr);
                for arg in args {
                    track_references_in_expr(arg, scope);
                }
            }
            SurfaceForm::KernelPassthrough { raw, .. } => {
                if contains_read_loop(raw) {
                    track_scoped_reads(raw, scope);
                    return;
                }
                // Standalone values and computed access have read operands. Other
                // kernel forms contain binding and structural positions.
                match raw {
                    SExpr::Atom { .. } => track_references_in_expr(raw, scope),
                    SExpr::List { values, .. }
                        if values.first().and_then(SExpr::as_form_head) == Some("get") =>
                    {
                        for operand in &values[1..] {
                            track_references_in_expr(operand, scope);
                        }
                    }
                    _ => {}
                }
            }
            SurfaceForm::Async { inner, .. } => track_async_loop_scopes(inner, scope),
            SurfaceForm::IfLet {
                expr,
                pattern,
                then_body,
                else_body,
                ..
            } => {
                track_references_in_expr(expr, scope);
                scope.enter_scope();
                introduce_pattern_bindings(pattern, scope);
                track_references_in_expr(then_body, scope);
                scope.exit_scope();
                if let Some(eb) = else_body {
                    track_references_in_expr(eb, scope);
                }
            }
            SurfaceForm::WhenLet {
                expr,
                pattern,
                body,
                ..
            } => {
                track_references_in_expr(expr, scope);
                scope.enter_scope();
                introduce_pattern_bindings(pattern, scope);
                for e in body {
                    track_references_in_expr(e, scope);
                }
                scope.exit_scope();
            }
            SurfaceForm::Express { target, .. } => {
                track_references_in_expr(target, scope);
            }
            SurfaceForm::Cell { value, .. } => {
                track_references_in_expr(value, scope);
            }
            SurfaceForm::Swap {
                target,
                func,
                extra_args,
                ..
            } => {
                track_references_in_expr(target, scope);
                track_references_in_expr(func, scope);
                for arg in extra_args {
                    track_references_in_expr(arg, scope);
                }
            }
            SurfaceForm::MultiSwap { clauses, .. } => {
                for (target, func, extra_args) in clauses {
                    track_references_in_expr(target, scope);
                    track_references_in_expr(func, scope);
                    for arg in extra_args {
                        track_references_in_expr(arg, scope);
                    }
                }
            }
            SurfaceForm::MultiSet { clauses, .. } => {
                for (target, value) in clauses {
                    track_references_in_expr(target, scope);
                    track_references_in_expr(value, scope);
                }
            }
            SurfaceForm::Reset { target, value, .. } | SurfaceForm::Set { target, value, .. } => {
                track_references_in_expr(target, scope);
                track_references_in_expr(value, scope);
            }
            SurfaceForm::SetSymbol {
                obj, key, value, ..
            } => {
                track_references_in_expr(obj, scope);
                track_references_in_expr(key, scope);
                track_references_in_expr(value, scope);
            }
            SurfaceForm::ThreadFirst { initial, steps, .. }
            | SurfaceForm::ThreadLast { initial, steps, .. }
            | SurfaceForm::SomeThreadFirst { initial, steps, .. }
            | SurfaceForm::SomeThreadLast { initial, steps, .. } => {
                track_references_in_expr(initial, scope);
                for step in steps {
                    match step {
                        ThreadingStep::Bare(e) => track_references_in_expr(e, scope),
                        ThreadingStep::Call(exprs) => {
                            for e in exprs {
                                track_references_in_expr(e, scope);
                            }
                        }
                    }
                }
            }
            SurfaceForm::Obj { pairs, .. } => {
                for (_, expr) in pairs {
                    track_references_in_expr(expr, scope);
                }
            }
            SurfaceForm::Conj { arr, value, .. } => {
                track_references_in_expr(arr, scope);
                track_references_in_expr(value, scope);
            }
            SurfaceForm::Assoc { obj, pairs, .. } => {
                track_references_in_expr(obj, scope);
                for (_, expr) in pairs {
                    track_references_in_expr(expr, scope);
                }
            }
            SurfaceForm::Dissoc { obj, .. } => {
                track_references_in_expr(obj, scope);
            }
            SurfaceForm::Eq { args, .. }
            | SurfaceForm::And { args, .. }
            | SurfaceForm::Or { args, .. } => {
                for arg in args {
                    track_references_in_expr(arg, scope);
                }
            }
            SurfaceForm::NotEq { left, right, .. } => {
                track_references_in_expr(left, scope);
                track_references_in_expr(right, scope);
            }
            SurfaceForm::Not { operand, .. } => {
                track_references_in_expr(operand, scope);
            }
            SurfaceForm::Class { name, members, .. } => {
                track_references_in_expr(name, scope);
                track_class_member_scopes(members, scope);
            }
            SurfaceForm::ClassExpr { members, .. } => {
                track_class_member_scopes(members, scope);
            }
            // Type, MacroDef, ImportMacros — no user
            // references to track beyond what `collect` already handles.
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Public entry point
// ---------------------------------------------------------------------------

fn exported_runtime_names(forms: &[SurfaceForm]) -> Vec<String> {
    let mut names = Vec::new();
    for form in forms {
        match form {
            SurfaceForm::Exports {
                names: export_names,
                ..
            } => {
                names.extend(
                    export_names
                        .iter()
                        .filter_map(|name| name.as_atom().map(str::to_string)),
                );
            }
            SurfaceForm::Export { inner, .. } => collect_inline_export_names(inner, &mut names),
            _ => {}
        }
    }
    names
}

fn collect_inline_export_names(form: &SurfaceForm, out: &mut Vec<String>) {
    match form {
        SurfaceForm::Bind { name, .. } => {
            if let Some(atom) = name.as_atom() {
                out.push(atom.to_string());
            }
        }
        SurfaceForm::BindGroup { bindings, .. } => {
            for binding in bindings {
                if let Some(atom) = binding.name.as_atom() {
                    out.push(atom.to_string());
                }
            }
        }
        SurfaceForm::Func { name, .. } | SurfaceForm::Genfunc { name, .. } => {
            out.push(name.clone())
        }
        SurfaceForm::Type { constructors, .. } => {
            out.extend(constructors.iter().map(|ctor| ctor.name.clone()));
        }
        SurfaceForm::Class { name, .. } => {
            if let Some(atom) = name.as_atom() {
                out.push(atom.to_string());
            }
        }
        _ => {}
    }
}

/// Check whether a `bind` form's literal value is compatible with its type
/// annotation. Returns a diagnostic error when there is a mismatch.
fn check_bind_literal_type(
    name: &SExpr,
    ann: &TypeAnnotation,
    value: &SExpr,
    span: Span,
) -> Vec<Diagnostic> {
    // :any matches everything
    if ann.name == "any" {
        return vec![];
    }

    let lit_type = match literal_js_type(value) {
        Some(t) => t,
        None => return vec![], // not a literal — nothing to check statically
    };

    // Special case: NaN is typeof "number" in JS, but it should fail :number
    let is_nan = value.as_atom() == Some("NaN");

    let compatible = if is_nan {
        // NaN fails :number (and every other type annotation)
        false
    } else {
        lit_type == ann.name
    };

    if compatible {
        vec![]
    } else {
        let binding_name = name.as_atom().unwrap_or("<expr>");
        vec![Diagnostic {
            severity: Severity::Error,
            message: format!(
                "bind '{}': type annotation :{} is incompatible with {} literal",
                binding_name, ann.name, lit_type,
            ),
            span,
            suggestion: Some(format!(
                "change the type annotation to :{} or use a different value",
                lit_type,
            )),
        }]
    }
}

/// Return the JS type name for literal S-expressions.
///
/// Returns `None` for non-literal expressions (function calls, atoms that
/// aren't boolean/null/NaN, etc.).
fn literal_js_type(expr: &SExpr) -> Option<&'static str> {
    match expr {
        SExpr::Number { .. } => Some("number"),
        SExpr::String { .. } => Some("string"),
        SExpr::Bool { .. } => Some("boolean"),
        SExpr::Null { .. } => Some("null"),
        a @ SExpr::Atom { .. } => match a.as_atom().unwrap() {
            "true" | "false" => Some("boolean"),
            "null" => Some("null"),
            "NaN" => Some("number"),
            _ => None,
        },
        SExpr::List { values, .. } => {
            let head = values.first().and_then(|v| v.as_atom())?;
            match head {
                "array" => Some("array"),
                "obj" | "object" => Some("object"),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Introduce all binding names from a pattern into the current scope.
fn introduce_pattern_bindings(pat: &Pattern, scope: &mut ScopeTracker) {
    match pat {
        Pattern::Binding { name, span } => {
            scope.introduce(name, *span, false, false);
        }
        Pattern::Constructor { bindings, .. } => {
            for b in bindings {
                introduce_pattern_bindings(b, scope);
            }
        }
        Pattern::Obj { pairs, .. } => {
            for (_, p) in pairs {
                introduce_pattern_bindings(p, scope);
            }
        }
        _ => {}
    }
}

/// Track scope for classified class members.
///
/// For each method body, enters a new scope, walks the classified body forms,
/// then exits the scope.
fn track_class_member_scopes(members: &[ClassMemberForm], scope: &mut ScopeTracker) {
    for member in members {
        match member {
            ClassMemberForm::Method { prefix, body, .. } => {
                for expr in prefix {
                    track_references_in_expr(expr, scope);
                }
                scope.enter_scope();
                for expr in body {
                    track_references_in_expr(expr, scope);
                }
                scope.exit_scope();
            }
            ClassMemberForm::Field { prefix, init, .. } => {
                for expr in prefix {
                    track_references_in_expr(expr, scope);
                }
                if let Some(init_expr) = init {
                    track_references_in_expr(init_expr, scope);
                }
            }
            ClassMemberForm::Raw(raw) => {
                track_references_in_expr(raw, scope);
            }
        }
    }
}

/// Track the receiver of a member chain through the same nearest-scope lookup
/// used for a plain name. Property segments are data, never bindings.
fn track_atom_read(atom: &SExpr, scope: &mut ScopeTracker) {
    if let Some((value, span)) = atom.atom_parts() {
        let receiver = value.split_once(':').map_or(value, |(first, _)| first);
        scope.reference(receiver, span);
    }
}

/// The emitter rewrites these unresolved heads as syntax. Bound names and
/// unknown JavaScript member calls remain ordinary calls. The non-atom
/// js:bind fallback also retains its call head.
fn track_call_head(
    head: &SExpr,
    args: &[SExpr],
    scope: &mut ScopeTracker,
    visit: fn(&SExpr, &mut ScopeTracker),
) {
    if head.as_form_head().is_some_and(|name| {
        name.starts_with("kernel:")
            || matches!(name, "js:call" | "js:eval" | "js:eq" | "js:typeof")
            || (name == "js:bind" && args.first().and_then(SExpr::as_atom).is_some())
    }) {
        return;
    }
    visit(head, scope);
}

/// Walk read positions in an expression, treating list heads separately.
fn track_references_in_expr(expr: &SExpr, scope: &mut ScopeTracker) {
    if contains_read_loop(expr) {
        track_scoped_reads(expr, scope);
        return;
    }
    track_legacy_reads(expr, scope);
}

fn track_legacy_reads(expr: &SExpr, scope: &mut ScopeTracker) {
    match expr {
        SExpr::Atom { .. } => track_atom_read(expr, scope),
        SExpr::List { values, .. } => {
            if let Some((head, args)) = values.split_first() {
                track_call_head(head, args, scope, track_legacy_reads);
                for v in args {
                    track_legacy_reads(v, scope);
                }
            }
        }
        SExpr::Cons { car, cdr, .. } => {
            track_legacy_reads(car, scope);
            track_legacy_reads(cdr, scope);
        }
        // Keywords, strings, numbers, bools, null — no references.
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::sexpr::SExpr;
    use crate::ast::surface::{
        BindBinding, Constructor, FuncClause, MatchClause, ParamShape, Pattern, SurfaceForm,
        TypeAnnotation, TypedParam,
    };
    use crate::reader::source_loc::Span;

    fn span() -> Span {
        Span::default()
    }

    pub(super) fn member_diagnostics(source: &str) -> Vec<(String, u32, u32)> {
        let parsed = crate::reader::read(source).expect("source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify(&resolved).expect("source classifies");
        let unit = analyze(forms).expect("source analyzes");
        let mut diagnostics: Vec<_> = unit
            .diagnostics()
            .iter()
            .map(|d| (d.message.clone(), d.span.start.line, d.span.start.column))
            .collect();
        diagnostics.sort();
        diagnostics
    }

    #[test]
    fn member_reads_use_receivers_and_computed_keys_only() {
        for read in [
            "person:name",
            "person:profile:name",
            "(person:describe)",
            "(get person :name)",
            "(get person \"name\")",
            "(kernel:get person :name)",
            "(some-> person (:name))",
        ] {
            let source = format!("(bind person (obj :name \"Ada\"))\n(bind name 1)\n{read}");
            assert_eq!(
                member_diagnostics(&source),
                [("unused binding 'name'".into(), 2, 1)],
                "{read}"
            );
        }
        assert!(
            member_diagnostics(
                "(bind person (obj :name \"Ada\"))\n(bind key \"name\")\n(get person key)"
            )
            .is_empty()
        );
        assert!(
            member_diagnostics(
                "(bind person (obj :name \"Ada\"))\n(bind key \"name\")\n(kernel:get person key)"
            )
            .is_empty()
        );
    }

    #[test]
    fn member_reads_respect_nearest_scope() {
        let source = "(bind person (obj :name \"outer\"))\n(func show :args (:object person) :body person:name)\n(exports show)";
        assert_eq!(
            member_diagnostics(source),
            [
                ("binding 'person' shadows an outer binding".into(), 2, 27),
                ("unused binding 'person'".into(), 1, 1),
            ]
        );
        let source =
            "(bind person (obj :name \"outer\"))\n(let (person (obj :name \"inner\")) person:name)";
        assert_eq!(
            member_diagnostics(source),
            [
                ("binding 'person' shadows an outer binding".into(), 2, 7),
                ("unused binding 'person'".into(), 1, 1),
            ]
        );
    }

    #[test]
    fn interop_syntax_heads_do_not_use_namespace_bindings() {
        for expression in [
            "(js:typeof 1)",
            "(js:eq 1 1)",
            "(js:eval \"1\")",
            "(js:call f)",
            "(js:bind f)",
            "(kernel:get (obj) :name)",
            "(console:log (js:typeof 1))",
        ] {
            let source = format!("(bind js 1)\n(bind kernel 2)\n{expression}");
            assert_eq!(
                member_diagnostics(&source),
                [
                    ("unused binding 'js'".into(), 1, 1),
                    ("unused binding 'kernel'".into(), 2, 1),
                ],
                "{expression}"
            );
        }
        for expression in [
            "js:field",
            "(js:method)",
            "(console:log js:field)",
            "(console:log (js:method))",
            "(js:bind (get obj :method) obj)",
            "(console:log (js:bind (get obj :method) obj))",
        ] {
            assert!(
                member_diagnostics(&format!("(bind js 1)\n{expression}")).is_empty(),
                "{expression}"
            );
        }
    }

    // --- Cross-form reference tracking tests ---

    #[test]
    fn test_bind_then_function_call_no_unused_warning() {
        // (bind greeting "hello")
        // (console:log greeting)
        let forms = vec![
            SurfaceForm::Bind {
                name: SExpr::atom("greeting", span()),
                type_ann: None,
                value: SExpr::String {
                    value: "hello".into(),
                    span: span(),
                },
                span: span(),
            },
            SurfaceForm::FunctionCall {
                head: SExpr::atom("console:log", span()),
                args: vec![SExpr::atom("greeting", span())],
                span: span(),
            },
        ];
        let result = analyze(forms).expect("analysis succeeds");
        let unused: Vec<_> = result
            .diagnostics()
            .iter()
            .filter(|d| d.message.contains("unused"))
            .collect();
        assert!(
            unused.is_empty(),
            "expected no unused warnings, got: {unused:?}"
        );
    }

    #[test]
    fn test_bind_without_reference_warns_unused() {
        // (bind x 1) — with no reference anywhere
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("x", span()),
            type_ann: None,
            value: SExpr::Number {
                value: 1.0,
                span: span(),
            },
            span: span(),
        }];
        let result = analyze(forms).expect("analysis succeeds");
        assert!(
            result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'x'")),
            "expected unused warning for 'x'"
        );
    }

    #[test]
    fn test_func_params_referenced_in_body_no_unused_warning() {
        // (func add :args (:number a :number b) :returns :number :body (+ a b))
        // (console:log (add 1 2))
        let forms = vec![
            SurfaceForm::Func {
                name: "add".into(),
                name_span: span(),
                clauses: vec![FuncClause {
                    args: vec![
                        ParamShape::Simple(TypedParam {
                            type_ann: TypeAnnotation {
                                name: "number".into(),
                                span: span(),
                                occurrence: None,
                                application: None,
                            },
                            name: "a".into(),
                            name_span: span(),
                            default_value: None,
                            is_rest: false,
                        }),
                        ParamShape::Simple(TypedParam {
                            type_ann: TypeAnnotation {
                                name: "number".into(),
                                span: span(),
                                occurrence: None,
                                application: None,
                            },
                            name: "b".into(),
                            name_span: span(),
                            default_value: None,
                            is_rest: false,
                        }),
                    ],
                    returns: Some(TypeAnnotation {
                        name: "number".into(),
                        span: span(),
                        occurrence: None,
                        application: None,
                    }),
                    pre: None,
                    post: None,
                    body: vec![SExpr::List {
                        origin: None,
                        values: vec![
                            SExpr::atom("+", span()),
                            SExpr::atom("a", span()),
                            SExpr::atom("b", span()),
                        ],
                        span: span(),
                    }],
                    span: span(),
                }],
                span: span(),
            },
            SurfaceForm::FunctionCall {
                head: SExpr::atom("console:log", span()),
                args: vec![SExpr::List {
                    origin: None,
                    values: vec![
                        SExpr::atom("add", span()),
                        SExpr::Number {
                            value: 1.0,
                            span: span(),
                        },
                        SExpr::Number {
                            value: 2.0,
                            span: span(),
                        },
                    ],
                    span: span(),
                }],
                span: span(),
            },
        ];
        let result = analyze(forms).expect("analysis succeeds");
        let unused: Vec<_> = result
            .diagnostics()
            .iter()
            .filter(|d| d.message.contains("unused"))
            .collect();
        assert!(
            unused.is_empty(),
            "expected no unused warnings, got: {unused:?}"
        );
    }

    #[test]
    fn test_func_unused_param_still_warns() {
        // A function where param 'b' is never referenced in the body
        let forms = vec![
            SurfaceForm::Func {
                name: "f".into(),
                name_span: span(),
                clauses: vec![FuncClause {
                    args: vec![
                        ParamShape::Simple(TypedParam {
                            type_ann: TypeAnnotation {
                                name: "number".into(),
                                span: span(),
                                occurrence: None,
                                application: None,
                            },
                            name: "a".into(),
                            name_span: span(),
                            default_value: None,
                            is_rest: false,
                        }),
                        ParamShape::Simple(TypedParam {
                            type_ann: TypeAnnotation {
                                name: "number".into(),
                                span: span(),
                                occurrence: None,
                                application: None,
                            },
                            name: "b".into(),
                            name_span: span(),
                            default_value: None,
                            is_rest: false,
                        }),
                    ],
                    returns: None,
                    pre: None,
                    post: None,
                    body: vec![SExpr::atom("a", span())],
                    span: span(),
                }],
                span: span(),
            },
            SurfaceForm::FunctionCall {
                head: SExpr::atom("f", span()),
                args: vec![SExpr::Number {
                    value: 1.0,
                    span: span(),
                }],
                span: span(),
            },
        ];
        let result = analyze(forms).expect("analysis succeeds");
        assert!(
            result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'b'")),
            "expected unused warning for 'b'"
        );
        assert!(
            !result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'a'")),
            "should NOT warn about 'a'"
        );
    }

    // --- Original tests ---

    #[test]
    fn test_analyze_empty_forms() {
        let result = analyze(Vec::new()).expect("empty analysis succeeds");
        assert!(result.diagnostics().is_empty());
        // Prelude types should be registered
        assert!(result.type_registry().lookup_type("Option").is_some());
        assert!(result.type_registry().lookup_type("Result").is_some());
    }

    #[test]
    fn test_analyze_registers_user_type() {
        let forms = vec![SurfaceForm::Type {
            name: "Color".into(),
            name_span: span(),
            parameters: vec![],
            implements: vec![],
            constructors: vec![
                Constructor {
                    name: "Red".into(),
                    name_span: span(),
                    fields: vec![],
                    field_types: vec![],
                    span: span(),
                },
                Constructor {
                    name: "Green".into(),
                    name_span: span(),
                    fields: vec![],
                    field_types: vec![],
                    span: span(),
                },
                Constructor {
                    name: "Blue".into(),
                    name_span: span(),
                    fields: vec![],
                    field_types: vec![],
                    span: span(),
                },
            ],
            span: span(),
        }];
        let result = analyze(forms).expect("type analysis succeeds");
        assert!(result.type_registry().lookup_type("Color").is_some());
        assert!(result.type_registry().lookup_constructor("Red").is_some());
    }

    #[test]
    fn test_analyze_detects_non_exhaustive_match() {
        // Register Option type via prelude, then match only Some
        let forms = vec![SurfaceForm::Match {
            target: SExpr::atom("x", span()),
            clauses: vec![MatchClause {
                pattern: Pattern::Constructor {
                    name: "Some".into(),
                    name_span: span(),
                    bindings: vec![Pattern::Wildcard(span())],
                    span: span(),
                },
                guard: None,
                body: vec![SExpr::atom("1", span())],
                span: span(),
            }],
            span: span(),
        }];
        let result = analyze(forms).expect_err("non-exhaustive match fails");
        assert!(
            result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("None"))
        );
    }

    // --- Bind literal type mismatch tests ---

    #[test]
    fn test_bind_number_literal_matches_number_annotation() {
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("x", span()),
            type_ann: Some(TypeAnnotation {
                name: "number".into(),
                span: span(),
                occurrence: None,
                application: None,
            }),
            value: SExpr::Number {
                value: 42.0,
                span: span(),
            },
            span: span(),
        }];
        let result = analyze(forms).expect("matching literal succeeds");
        let errors: Vec<_> = result
            .diagnostics()
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .collect();
        assert!(
            errors.is_empty(),
            "matching literal should not error: {errors:?}"
        );
    }

    #[test]
    fn test_bind_string_literal_mismatches_number_annotation() {
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("x", span()),
            type_ann: Some(TypeAnnotation {
                name: "number".into(),
                span: span(),
                occurrence: None,
                application: None,
            }),
            value: SExpr::String {
                value: "hello".into(),
                span: span(),
            },
            span: span(),
        }];
        let result = analyze(forms).expect_err("mismatch should produce an error");
        assert!(
            result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("bind 'x'")
                    && d.message.contains(":number")
                    && d.message.contains("string")),
            "error message should mention bind name, annotation, and literal type"
        );
    }

    #[test]
    fn test_scoped_let_string_literal_mismatches_number_annotation() {
        let forms = vec![SurfaceForm::Let {
            bindings: vec![BindBinding {
                name: SExpr::atom("n", span()),
                type_ann: Some(TypeAnnotation {
                    name: "number".into(),
                    span: span(),
                    occurrence: None,
                    application: None,
                }),
                value: SExpr::String {
                    value: "wrong".into(),
                    span: span(),
                },
                span: span(),
            }],
            body: vec![SExpr::atom("n", span())],
            span: span(),
        }];
        let result = analyze(forms).expect_err("mismatched scoped-let literal fails");
        assert!(
            result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("bind 'n'")
                    && d.message.contains(":number")
                    && d.message.contains("string")),
            "error should name the binding, annotation, and literal type"
        );
    }

    #[test]
    fn test_bind_any_annotation_accepts_any_literal() {
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("x", span()),
            type_ann: Some(TypeAnnotation {
                name: "any".into(),
                span: span(),
                occurrence: None,
                application: None,
            }),
            value: SExpr::String {
                value: "hello".into(),
                span: span(),
            },
            span: span(),
        }];
        let result = analyze(forms).expect("any annotation accepts literal");
        let errors: Vec<_> = result
            .diagnostics()
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .collect();
        assert!(
            errors.is_empty(),
            ":any should accept any literal: {errors:?}"
        );
    }

    #[test]
    fn test_bind_nan_fails_number_annotation() {
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("x", span()),
            type_ann: Some(TypeAnnotation {
                name: "number".into(),
                span: span(),
                occurrence: None,
                application: None,
            }),
            value: SExpr::atom("NaN", span()),
            span: span(),
        }];
        let result = analyze(forms).expect_err("NaN should fail :number annotation");
        assert!(
            result
                .diagnostics()
                .iter()
                .any(|d| d.severity == Severity::Error)
        );
    }

    #[test]
    fn test_bind_non_literal_no_static_check() {
        // (bind :number x (compute)) — non-literal, no static error
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("x", span()),
            type_ann: Some(TypeAnnotation {
                name: "number".into(),
                span: span(),
                occurrence: None,
                application: None,
            }),
            value: SExpr::List {
                origin: None,
                values: vec![SExpr::atom("compute", span())],
                span: span(),
            },
            span: span(),
        }];
        let result = analyze(forms).expect("non-literal bind is not statically checked");
        let errors: Vec<_> = result
            .diagnostics()
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .collect();
        assert!(
            errors.is_empty(),
            "non-literal should not produce static error: {errors:?}"
        );
    }

    #[test]
    fn test_bind_null_fails_number_annotation() {
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("y", span()),
            type_ann: Some(TypeAnnotation {
                name: "number".into(),
                span: span(),
                occurrence: None,
                application: None,
            }),
            value: SExpr::Null { span: span() },
            span: span(),
        }];
        let result = analyze(forms).expect_err("null should fail :number annotation");
        assert!(
            result
                .diagnostics()
                .iter()
                .any(|d| d.severity == Severity::Error)
        );
    }

    // --- Scope tracking for additional form variants ---

    fn atom(name: &str) -> SExpr {
        SExpr::atom(name, span())
    }

    fn num(n: f64) -> SExpr {
        SExpr::Number {
            value: n,
            span: span(),
        }
    }

    fn simple_tp(name: &str) -> ParamShape {
        ParamShape::Simple(TypedParam {
            type_ann: TypeAnnotation {
                name: "number".into(),
                span: span(),
                occurrence: None,
                application: None,
            },
            name: name.into(),
            name_span: span(),
            default_value: None,
            is_rest: false,
        })
    }

    #[test]
    fn test_fn_params_tracked_in_scope() {
        let forms = vec![
            SurfaceForm::Bind {
                name: atom("result"),
                type_ann: None,
                value: SExpr::List {
                    origin: None,
                    values: vec![],
                    span: span(),
                },
                span: span(),
            },
            SurfaceForm::Fn {
                params: vec![simple_tp("x")],
                body: vec![atom("x")],
                span: span(),
            },
        ];
        let result = analyze(forms).expect("fn analysis succeeds");
        assert!(
            !result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'x'")),
            "fn param 'x' is used in body"
        );
    }

    #[test]
    fn test_cell_express_swap_reset_track_references() {
        let forms = vec![
            SurfaceForm::Bind {
                name: atom("c"),
                type_ann: None,
                value: num(0.0),
                span: span(),
            },
            SurfaceForm::Cell {
                value: atom("c"),
                span: span(),
            },
        ];
        let result = analyze(forms).expect("cell analysis succeeds");
        assert!(
            !result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'c'")),
            "'c' is referenced in cell"
        );
    }

    #[test]
    fn test_obj_tracks_value_references() {
        let forms = vec![
            SurfaceForm::Bind {
                name: atom("v"),
                type_ann: None,
                value: num(1.0),
                span: span(),
            },
            SurfaceForm::Obj {
                pairs: vec![("key".into(), atom("v"))],
                span: span(),
            },
        ];
        let result = analyze(forms).expect("object analysis succeeds");
        assert!(
            !result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'v'")),
            "'v' is referenced in obj"
        );
    }

    #[test]
    fn test_eq_tracks_references() {
        let forms = vec![
            SurfaceForm::Bind {
                name: atom("a"),
                type_ann: None,
                value: num(1.0),
                span: span(),
            },
            SurfaceForm::Bind {
                name: atom("b"),
                type_ann: None,
                value: num(2.0),
                span: span(),
            },
            SurfaceForm::Eq {
                args: vec![atom("a"), atom("b")],
                span: span(),
            },
        ];
        let result = analyze(forms).expect("threading analysis succeeds");
        let unused: Vec<_> = result
            .diagnostics()
            .iter()
            .filter(|d| d.message.contains("unused"))
            .collect();
        assert!(unused.is_empty(), "a and b are used in eq: {unused:?}");
    }

    #[test]
    fn test_threading_tracks_references() {
        let forms = vec![
            SurfaceForm::Bind {
                name: atom("x"),
                type_ann: None,
                value: num(5.0),
                span: span(),
            },
            SurfaceForm::ThreadFirst {
                initial: atom("x"),
                steps: vec![ThreadingStep::Call(vec![atom("+"), num(3.0)])],
                span: span(),
            },
        ];
        let result = analyze(forms).expect("scope analysis succeeds");
        assert!(
            !result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'x'")),
            "'x' is referenced in thread-first"
        );
    }

    #[test]
    fn test_if_let_introduces_pattern_bindings() {
        let forms = vec![SurfaceForm::IfLet {
            pattern: Pattern::Binding {
                name: "val".into(),
                span: span(),
            },
            expr: atom("something"),
            then_body: atom("val"),
            else_body: None,
            span: span(),
        }];
        let result = analyze(forms).expect("if-let analysis succeeds");
        assert!(
            !result
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("unused binding 'val'")),
            "'val' is used in then_body"
        );
    }

    #[test]
    fn test_bind_bool_matches_boolean_annotation() {
        let forms = vec![SurfaceForm::Bind {
            name: SExpr::atom("flag", span()),
            type_ann: Some(TypeAnnotation {
                name: "boolean".into(),
                span: span(),
                occurrence: None,
                application: None,
            }),
            value: SExpr::Bool {
                value: true,
                span: span(),
            },
            span: span(),
        }];
        let result = analyze(forms).expect("boolean bind analysis succeeds");
        let errors: Vec<_> = result
            .diagnostics()
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .collect();
        assert!(errors.is_empty(), "bool should match :boolean: {errors:?}");
    }

    #[test]
    fn analysis_failure_retains_errors_warnings_spans_and_suggestions() {
        let parsed =
            crate::reader::read("(bind :number age \"wrong\")").expect("mismatch source reads");
        let expected_span = parsed[0].span();
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify(&resolved).expect("mismatch source classifies");

        let failure = analyze(forms).expect_err("literal mismatch must fail analysis");
        let diagnostics = failure.diagnostics();
        let error = diagnostics
            .iter()
            .find(|diagnostic| diagnostic.severity == Severity::Error)
            .expect("failure retains error diagnostic");
        assert_eq!(error.span, expected_span);
        assert!(error.message.contains("age"));
        assert_eq!(
            error.suggestion.as_deref(),
            Some("change the type annotation to :string or use a different value")
        );
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.severity == Severity::Warning)
        );
        assert!(
            failure
                .to_string()
                .contains("suggestion: change the type annotation")
        );
        assert!(!failure.to_string().contains("warning:"));
    }

    #[test]
    fn successful_analysis_retains_non_error_diagnostics_and_owned_forms() {
        let parsed = crate::reader::read("(bind unused 1)").expect("source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify(&resolved).expect("source classifies");
        let unit = analyze(forms).expect("unused binding is a warning");

        assert_eq!(unit.forms().len(), 1);
        assert!(
            unit.diagnostics()
                .iter()
                .any(|diagnostic| diagnostic.severity == Severity::Warning)
        );
        assert!(
            unit.diagnostics()
                .iter()
                .all(|diagnostic| diagnostic.severity != Severity::Error)
        );
    }

    fn analyze_strict_source_text(source: &str) -> Result<AnalyzedUnit, AnalysisFailure> {
        let parsed = crate::reader::read(source).expect("source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("strict source classifies");
        analyze_strict_source(forms)
    }

    #[test]
    fn imported_interfaces_keep_aliases_and_owners_distinct() {
        let graph = crate::type_interfaces::TypeGraph::from_json(r#"{
          "schema":"lykn.type-interfaces","version":1,"runtimeAbi":"lykn.adt.v1",
          "currentModuleId":"app","modules":[
            {"moduleId":"one","imports":[],"typeDefinitions":[{
              "ownerRef":{"moduleId":"one","declarationId":"L"},"name":"Label","visibility":"public",
              "cases":[{"name":"Empty","fields":[]},{"name":"Text","fields":[{"name":"value","type":{"kind":"builtin","keyword":"string"}}]}]
            }],"exports":[{"name":"Label","ownerRef":{"moduleId":"one","declarationId":"L"},
              "namespaceExport":"Label","ownerTokenExport":"ownerOne","caseExports":{"Empty":"emptyOne","Text":"textOne"}}]},
            {"moduleId":"two","imports":[],"typeDefinitions":[{
              "ownerRef":{"moduleId":"two","declarationId":"L"},"name":"Label","visibility":"public",
              "cases":[{"name":"Empty","fields":[]},{"name":"Text","fields":[{"name":"value","type":{"kind":"builtin","keyword":"string"}}]}]
            }],"exports":[{"name":"Label","ownerRef":{"moduleId":"two","declarationId":"L"},
              "namespaceExport":"Label","ownerTokenExport":"ownerTwo","caseExports":{"Empty":"emptyTwo","Text":"textTwo"}}]},
            {"moduleId":"app","imports":[{"specifier":"./one","targetModuleId":"one"},{"specifier":"./two","targetModuleId":"two"}],
              "typeDefinitions":[],"exports":[]}
          ]}"#).expect("valid graph");
        let analyze_source = |source: &str| {
            let parsed = crate::reader::read(source).expect("source reads");
            let resolved = crate::resolver::resolve(&parsed);
            let forms = crate::classifier::classify_with_options(
                &resolved,
                crate::classifier::ClassifierOptions {
                    strict: true,
                    kernel_only: false,
                },
            )
            .expect("classifies");
            analyze_strict_source_with_interfaces(forms, &graph)
        };
        let imports = r#"(import "./one" ((alias Label first) (alias Label second)))
                         (import "./two" ((alias Label other)))"#;
        let source = format!(
            r#"{imports}
            (bind value (first:Text "hello"))
            (match value (second:Empty 0) ((first:Text text) text))"#
        );
        let unit = analyze_source(&source).expect("aliases share original owner");
        let kernel = crate::emitter::emit(&unit, false).expect("emits");
        assert!(!kernel.is_empty());
        let mixed = format!(r#"{imports} (match x (first:Empty 1) (other:Empty 2))"#);
        let error = analyze_source(&mixed).expect_err("distinct modules have distinct owners");
        assert!(
            error
                .to_string()
                .contains("mixed constructor types in match"),
            "{error}"
        );
        let bad = format!(r#"{imports} (bind x (first:Text))"#);
        let error = analyze_source(&bad).expect_err("arity checked");
        assert!(error.to_string().contains("expects 1 argument"), "{error}");
    }

    #[test]
    fn interface_routes_include_ordinary_static_reexports() {
        let empty = crate::type_interfaces::TypeGraph::from_json(
            r#"{"schema":"lykn.type-interfaces","version":1,"runtimeAbi":"lykn.adt.v1",
                "currentModuleId":"plain","modules":[
                {"moduleId":"plain","imports":[],"typeDefinitions":[],"exports":[]}]}"#,
        )
        .expect("empty graph");
        let routed = crate::type_interfaces::TypeGraph::from_json(
            r#"{"schema":"lykn.type-interfaces","version":1,"runtimeAbi":"lykn.adt.v1",
                "currentModuleId":"plain","modules":[
                {"moduleId":"plain","imports":[{"specifier":"./outcome.js","targetModuleId":"outcome"}],
                 "typeDefinitions":[],"exports":[]},
                {"moduleId":"outcome","imports":[],"typeDefinitions":[],"exports":[]}]}"#,
        ).expect("routed graph");
        let analyze_source = |source: &str, graph: &crate::type_interfaces::TypeGraph| {
            let parsed = crate::reader::read(source).expect("source reads");
            let resolved = crate::resolver::resolve(&parsed);
            let forms = crate::classifier::classify_with_options(
                &resolved,
                crate::classifier::ClassifierOptions {
                    strict: true,
                    kernel_only: false,
                },
            )
            .expect("source classifies");
            analyze_strict_source_with_interfaces(forms, graph)
        };
        for source in [
            r#"(export "./outcome.js" (names Outcome))"#,
            r#"(export "./outcome.js" (names (alias Outcome Renamed)))"#,
            r#"(kernel:export "./outcome.js" (names (alias Outcome Renamed)))"#,
            r#"(import "./outcome.js" (Outcome))"#,
            r#"(kernel:import "./outcome.js" (Outcome))"#,
        ] {
            let error = analyze_source(source, &empty).expect_err("unlisted static edge");
            assert!(
                error.to_string().contains("do not match source specifiers"),
                "{error}"
            );
            analyze_source(source, &routed).expect("listed ordinary static edge");
        }
        let error = analyze_source("", &routed).expect_err("unused route");
        assert!(
            error.to_string().contains("do not match source specifiers"),
            "{error}"
        );
        analyze_source("", &empty).expect("empty source has no module requests");
    }

    #[test]
    fn current_declaration_cannot_resolve_to_an_imported_same_named_owner() {
        // The dependency sorts before the current module, so its projected
        // declaration is already present when the local owner is installed.
        let graph = crate::type_interfaces::TypeGraph::from_json(r#"{
          "schema":"lykn.type-interfaces","version":1,"runtimeAbi":"lykn.adt.v1",
          "currentModuleId":"z-app","modules":[
            {"moduleId":"a-lib","imports":[],"typeDefinitions":[{
              "ownerRef":{"moduleId":"a-lib","declarationId":"Label"},"name":"Label","visibility":"public",
              "cases":[{"name":"Remote","fields":[]}]}],
             "exports":[{"name":"Label","ownerRef":{"moduleId":"a-lib","declarationId":"Label"},
               "namespaceExport":"Label","ownerTokenExport":"ownerRemote","caseExports":{"Remote":"caseRemote"}}]},
            {"moduleId":"z-app","imports":[{"specifier":"./dep.js","targetModuleId":"a-lib"}],
             "typeDefinitions":[{"ownerRef":{"moduleId":"z-app","declarationId":"Label"},
               "name":"Label","visibility":"public","cases":[{"name":"Local","fields":[]}]}],
             "exports":[{"name":"Label","ownerRef":{"moduleId":"z-app","declarationId":"Label"},
               "namespaceExport":"Label","ownerTokenExport":"__lykn_adt_v1_owner_Label",
               "caseExports":{"Local":"__lykn_adt_v1_case_Label_Local"}}]}
          ]}"#).expect("valid graph");
        let source = r#"(import "./dep.js" ((alias Label remote)))
            (type Label :constructors (Local)) (exports (type Label))
            (bind local-value Label:Local) (bind remote-value remote:Remote)"#;
        let parsed = crate::reader::read(source).expect("source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("source classifies");
        let unit = analyze_strict_source_with_interfaces(forms, &graph)
            .expect("local and imported owners remain distinct");
        crate::emitter::emit(&unit, false).expect("emits both owners");
        let dependency = graph.for_module("a-lib").expect("dependency closure");
        assert!(dependency.module("z-app").is_none());
        assert_eq!(dependency.modules().count(), 1);
        assert!(dependency.for_module("z-app").is_err());
    }

    #[test]
    fn imported_private_field_requires_an_accessible_token_only_for_full_guards() {
        let graph = crate::type_interfaces::TypeGraph::from_json(r#"{
          "schema":"lykn.type-interfaces","version":1,"runtimeAbi":"lykn.adt.v1","currentModuleId":"app",
          "modules":[
            {"moduleId":"producer","imports":[],"typeDefinitions":[
              {"ownerRef":{"moduleId":"producer","declarationId":"Secret"},"name":"Secret","visibility":"private",
               "cases":[{"name":"Hidden","fields":[]}]},
              {"ownerRef":{"moduleId":"producer","declarationId":"Wrapper"},"name":"Wrapper","visibility":"public",
               "cases":[{"name":"Wrap","fields":[{"name":"value","type":{"kind":"adt","ownerRef":{"moduleId":"producer","declarationId":"Secret"}}}]}]}
            ],"exports":[{"name":"Wrapper","ownerRef":{"moduleId":"producer","declarationId":"Wrapper"},
               "namespaceExport":"Wrapper","ownerTokenExport":"ownerWrapper","caseExports":{"Wrap":"caseWrap"}}]},
            {"moduleId":"app","imports":[{"specifier":"./wrapper.mjs?x#y","targetModuleId":"producer"}],
             "typeDefinitions":[],"exports":[]}
          ]}"#).expect("valid graph");
        let analyze_source = |source: &str| {
            let parsed = crate::reader::read(source).expect("source reads");
            let resolved = crate::resolver::resolve(&parsed);
            let forms = crate::classifier::classify_with_options(
                &resolved,
                crate::classifier::ClassifierOptions {
                    strict: true,
                    kernel_only: false,
                },
            )
            .expect("classifies");
            analyze_strict_source_with_interfaces(forms, &graph)
        };
        let import = r#"(import "./wrapper.mjs?x#y" ((alias Wrapper wrapper)))"#;
        let unit = analyze_source(&format!("{import} (bind x (wrapper:Wrap value))"))
            .expect("construction needs no private token in the consumer");
        let (declarations, _) = crate::emitter::dts::emit_dts_module(&unit, "app.lykn");
        assert!(declarations.contains("// @deno-types=\"./wrapper.d.ts?x#y\""));
        let error = analyze_source(&format!("{import} (bind :wrapper x value)"))
            .expect_err("full guard requires the private token");
        assert!(
            error
                .to_string()
                .contains("requires the token for 'Secret'"),
            "{error}"
        );
    }

    #[test]
    fn exported_frozen_outer_profile_keeps_generic_owner_exports_deferred() {
        let parsed = crate::reader::read("(type (Option T) :constructors ((Some :T value) None))")
            .expect("source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let mut forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("strict source classifies");
        // This public analysis API accepts already-classified forms. Model a
        // caller that bypasses the strict classifier's generic-export gate so
        // the analyzer's F1.2 boundary remains covered independently.
        forms.push(SurfaceForm::Exports {
            names: Vec::new(),
            type_names: vec![SExpr::atom("Option", span())],
            span: span(),
        });
        let failure = analyze_strict_source_with_exported_frozen_outer(forms, "Option")
            .expect_err("the package-producing analyzer must reject a generic type export");
        assert!(
            failure
                .to_string()
                .contains("generic owner `Option` cannot be publicly exported"),
            "{failure}"
        );
    }

    #[test]
    fn strict_parametric_graph_retains_forward_owner_and_ordered_slots() {
        let unit = analyze_strict_source_text(
            "(type (Envelope A B) :constructors ((Nested (:Option :A) value)))\n\
             (type (Sibling A) :constructors ((Nested (:Option :A) value)))\n\
             (type (Option T) :constructors ((Some :T value) None))",
        )
        .expect("acyclic forward generic owners analyze");
        let graph = unit
            .local_types
            .generic_graph
            .as_ref()
            .expect("strict generic graph is retained with the unit");
        assert_eq!(graph.owners.len(), 3);
        assert_eq!(graph.owners[0].name, "Envelope");
        assert_eq!(graph.owners[0].parameter_names, ["A", "B"]);
        assert_eq!(graph.owners[0].fields.len(), 1);
        assert_eq!(graph.owners[0].fields[0].constructor, "Nested");
        assert_eq!(graph.owners[0].fields[0].field, "value");
        assert_eq!(
            graph.owners[0].fields[0].ty,
            local_types::ResolvedType::Application {
                owner: graph.owners[2].owner.declaration.clone(),
                arguments: vec![local_types::ResolvedType::Parameter {
                    owner: graph.owners[0].owner.declaration.clone(),
                    slot: 0,
                }],
            }
        );
        assert_eq!(graph.owners[1].name, "Sibling");
        assert_eq!(graph.owners[1].parameter_names, ["A"]);
        assert_eq!(
            graph.owners[1].fields[0].ty,
            local_types::ResolvedType::Application {
                owner: graph.owners[2].owner.declaration.clone(),
                arguments: vec![local_types::ResolvedType::Parameter {
                    owner: graph.owners[1].owner.declaration.clone(),
                    slot: 0,
                }],
            }
        );
        assert_ne!(
            graph.owners[0].owner.declaration,
            graph.owners[1].owner.declaration
        );
        assert_eq!(graph.owners[2].name, "Option");
        assert_eq!(graph.owners[2].parameter_names, ["T"]);
    }

    #[test]
    fn public_type_export_resolves_exact_local_owner_and_rejects_removed_case_exports() {
        let selected = analyze_strict_source_text(
            "(exports (type Outcome))\n(type Outcome :constructors ((Accepted)))",
        )
        .expect("forward exact local type requests are valid");
        assert!(selected.public_local_type_at(1));
        assert!(selected.active_local_type_at(1));

        let missing = analyze_strict_source_text("(exports (type Missing))")
            .expect_err("missing owner is rejected before emission");
        assert!(
            missing
                .to_string()
                .contains("exact top-level local type declaration")
        );

        let repeated = analyze_strict_source_text(
            "(type Outcome :constructors ((Accepted)))\n(exports (type Outcome))\n(exports (type Outcome))",
        )
        .expect_err("duplicate type requests across forms are rejected");
        assert!(
            repeated
                .to_string()
                .contains("requested for export more than once")
        );

        let mixed = analyze_strict_source_text(
            "(type Outcome :constructors ((Accepted)))\n(exports (type Outcome))\n(exports Accepted)",
        )
        .expect_err("legacy case export is rejected across export forms");
        assert!(
            mixed
                .to_string()
                .contains("cannot be combined with public type export")
        );

        let ordinary_survivor = analyze_strict_source_text(
            "(type Outcome :constructors ((Accepted)))\n(bind Accepted 42)\n(exports (type Outcome))\n(exports Accepted)",
        );
        assert!(
            ordinary_survivor.is_ok(),
            "independent ordinary root binding retains precedence"
        );

        let dormant_survivor = analyze_strict_source_text(
            "(type Outcome :constructors ((Accepted)))\n(type Other :constructors ((Accepted)))\n(exports (type Outcome))\n(exports Accepted)",
        );
        assert!(
            dormant_survivor.is_ok(),
            "an unselected dormant owner retains its legacy case binding"
        );

        let abi_collision = analyze_strict_source_text(
            "(type Outcome :constructors ((Accepted)))\n(bind __lykn_adt_v2_case_Outcome_Accepted 1)\n(exports (type Outcome))",
        )
        .expect_err("compiler ABI cannot collide with a source root binding");
        assert!(
            abi_collision
                .to_string()
                .contains("collides with source binding")
        );

        let escaped_abi_collision = analyze_strict_source_text(
            r"(type Outcome :constructors ((Accepted))) (bind \u005f_lykn_adt_v2_owner_Outcome 1) (exports (type Outcome))",
        )
        .expect_err("unicode-escaped source identifiers collide by emitted identity");
        assert!(
            escaped_abi_collision
                .to_string()
                .contains("collides with source binding")
        );

        let bare_owner_collision = analyze_strict_source_text(
            "(type Outcome :constructors ((Accepted)))\n(bind Outcome 1)\n(exports (type Outcome) Outcome)",
        )
        .expect_err("bare owner value cannot duplicate the public namespace export");
        assert!(
            bare_owner_collision
                .to_string()
                .contains("bare export 'Outcome' collides")
        );

        let concatenation_collision = analyze_strict_source_text(
            "(type A_B :constructors ((C)))\n(type A :constructors ((B_C)))\n(exports (type A_B) (type A))",
        )
        .expect_err("distinct source owners cannot produce the same physical ABI name");
        assert!(
            concatenation_collision
                .to_string()
                .contains("duplicate physical binding")
        );
    }

    #[test]
    fn shared_annotation_token_resolves_per_expanded_occurrence() {
        fn collect_target_keywords(expr: &SExpr, out: &mut Vec<SExpr>) {
            match expr {
                SExpr::Keyword { value, .. } if value == "target" => out.push(expr.clone()),
                SExpr::List { values, .. } => {
                    for child in values {
                        collect_target_keywords(child, out);
                    }
                }
                SExpr::Cons { car, cdr, .. } => {
                    collect_target_keywords(car, out);
                    collect_target_keywords(cdr, out);
                }
                _ => {}
            }
        }

        fn splice_shared_target(expr: &mut SExpr, shared: &SExpr, seen: &mut usize) {
            match expr {
                SExpr::Keyword { value, .. } if value == "target" => {
                    *seen += 1;
                    if *seen == 2 {
                        *expr = shared.clone();
                    }
                }
                SExpr::List { values, .. } => {
                    for child in values {
                        splice_shared_target(child, shared, seen);
                    }
                }
                SExpr::Cons { car, cdr, .. } => {
                    splice_shared_target(car, shared, seen);
                    splice_shared_target(cdr, shared, seen);
                }
                _ => {}
            }
        }

        let source = r#"
            (type First :constructors ((One :string value)))
            (type Second :constructors ((Two :string value)))
            (bind first (First:One "first"))
            (bind second (Second:Two "second"))
            (func first-check :args (:any input) :returns :any :body
              (bind target First)
              (bind :target selected input)
              selected)
            (func second-check :args (:any input) :returns :any :body
              (bind target Second)
              (bind :target selected input)
              selected)
        "#;
        let mut parsed = crate::reader::read(source).expect("Source reads");
        let mut keywords = Vec::new();
        for form in &parsed {
            collect_target_keywords(form, &mut keywords);
        }
        assert_eq!(keywords.len(), 2, "fixture has two annotation uses");
        let shared = &keywords[0];
        let mut seen = 0;
        for form in &mut parsed {
            splice_shared_target(form, shared, &mut seen);
        }
        assert_eq!(seen, 2, "second use is a clone of the first token");

        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("strict Source classifies");
        let unit = analyze_strict_source(forms).expect("strict Source analyzes");
        let mut owners: Vec<_> = unit
            .active_annotation_owners()
            .map(|(_, owner_ordinal)| owner_ordinal)
            .collect();
        owners.sort_unstable();
        assert_eq!(owners, [0, 1]);
    }

    fn only_error(failure: &AnalysisFailure) -> &crate::diagnostics::Diagnostic {
        let errors: Vec<_> = failure
            .diagnostics()
            .iter()
            .filter(|diagnostic| diagnostic.severity == Severity::Error)
            .collect();
        assert_eq!(errors.len(), 1, "unexpected diagnostics: {failure}");
        errors[0]
    }

    #[test]
    fn strict_source_rejects_only_dangling_active_case_exports() {
        let source = "(type Outcome :constructors ((Accepted :number value) Rejected))\n\
                     (bind own (Outcome:Accepted 7))\n\
                     (exports Accepted)";
        let parsed = crate::reader::read(source).expect("source reads");
        let export_span = parsed[2]
            .as_list()
            .and_then(|values| values.get(1))
            .expect("export name exists")
            .span();
        let failure = analyze_strict_source_text(source)
            .expect_err("active owner cannot leave a dangling legacy case export");
        let diagnostic = only_error(&failure);
        assert_eq!(
            diagnostic.message,
            "legacy case export 'Accepted' cannot be emitted for active ADT 'Outcome'"
        );
        assert_eq!(diagnostic.span, export_span);

        for source in [
            "(type Label :constructors ((Text :string value)))\n\
             (func Text :args () :body \"ordinary\")\n\
             (bind value (Label:Text \"qualified\"))\n\
             (exports Text)",
            "(type Label :constructors ((Text :string value)))\n\
             (import \"./values.js\" Text)\n\
             (bind value (Label:Text \"qualified\"))\n\
             (exports Text)",
            "(type Label :constructors ((some_case)))\n\
             (func someCase :args () :body 1)\n\
             (bind value Label:some_case)\n\
             (exports someCase)",
            "(type Label :constructors ((Text :string value)))\n\
             (kernel:const Text 17)\n\
             (bind value (Label:Text \"qualified\"))\n\
             (exports Text)",
        ] {
            analyze_strict_source_text(source).unwrap_or_else(|failure| {
                panic!("source should preserve its actual binding:\n{source}\n{failure}")
            });
        }

        for source in [
            "(type First :constructors (Second))\n\
             (type Second :constructors (Third))\n\
             (bind a First:Second)\n\
             (bind b Second:Third)\n\
             (exports Second)",
            "(type Box :constructors ((Box :number value)))\n\
             (bind useBox (Box:Box 1))\n\
             (exports Box)",
            "(type First :constructors (Common))\n\
             (type Second :constructors (Common))\n\
             (bind a First:Common)\n\
             (exports Common)",
        ] {
            analyze_strict_source_text(source).unwrap_or_else(|failure| {
                panic!("source should retain an actually emitted export:\n{source}\n{failure}")
            });
        }

        let nested = "(type Label :constructors ((Text :string value)))\n\
                      (func nested :args () :body (bind Text 1))\n\
                      (bind value (Label:Text \"qualified\"))\n\
                      (exports Text)";
        let failure = analyze_strict_source_text(nested)
            .expect_err("nested binding cannot supply a module export");
        assert_eq!(
            only_error(&failure).message,
            "legacy case export 'Text' cannot be emitted for active ADT 'Label'"
        );

        let alias = "(type Label :constructors ((Text :string value)))\n\
                     (bind Text Label)\n\
                     (bind value (Label:Text \"qualified\"))\n\
                     (exports Text)";
        let parsed = crate::reader::read(alias).expect("alias source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify_with_options(
            &resolved,
            crate::classifier::ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .expect("alias source classifies");
        let collected = collect_analysis_inputs(&forms, true, None, false);
        let (alias_ordinal, alias_span, owner) = collected
            .lexical_owners
            .root_binding("Text")
            .expect("direct alias binding provenance is retained");
        let owner = owner.expect("alias owner is separate from ordinary binding facts");
        assert_eq!(alias_ordinal, 1);
        assert_eq!(collected.local_types.owner_source_ordinal(owner), Some(0));
        let expected_alias_span = parsed[1]
            .as_list()
            .and_then(|values| values.get(1))
            .expect("alias binding name exists")
            .span();
        assert_eq!(alias_span, expected_alias_span);
        assert!(collected.local_types.is_active_at(0));
    }

    #[test]
    fn strict_source_qualified_calls_use_local_owner_alias_and_exact_case_spelling() {
        let prefix =
            "(type Label :constructors (Absent (Text-case :string value)))\n(bind number Label)\n";
        let invalid_calls = [
            (
                "(number:Missing \"x\")",
                "unknown case 'Missing' for type 'Label'",
            ),
            (
                "(number:Absent)",
                "zero-field case 'Label:Absent' is a value and cannot be called",
            ),
            (
                "(number:Text-case)",
                "case 'Label:Text-case' expects 1 argument(s), got 0",
            ),
            (
                "(number:Text-case \"x\" \"extra\")",
                "case 'Label:Text-case' expects 1 argument(s), got 2",
            ),
        ];

        for (call, expected_message) in invalid_calls {
            let source = format!("{prefix}{call}");
            let parsed = crate::reader::read(&source).expect("source reads");
            let expected_span = parsed.last().expect("call is final form").span();
            let failure = analyze_strict_source_text(&source).expect_err("invalid call rejects");
            let error = only_error(&failure);
            assert_eq!(error.message, expected_message, "source: {source}");
            assert_eq!(error.span, expected_span, "source: {source}");
        }

        let source = format!("{prefix}(number:Text-case \"valid\")");
        analyze_strict_source_text(&source).expect("builtin-named alias and exact case pass");
    }

    #[test]
    fn strict_source_activates_only_exact_private_owners_with_qualified_case_uses() {
        let unit = analyze_strict_source_text(
            "(type Label :constructors ((Text :string value)))\n\
             (type Author :constructors ((Text :string value)))\n\
             (bind label Label)\n\
             (bind detached label:Text)\n\
             (bind author-value (Author:Text \"author\"))",
        )
        .expect("same short case under different qualified owners is valid");

        assert!(unit.active_local_type_at(0));
        assert!(unit.active_local_type_at(1));
        assert!(unit.type_registry().lookup_type("Label").is_some());
        assert!(unit.type_registry().lookup_type("Author").is_some());
        assert_eq!(unit.type_registry().all_constructors_of("Label").len(), 1);
        assert!(unit.type_registry().lookup_constructor("Text").is_none());

        let legacy =
            analyze_strict_source_text("(type Legacy :constructors ((Text :string value)))")
                .expect("bare-only local owner remains legacy");
        assert!(!legacy.active_local_type_at(0));
        assert!(legacy.type_registry().lookup_constructor("Text").is_some());

        let inline = analyze_strict_source_text(
            "(export (type Public :constructors ((Text :string value))))\n(bind item (Public:Text \"public\"))",
        )
        .expect("inline-export owner retains its compatibility projection");
        assert!(!inline.active_local_type_at(0));
        assert!(inline.type_registry().lookup_constructor("Text").is_some());
    }

    #[test]
    fn strict_source_qualified_case_values_validate_exact_owner_membership() {
        let source = "(type Presence :constructors (Available))\n(bind unknown Presence:Missing)";
        let parsed = crate::reader::read(source).expect("source reads");
        let expected_span = parsed[1]
            .as_list()
            .and_then(|values| values.get(2))
            .expect("binding initializer exists")
            .span();
        let failure = analyze_strict_source_text(source).expect_err("unknown value case rejects");
        let error = only_error(&failure);
        assert_eq!(error.message, "unknown case 'Missing' for type 'Presence'");
        assert_eq!(error.span, expected_span);

        let unit = analyze_strict_source_text(
            "(type Presence :constructors (Available))\n(bind absent Presence:Available)",
        )
        .expect("a known qualified value activates its private owner");
        assert!(unit.active_local_type_at(0));
        assert!(
            unit.type_registry()
                .lookup_constructor("Available")
                .is_none()
        );

        let nested = analyze_strict_source_text(
            "(type Box :constructors ((Wrap :any value)))\n\
             (type Presence :constructors (Available))\n\
             (bind box (Box:Wrap Presence:Available))",
        )
        .expect("case value in an actual call argument is captured");
        assert!(nested.active_local_type_at(0));
        assert!(nested.active_local_type_at(1));

        let nested_unknown = analyze_strict_source_text(
            "(type Box :constructors ((Wrap :any value)))\n\
             (type Presence :constructors (Available))\n\
             (bind box (Box:Wrap Presence:Missing))",
        )
        .expect_err("unknown case value inside a call argument rejects");
        assert_eq!(
            only_error(&nested_unknown).message,
            "unknown case 'Missing' for type 'Presence'"
        );
    }

    #[test]
    fn strict_source_active_namespace_rejects_owner_and_payload_key_collisions() {
        let owner_collision = analyze_strict_source_text(
            "(type Label :constructors ((Text :string value)))\n\
             (bind value (Label:Text \"x\"))\n\
             (bind Label (obj :Text 0))",
        )
        .expect_err("an activated namespace cannot share its runtime name");
        assert_eq!(
            only_error(&owner_collision).message,
            "qualified ADT owner 'Label' conflicts with an existing runtime binding"
        );

        let reserved = analyze_strict_source_text(
            "(type Label :constructors ((Text :string tag)))\n(Label:Text \"value\")",
        )
        .expect_err("tag is reserved for the runtime discriminant");
        assert_eq!(
            only_error(&reserved).message,
            "type 'Label' case 'Text' reserves field name 'tag'"
        );

        let field_collision = analyze_strict_source_text(
            "(type Label :constructors ((Text :string first-name :string firstName)))\n\
             (Label:Text \"a\" \"b\")",
        )
        .expect_err("normalized payload keys must be unique");
        assert_eq!(
            only_error(&field_collision).message,
            "type 'Label' case 'Text' has duplicate or normalized-colliding field 'firstName'"
        );
    }

    #[test]
    fn strict_source_active_owner_uses_binding_reserved_name_rules() {
        for (owner, expected) in [
            (
                "package",
                "'package' is a JavaScript reserved word and cannot be used as a lykn binding name",
            ),
            (
                "eval",
                "'eval' is forbidden as a strict-mode binding identifier",
            ),
            (
                "arguments",
                "'arguments' is forbidden as a strict-mode binding identifier",
            ),
        ] {
            let source = format!(
                "(type {owner} :constructors ((Case :string value)))\n({owner}:Case \"value\")"
            );
            let failure = analyze_strict_source_text(&source)
                .expect_err("reserved active namespace name rejects");
            assert_eq!(only_error(&failure).message, expected, "owner: {owner}");
        }

        analyze_strict_source_text("(type package :constructors ((Case :string value)))")
            .expect("an inactive legacy type name preserves existing admission");
    }

    #[test]
    fn strict_source_nested_calls_are_checked_but_explicit_kernel_descendants_are_not() {
        let nested = "(type Label :constructors ((Text-case :string value)))\n(bind answer (Label:Missing \"source\"))";
        let parsed = crate::reader::read(nested).expect("source reads");
        let expected_span = parsed[1]
            .as_list()
            .and_then(|values| values.get(2))
            .expect("bind initializer exists")
            .span();
        let failure = analyze_strict_source_text(nested).expect_err("nested source call rejects");
        let error = only_error(&failure);
        assert_eq!(error.message, "unknown case 'Missing' for type 'Label'");
        assert_eq!(error.span, expected_span);

        let escaped = "(type Label :constructors ((Text-case :string value)))\n\
            (kernel:const escaped-top (Label:Missing \"raw\"))\n\
            (func nested-escape :args () :returns :any :body\n\
              (kernel:const escaped-nested (Label:Missing \"raw\"))\n\
              escaped-nested)";
        analyze_strict_source_text(escaped).expect("escaped descendants retain raw behavior");
    }

    #[test]
    fn bare_source_operator_keeps_source_children_while_kernel_operator_escapes_them() {
        let prefix = "(type Label :constructors ((Text :number value)))\n";
        let source = format!("{prefix}(+ (Label:Missing 1) 0)");
        let failure = analyze_strict_source_text(&source)
            .expect_err("bare operator retains nested Source application");
        assert_eq!(
            only_error(&failure).message,
            "unknown case 'Missing' for type 'Label'"
        );

        let escaped = format!("{prefix}(kernel:+ (Label:Missing 1) 0)");
        analyze_strict_source_text(&escaped)
            .expect("explicit kernel operator keeps its descendants raw");
    }

    #[test]
    fn qualified_call_capture_uses_emitter_member_geometry() {
        let source = "(type Label :constructors ((Text :number value)))\n\
            (bind owner Label)\n\
            (bind deep (owner:Missing:call 1))\n\
            (bind indexed (owner:Missing[0] 1))";
        analyze_strict_source_text(source)
            .expect("deeper and indexed member calls remain ordinary");
    }

    #[test]
    fn qualified_spread_calls_reject_unknown_and_zero_cases_but_keep_fielded_lane() {
        let prefix =
            "(type Label :constructors (Absent (Text :string value)))\n(bind owner Label)\n";
        for (call, expected) in [
            (
                "(owner:Missing (kernel:spread items))",
                "unknown case 'Missing' for type 'Label'",
            ),
            (
                "(owner:Absent (kernel:spread items))",
                "zero-field case 'Label:Absent' is a value and cannot be called",
            ),
        ] {
            let failure = analyze_strict_source_text(&format!("{prefix}{call}"))
                .expect_err("unknown or zero-field spread call rejects");
            assert_eq!(only_error(&failure).message, expected);
        }

        analyze_strict_source_text(&format!("{prefix}(owner:Text (kernel:spread items))"))
            .expect("known fielded spread stays on its existing lane");
    }

    #[test]
    fn generic_analysis_keeps_lax_qualified_calls_unvalidated() {
        let source = "(type Label :constructors ((Text :string value)))\n(bind answer (Label:Missing \"legacy\"))";
        let parsed = crate::reader::read(source).expect("source reads");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify(&resolved).expect("lax source classifies");
        analyze(forms).expect("legacy analysis behavior is preserved");
    }
}

#[cfg(test)]
mod loop_role_tests {
    use super::tests::member_diagnostics;

    #[test]
    fn loop_reference_roles() {
        for (source, expected) in [
            (
                "(bind rows #a(41))\n(bind extra 1)\n(bind stale 99)\n(func add :args (:number n :number delta) :returns :number :body (+ n delta))\n(for-of item rows (console:log (add item extra)))",
                vec![("unused binding 'stale'".into(), 3, 1)],
            ),
            (
                "(bind item 99)\n(func test-loop :args () :body\n  (for-of item #a(42) (console:log item)))\n(test-loop)",
                vec![("unused binding 'item'".into(), 1, 1)],
            ),
            (
                "(bind item 99)\n(for-of item #a(42) (console:log item))",
                vec![("unused binding 'item'".into(), 1, 1)],
            ),
            (
                "(bind rows #a(#a(5 37)))\n(bind x 99)\n(bind y 99)\n(for-of (array x y) rows\n (console:log (+ x y)))",
                vec![
                    ("unused binding 'x'".into(), 2, 1),
                    ("unused binding 'y'".into(), 3, 1),
                ],
            ),
            (
                "(bind sample #a(20 22))\n(for-of sample sample (console:log sample))",
                vec![("unused binding 'sample'".into(), 1, 1)],
            ),
            (
                "(bind item 99)\n(for-of item #a(42) (console:log item))\n(console:log item)",
                vec![],
            ),
        ] {
            assert_eq!(member_diagnostics(source), expected, "{source}");
        }
    }
}

fn is_read_loop(head: &str) -> bool {
    matches!(
        head,
        "for-of"
            | "for-in"
            | "for-await-of"
            | "kernel:for-of"
            | "kernel:for-in"
            | "kernel:for-await-of"
    )
}

fn contains_read_loop(expr: &SExpr) -> bool {
    match expr {
        SExpr::List { values, .. } => match values.first().and_then(SExpr::as_form_head) {
            Some("quote" | "quasiquote") => false,
            Some(head) if is_read_loop(head) => true,
            _ => values.iter().any(contains_read_loop),
        },
        SExpr::Cons { car, cdr, .. } => contains_read_loop(car) || contains_read_loop(cdr),
        _ => false,
    }
}

fn body_read_names<'a>(body: impl IntoIterator<Item = &'a SExpr>) -> Vec<String> {
    let mut names = Vec::new();
    for form in body {
        let Some(head) = form
            .as_list()
            .and_then(|v| v.first())
            .and_then(SExpr::as_form_head)
        else {
            continue;
        };
        match head {
            "bind" | "func" | "genfunc" | "type" | "class" | "import" => {
                names.extend(
                    crate::binding::bindings_introduced(form)
                        .into_iter()
                        .filter(|site| {
                            site.kind == BindingKind::Bind || site.kind == BindingKind::ImportLocal
                        })
                        .map(|site| site.name),
                );
            }
            "kernel:const" | "kernel:let" | "kernel:function" | "kernel:function*" => {
                names.extend(
                    crate::binding::bindings_introduced(form)
                        .into_iter()
                        .map(|site| site.name),
                );
            }
            _ => {}
        }
    }
    names
}

fn track_scoped_body(body: &[SExpr], scope: &mut ScopeTracker) {
    scope.enter_reference_scope(body_read_names(body.iter()));
    for expr in body {
        track_scoped_reads(expr, scope);
    }
    scope.exit_scope();
}

fn track_loop_reads(form: &SExpr, args: &[SExpr], scope: &mut ScopeTracker) {
    let Some(pattern) = args.first() else {
        return;
    };
    let names = crate::binding::bindings_introduced(form)
        .into_iter()
        .map(|site| site.name);
    scope.enter_reference_scope(names);
    if let Some(iterable) = args.get(1) {
        track_scoped_reads(iterable, scope);
    }
    for expr in crate::lexical_regions::pattern_expression_values(pattern) {
        track_scoped_reads(expr, scope);
    }
    track_scoped_body(args.get(2..).unwrap_or_default(), scope);
    scope.exit_scope();
}

fn track_scoped_function(form: &SExpr, scope: &mut ScopeTracker) {
    use crate::lexical_regions::{at_path, function_regions};
    let Some(regions) = function_regions(form) else {
        return;
    };
    for clause in &regions.clauses {
        let mut names = Vec::new();
        if let Some(params) = clause
            .params_path
            .as_ref()
            .and_then(|path| at_path(form, path))
        {
            let occurrences = if regions.grammar == crate::lexical_regions::FunctionGrammar::Kernel
            {
                crate::binding::kernel_param_names(params)
            } else {
                crate::binding::typed_param_names(params)
            };
            names.extend(
                occurrences
                    .iter()
                    .filter(|site| site.kind.shadows_values())
                    .filter_map(|site| site.atom.as_atom().map(str::to_string)),
            );
        }
        if let Some(name) = regions
            .name_path
            .as_ref()
            .and_then(|path| at_path(form, path))
            .and_then(SExpr::as_atom)
        {
            names.push(name.to_string());
        }
        scope.enter_reference_scope(names);
        for path in &clause.pattern_paths {
            if let Some(expr) = at_path(form, path) {
                track_scoped_reads(expr, scope);
            }
        }
        for path in clause.pre_paths.iter().chain(&clause.post_paths) {
            if let Some(expr) = at_path(form, path) {
                track_scoped_reads(expr, scope);
            }
        }
        let body: Vec<_> = clause
            .body_paths
            .iter()
            .filter_map(|path| at_path(form, path))
            .collect();
        scope.enter_reference_scope(body_read_names(body.iter().copied()));
        for expr in body {
            track_scoped_reads(expr, scope);
        }
        scope.exit_scope();
        scope.exit_scope();
    }
}

fn track_scoped_reads(expr: &SExpr, scope: &mut ScopeTracker) {
    match expr {
        SExpr::Atom { .. } => track_atom_read(expr, scope),
        SExpr::List { values, .. } => {
            let Some((head, args)) = values.split_first() else {
                return;
            };
            match head.as_form_head() {
                Some(name) if is_read_loop(name) => track_loop_reads(expr, args, scope),
                Some(
                    "func" | "genfunc" | "fn" | "genfn" | "lambda" | "kernel:lambda"
                    | "kernel:function" | "kernel:function*" | "kernel:=>",
                ) => {
                    track_scoped_function(expr, scope);
                }
                Some("let") if args.first().and_then(SExpr::as_list).is_some() => {
                    let items = args[0].as_list().unwrap_or_default();
                    scope.enter_reference_scope(Vec::new());
                    for (name, value) in crate::binding::source_binding_slots(items) {
                        track_scoped_reads(&items[value], scope);
                        for read in crate::lexical_regions::pattern_expression_values(&items[name])
                        {
                            track_scoped_reads(read, scope);
                        }
                        scope.extend_reference_scope(
                            binding_names_in_pattern(&items[name], BindingKind::Bind)
                                .into_iter()
                                .map(|site| site.name),
                        );
                    }
                    track_scoped_body(args.get(1..).unwrap_or_default(), scope);
                    scope.exit_scope();
                }
                Some("bind") => {
                    let slots = match args.len() {
                        2 => vec![(0, 1)],
                        3 => vec![(1, 2)],
                        _ => crate::binding::source_binding_slots(args),
                    };
                    for (name, value) in slots {
                        for read in crate::lexical_regions::pattern_expression_values(&args[name]) {
                            track_scoped_reads(read, scope);
                        }
                        track_scoped_reads(&args[value], scope);
                    }
                }
                Some("object" | "kernel:object") => {
                    for property in args {
                        use crate::semantic_roles::ObjectPropertyRole;
                        match crate::semantic_roles::object_property_role(property) {
                            ObjectPropertyRole::Shorthand | ObjectPropertyRole::Value => {
                                track_scoped_reads(property, scope);
                            }
                            ObjectPropertyRole::Pair => {
                                if let Some(parts) = property.as_list() {
                                    for value in parts.iter().skip(1) {
                                        track_scoped_reads(value, scope);
                                    }
                                }
                            }
                            ObjectPropertyRole::Computed | ObjectPropertyRole::Dynamic => {
                                if let Some(parts) = property.as_list() {
                                    if let Some(key) = parts.first() {
                                        if let Some(marker) = key.as_list()
                                            && marker.first().and_then(SExpr::as_atom)
                                                == Some("computed")
                                        {
                                            for value in marker.iter().skip(1) {
                                                track_scoped_reads(value, scope);
                                            }
                                        } else {
                                            track_scoped_reads(key, scope);
                                        }
                                    }
                                    for value in parts.iter().skip(1) {
                                        track_scoped_reads(value, scope);
                                    }
                                }
                            }
                        }
                    }
                }
                _ => {
                    track_call_head(head, args, scope, track_scoped_reads);
                    for arg in args {
                        track_scoped_reads(arg, scope);
                    }
                }
            }
        }
        SExpr::Cons { car, cdr, .. } => {
            track_scoped_reads(car, scope);
            track_scoped_reads(cdr, scope);
        }
        _ => {}
    }
}

fn track_async_body(
    params: &[crate::ast::surface::ParamShape],
    body: &[SExpr],
    pre: Option<&SExpr>,
    post: Option<&SExpr>,
    scope: &mut ScopeTracker,
) {
    let names = params
        .iter()
        .flat_map(|param| param.typed_params())
        .map(|param| param.name.clone());
    scope.enter_reference_scope(names);
    for expr in pre.into_iter().chain(post) {
        if contains_read_loop(expr) {
            track_scoped_reads(expr, scope);
        }
    }
    try_track_loop_body(body, scope);
    scope.exit_scope();
}

fn track_async_loop_scopes(form: &SurfaceForm, scope: &mut ScopeTracker) {
    match form {
        SurfaceForm::KernelPassthrough { raw, .. } if contains_read_loop(raw) => {
            track_scoped_reads(raw, scope);
        }
        SurfaceForm::Func { clauses, .. } => {
            for clause in clauses {
                track_async_body(
                    &clause.args,
                    &clause.body,
                    clause.pre.as_ref(),
                    clause.post.as_ref(),
                    scope,
                );
            }
        }
        SurfaceForm::Genfunc { clauses, .. } => {
            for clause in clauses {
                track_async_body(
                    &clause.args,
                    &clause.body,
                    clause.pre.as_ref(),
                    clause.post.as_ref(),
                    scope,
                );
            }
        }
        SurfaceForm::Fn { params, body, .. }
        | SurfaceForm::Lambda { params, body, .. }
        | SurfaceForm::Genfn { params, body, .. } => {
            track_async_body(params, body, None, None, scope);
        }
        SurfaceForm::Async { inner, .. } => track_async_loop_scopes(inner, scope),
        _ => {}
    }
}

fn try_track_loop_body(body: &[SExpr], scope: &mut ScopeTracker) -> bool {
    if !body.iter().any(contains_read_loop) {
        return false;
    }
    track_scoped_body(body, scope);
    true
}

fn track_existing_body(body: &[SExpr], scope: &mut ScopeTracker) {
    if !try_track_loop_body(body, scope) {
        for expr in body {
            track_legacy_reads(expr, scope);
        }
    }
}
