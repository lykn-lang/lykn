//! Private complete-unit name plan for native JavaScript emission.
//!
//! After completion-marker finalization, this plan resolves exact lexical
//! identities using the live writer's structural roles, allocates safe
//! physical names, and rewrites binding occurrences before host validation and
//! invocation/reference materialization.

use crate::ast::sexpr::{NameRes, SExpr};
use crate::diagnostics::{Diagnostic, Severity};
use crate::reader::source_loc::Span;
use std::collections::{HashMap, HashSet};
use std::ops::Range;

// Census of `visit_expr` roles. The unit test below compares this set with the
// raw Rust writer and public JS kernel dispatch tables.
#[cfg(test)]
const PLANNER_WRITER_HEADS: &[&str] = &[
    "const",
    "let",
    "var",
    "=>",
    "lambda",
    "function",
    "function*",
    "async",
    "await",
    "yield",
    "yield*",
    "return",
    "if",
    "block",
    "while",
    "do-while",
    "for",
    "for-of",
    "for-in",
    "for-await-of",
    "switch",
    "break",
    "continue",
    "label",
    "throw",
    "try",
    "?",
    "=",
    "new",
    "get",
    ".",
    "seq",
    "++",
    "--",
    "!",
    "~",
    "typeof",
    "void",
    "delete",
    "+=",
    "-=",
    "*=",
    "/=",
    "%=",
    "**=",
    "<<=",
    ">>=",
    ">>>=",
    "&=",
    "|=",
    "^=",
    "&&=",
    "||=",
    "??=",
    "+",
    "-",
    "*",
    "/",
    "%",
    "**",
    "===",
    "!==",
    "==",
    "!=",
    "<",
    ">",
    "<=",
    ">=",
    "&&",
    "||",
    "??",
    "&",
    "|",
    "^",
    "<<",
    ">>",
    ">>>",
    "in",
    "instanceof",
    "object",
    "array",
    "spread",
    "template",
    "tag",
    "regex",
    "default",
    "rest",
    "alias",
    "class",
    "class-expr",
    "import",
    "export",
    "dynamic-import",
    "debugger",
];

// The live JS compiler handles every raw writer head except the standalone
// `alias` pattern form, and adds `do` and `assign` as public kernel handlers.
const PUBLIC_KERNEL_EXTRA_HEADS: &[&str] = &["do", "assign"];
const PUBLIC_KERNEL_WRITER_ONLY_HEADS: &[&str] = &["alias"];

fn public_kernel_dispatches(head: &str) -> bool {
    (crate::codegen::emit::RAW_WRITER_STRUCTURAL_HEADS.contains(&head)
        && !PUBLIC_KERNEL_WRITER_ONLY_HEADS.contains(&head))
        || PUBLIC_KERNEL_EXTRA_HEADS.contains(&head)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct ScopeId(usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct BindingId(usize);

fn is_negative_numeric_pattern_key(key: &SExpr) -> bool {
    matches!(key, SExpr::Number { value, .. } if value.is_sign_negative())
}

#[derive(Debug)]
struct Scope {
    parent: Option<ScopeId>,
    var_env: ScopeId,
    parameter_parent: Option<ScopeId>,
    bindings: HashMap<String, BindingId>,
}

#[derive(Debug)]
struct Binding {
    raw: String,
    owner: ScopeId,
    sites: Vec<Vec<usize>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OccurrenceRole {
    Definition,
    Value,
    Callee,
}

#[derive(Debug, Default)]
pub(super) struct NamePlan {
    bindings: Vec<Binding>,
    scopes: Vec<Scope>,
    resolved: HashMap<Vec<usize>, BindingId>,
    foreign: HashMap<Vec<usize>, String>,
    transported_foreign: HashMap<Vec<usize>, String>,
    roles: HashMap<Vec<usize>, OccurrenceRole>,
    occurrence_scopes: HashMap<Vec<usize>, ScopeId>,
    renamed: HashMap<BindingId, String>,
    coupled: Vec<(BindingId, BindingId)>,
    declaration_regions: Vec<(ScopeId, ScopeId)>,
    callable_regions: HashMap<Vec<usize>, (ScopeId, ScopeId)>,
    parameter_body_var_ids: HashSet<BindingId>,
    var_declaration_sites: Vec<(ScopeId, ScopeId, Vec<usize>, VarDeclarationPosition)>,
    for_initializer_paths: Vec<Vec<usize>>,
    body_function_declaration_sites: Vec<(ScopeId, String, Vec<usize>)>,
    lexical_declaration_sites: Vec<(ScopeId, Vec<usize>)>,
    catch_pattern_scopes: Vec<(ScopeId, Vec<usize>)>,
    embedded_roots: HashMap<Vec<usize>, Range<usize>>,
    embedded_indices: HashMap<Vec<usize>, Vec<EmbeddedIndex>>,
    opaque: Vec<OpaqueObservation>,
    semantic_undefined: HashMap<Vec<usize>, ScopeId>,
    labels: Vec<LabelBinding>,
    active_labels: Vec<usize>,
    label_boundaries: Vec<usize>,
    label_rewrites: HashMap<Vec<usize>, String>,
    inline_exports: Vec<InlineExport>,
    live_exports: Vec<LiveExport>,
    bare_exports: Vec<BareExport>,
    shorthands: HashMap<Vec<usize>, ShorthandItem>,
    catch_pattern_paths: Vec<Vec<usize>>,
    ordinary_pattern_paths: Vec<Vec<usize>>,
    diagnostic: Option<Diagnostic>,
}

#[derive(Debug, Clone)]
pub(super) struct AsyncBodyVar {
    pub name: String,
    pub copies_parameter: bool,
}

#[derive(Debug, Clone, Default)]
pub(super) struct ProjectedBodyBindings {
    pub copies: Vec<String>,
    pub functions: HashSet<String>,
}

/// Admit only direct scalar var declarations and unique direct functions
/// whose emitted name is the exact projected parameter binding.
pub(super) fn projected_body_bindings(
    callable: &SExpr,
) -> Result<Option<ProjectedBodyBindings>, String> {
    let plan = NamePlan::build_lexical(std::slice::from_ref(callable))?;
    let Some((params, body)) = plan.callable_regions.get(&[0][..]) else {
        return Ok(None);
    };
    if !plan.opaque.is_empty() {
        return Ok(None);
    }
    let mut result = ProjectedBodyBindings::default();
    let parameter_names = &plan.scopes[params.0].bindings;
    let mut seen = HashSet::new();
    for (env, _, path, position) in &plan.var_declaration_sites {
        if env != body {
            continue;
        }
        let Some(values) =
            sexpr_at_path(std::slice::from_ref(callable), path).and_then(SExpr::as_list)
        else {
            return Ok(None);
        };
        let pattern_path = child_path(path, 1);
        let overlaps = plan
            .bindings
            .iter()
            .filter(|binding| {
                (binding.owner == *body || binding.owner == *params)
                    && parameter_names.contains_key(&binding.raw)
                    && binding
                        .sites
                        .iter()
                        .any(|site| site.starts_with(&pattern_path))
            })
            .collect::<Vec<_>>();
        if overlaps.is_empty() {
            continue;
        }
        let Some(name) = values.get(1).and_then(SExpr::as_atom) else {
            return Ok(None);
        };
        if *position != VarDeclarationPosition::Statement
            || path.len() != 2
            || path[0] != 0
            || values.first().and_then(SExpr::as_form_head) != Some("var")
            || !(2..=3).contains(&values.len())
            || overlaps.len() != 1
            || overlaps[0].raw != name
            || !seen.insert(name.to_owned())
        {
            return Ok(None);
        }
        result.copies.push(name.to_owned());
    }
    for (scope, name, path) in &plan.body_function_declaration_sites {
        if scope != body || !parameter_names.contains_key(name) {
            continue;
        }
        let direct = path.len() == 3 && path[0] == 0 && path[2] == 1;
        let wrapped = path.len() == 4 && path[0] == 0 && path[2..] == [1, 1];
        let statement = (direct || wrapped)
            .then(|| sexpr_at_path(std::slice::from_ref(callable), &path[..2]))
            .flatten()
            .and_then(SExpr::as_list);
        let declaration = if wrapped {
            statement
                .filter(|parts| parts.first().and_then(SExpr::as_form_head) == Some("async"))
                .and_then(|parts| parts.get(1))
                .and_then(SExpr::as_list)
        } else {
            statement
        };
        if !declaration.is_some_and(|parts| {
            matches!(
                parts.first().and_then(SExpr::as_form_head),
                Some("function" | "function*")
            ) && parts.get(1).and_then(SExpr::as_atom) == Some(name.as_str())
        }) || !result.functions.insert(name.clone())
        {
            return Ok(None);
        }
        // A direct function initializes the shared body binding in preference
        // to a parameter copy. Any var initializer still runs at its site.
        seen.insert(name.clone());
        result.copies.retain(|copy| copy != name);
    }
    let keys = parameter_names
        .keys()
        .map(|name| (crate::codegen::names::emitted_identifier_key(name), name))
        .collect::<HashMap<_, _>>();
    for name in plan.scopes[body.0].bindings.keys() {
        if let Some(parameter) = keys.get(&crate::codegen::names::emitted_identifier_key(name))
            && *parameter != name
        {
            return Ok(None);
        }
    }
    // A lexical declaration with the same spelling must retain its early error.
    for (scope, path) in &plan.lexical_declaration_sites {
        if plan.scopes[scope.0].var_env != *body {
            continue;
        }
        for binding in &plan.bindings {
            if binding.owner == *scope
                && parameter_names.contains_key(&binding.raw)
                && binding.sites.iter().any(|site| site.starts_with(path))
                && *scope == *body
            {
                return Ok(None);
            }
        }
    }
    for name in parameter_names.keys() {
        if plan.parameter_body_var_ids.contains(&parameter_names[name]) && !seen.contains(name) {
            return Ok(None);
        }
    }
    result.copies.sort();
    Ok(Some(result))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VarDeclarationPosition {
    Statement,
    ForInitializer,
    Expression,
}

#[derive(Debug, Clone)]
pub(super) struct AsyncBodyVarSite {
    pub path: Vec<usize>,
    pub names: Vec<AsyncBodyVar>,
    pub has_initializer: bool,
    pub for_initializer: bool,
}

#[derive(Debug, Clone, Default)]
pub(super) struct AsyncBodyHoists {
    pub sites: Vec<AsyncBodyVarSite>,
    pub functions: Vec<String>,
    pub earlier_functions: Vec<usize>,
    pub function_anchors: Vec<(usize, usize)>,
    pub hold: bool,
}

pub(super) fn parameter_body_copy_names(callable: &SExpr) -> Result<Vec<String>, String> {
    let plan = NamePlan::build_lexical(std::slice::from_ref(callable))?;
    let Some((param_scope, _)) = plan.callable_regions.get(&[0][..]) else {
        return Ok(Vec::new());
    };
    let mut names = plan
        .parameter_body_var_ids
        .iter()
        .filter(|binding| plan.bindings[binding.0].owner == *param_scope)
        .map(|binding| plan.bindings[binding.0].raw.clone())
        .collect::<Vec<_>>();
    names.sort();
    names.dedup();
    Ok(names)
}

/// Rewrite only references resolved to the original generator's parameters.
/// The frame exposes own accessor properties. A bare call or tag must discard
/// the property reference so the frame never becomes its receiver.
pub(super) fn rewrite_generator_live_bindings(
    callable: &SExpr,
    frame: &SExpr,
    slots: &HashMap<String, String>,
    body_bindings: &ProjectedBodyBindings,
) -> Result<Option<(SExpr, HashSet<String>)>, String> {
    fn is_write_operator(head: Option<&str>) -> bool {
        matches!(
            head,
            Some(
                "=" | "+="
                    | "-="
                    | "*="
                    | "/="
                    | "%="
                    | "**="
                    | "<<="
                    | ">>="
                    | ">>>="
                    | "&="
                    | "|="
                    | "^="
                    | "&&="
                    | "||="
                    | "??="
                    | "++"
                    | "--"
            )
        )
    }
    fn may_infer_name(expr: &SExpr) -> bool {
        let Some(parts) = expr.as_list() else {
            return false;
        };
        match parts.first().and_then(SExpr::as_atom) {
            Some("=>" | "lambda" | "function" | "function*" | "class-expr" | "async") => true,
            // The writer emits a one-element sequence as parentheses, which
            // preserves anonymous-function name inference on assignment.
            Some("seq") if parts.len() == 2 => may_infer_name(&parts[1]),
            _ => false,
        }
    }
    let plan = NamePlan::build_lexical(std::slice::from_ref(callable))?;
    let Some((params, _)) = plan.callable_regions.get(&[0][..]) else {
        return Ok(None);
    };
    if !plan.opaque.is_empty() {
        return Ok(None);
    }
    let forms = std::slice::from_ref(callable);
    let Some(values) = callable.as_list() else {
        return Ok(None);
    };
    let params_index = if values.get(1).is_some_and(SExpr::is_atom) {
        2
    } else {
        1
    };
    let mut replacements = Vec::new();
    let mut writes = HashSet::new();
    for (path, binding) in &plan.resolved {
        let binding = &plan.bindings[binding.0];
        if binding.owner != *params || path.len() < 2 || path[0] != 0 || path[1] <= params_index {
            continue;
        }
        // A simple parameter and its body var/function share an identity in
        // the original callable. Body occurrences must use the actual body
        // binding, while parameter defaults still use the live frame.
        if body_bindings.copies.contains(&binding.raw)
            || body_bindings.functions.contains(&binding.raw)
        {
            continue;
        }
        let Some(atom) = sexpr_at_path(forms, path) else {
            return Ok(None);
        };
        // Private host/completion atoms have no source identifier yet. Their
        // empty spelling cannot identify a source parameter.
        if atom.host_reference().is_some() || atom.completion_value_id().is_some() {
            continue;
        }
        let Some(slot) = slots.get(&binding.raw) else {
            return Ok(None);
        };
        let Some(role) = plan.roles.get(path) else {
            return Ok(None);
        };
        if *role == OccurrenceRole::Definition {
            continue;
        }
        if plan.shorthands.contains_key(path) || plan.embedded_roots.contains_key(path) {
            return Ok(None);
        }
        let Some(raw) = atom.as_atom() else {
            return Ok(None);
        };
        let mut segments = raw.split(':');
        let _root = segments.next();
        let members = segments.collect::<Vec<_>>();
        if members
            .iter()
            .any(|part| part.is_empty() || part.starts_with('-') || part.contains(['[', ']', '.']))
        {
            return Ok(None);
        }
        let parent_path = &path[..path.len() - 1];
        let parent = sexpr_at_path(forms, parent_path).and_then(SExpr::as_list);
        let head = parent
            .and_then(|parts| parts.first())
            .and_then(SExpr::as_atom);
        let index = *path.last().unwrap();
        // Hold references inside assignment patterns until their target roles
        // can be rewritten without changing shorthand or default semantics.
        for depth in 2..path.len().saturating_sub(1) {
            let op = sexpr_at_path(forms, &path[..depth])
                .and_then(SExpr::as_list)
                .and_then(|parts| parts.first())
                .and_then(SExpr::as_atom);
            if path[depth] == 1 && (is_write_operator(op) || op == Some("delete")) {
                return Ok(None);
            }
        }
        let mut direct_write = false;
        if members.is_empty() && index == 1 {
            if head == Some("delete") {
                return Ok(None);
            }
            if matches!(head, Some("=" | "default" | "&&=" | "||=" | "??="))
                && parent
                    .and_then(|parts| parts.get(2))
                    .is_some_and(may_infer_name)
            {
                return Ok(None);
            }
            if is_write_operator(head) {
                direct_write = true;
                writes.insert(binding.raw.clone());
            }
        }
        let span = atom.span();
        let mut replacement = SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("get", span),
                frame.clone(),
                SExpr::String {
                    value: slot.clone(),
                    span,
                },
            ],
            span,
        };
        for member in &members {
            replacement = SExpr::List {
                origin: None,
                values: vec![
                    SExpr::atom("get", span),
                    replacement,
                    SExpr::String {
                        value: crate::codegen::names::to_js_identifier(member),
                        span,
                    },
                ],
                span,
            };
        }
        // A bare identifier may be parenthesized by a surrounding sequence
        // and still carry a Reference into a call or tag. Drop that reference
        // for every read, leaving only direct write targets as members.
        if members.is_empty() && !direct_write {
            replacement = SExpr::List {
                origin: None,
                values: vec![
                    SExpr::atom("seq", span),
                    SExpr::List {
                        origin: None,
                        values: vec![
                            SExpr::atom("void", span),
                            SExpr::Number { value: 0.0, span },
                        ],
                        span,
                    },
                    replacement,
                ],
                span,
            };
        }
        replacements.push((path.clone(), replacement));
    }
    let mut result = vec![callable.clone()];
    // Replacing an atom cannot invalidate any other recorded atom path.
    for (path, replacement) in replacements {
        let Some(target) = sexpr_at_path_mut(&mut result, &path) else {
            return Ok(None);
        };
        *target = replacement;
    }
    Ok(Some((result.remove(0), writes)))
}

pub(super) fn async_callable_body_hoists(callable: &SExpr) -> Result<AsyncBodyHoists, String> {
    let plan = NamePlan::build_lexical(std::slice::from_ref(callable))?;
    let Some((param_scope, body_scope)) = plan.callable_regions.get(&[0][..]) else {
        return Ok(AsyncBodyHoists {
            hold: true,
            ..AsyncBodyHoists::default()
        });
    };
    let mut result = AsyncBodyHoists::default();
    let root_vars = plan
        .var_declaration_sites
        .iter()
        .filter(|(env, _, _, _)| env == body_scope)
        .collect::<Vec<_>>();
    let mut var_scopes = Vec::new();
    for (_, source_scope, path, position) in root_vars {
        if *position == VarDeclarationPosition::Expression {
            result.hold = true;
            continue;
        }
        let Some(SExpr::List { values, .. }) = sexpr_at_path(std::slice::from_ref(callable), path)
        else {
            result.hold = true;
            continue;
        };
        if values.first().and_then(SExpr::as_form_head) != Some("var") || values.len() > 3 {
            result.hold = true;
            continue;
        }
        let Some(pattern) = values.get(1) else {
            result.hold = true;
            continue;
        };
        if !pattern.is_atom()
            && !pattern
                .as_list()
                .and_then(|items| items.first())
                .and_then(SExpr::as_form_head)
                .is_some_and(|head| matches!(head, "object" | "array"))
        {
            result.hold = true;
            continue;
        }
        if values.get(2).is_none() && !pattern.is_atom() {
            result.hold = true;
            continue;
        }
        let pattern_path = child_path(path, 1);
        let mut names = Vec::new();
        for binding in &plan.bindings {
            if (binding.owner != *param_scope && binding.owner != *body_scope)
                || !binding
                    .sites
                    .iter()
                    .any(|site| site.starts_with(&pattern_path))
            {
                continue;
            }
            names.push(AsyncBodyVar {
                copies_parameter: plan.scopes[param_scope.0]
                    .bindings
                    .contains_key(&binding.raw),
                name: binding.raw.clone(),
            });
        }
        for binding in &names {
            var_scopes.push((binding.name.clone(), *source_scope));
        }
        result.sites.push(AsyncBodyVarSite {
            path: path.clone(),
            names,
            has_initializer: values.get(2).is_some(),
            for_initializer: *position == VarDeclarationPosition::ForInitializer,
        });
    }

    let mut function_sites = HashMap::<String, Vec<Vec<usize>>>::new();
    for (scope, name, path) in &plan.body_function_declaration_sites {
        if scope == body_scope {
            function_sites
                .entry(name.clone())
                .or_default()
                .push(path.clone());
        }
    }
    result.functions = function_sites.keys().cloned().collect();
    result.functions.sort();
    let mut has_duplicate_functions = false;
    for (name, mut sites) in function_sites {
        if sites.len() < 2 {
            continue;
        }
        has_duplicate_functions = true;
        sites.sort();
        let mut statements = Vec::new();
        for path in sites {
            // Only a direct named declaration or its explicit async wrapper
            // can be moved to an unreachable block without changing ownership.
            let (index, is_async) = match path.as_slice() {
                [0, index, 1] => (*index, false),
                [0, index, 1, 1] => (*index, true),
                _ => {
                    result.hold = true;
                    continue;
                }
            };
            let statement = sexpr_at_path(std::slice::from_ref(callable), &[0, index]);
            let declaration = statement.and_then(SExpr::as_list).and_then(|values| {
                if is_async && values.first().and_then(SExpr::as_form_head) == Some("async") {
                    values.get(1).and_then(SExpr::as_list)
                } else if !is_async {
                    Some(values)
                } else {
                    None
                }
            });
            if !declaration.is_some_and(|values| {
                matches!(
                    values.first().and_then(SExpr::as_form_head),
                    Some("function" | "function*")
                ) && values.get(1).and_then(SExpr::as_atom) == Some(name.as_str())
            }) {
                result.hold = true;
            }
            statements.push(index);
        }
        // Anchor the winner at the first declaration's slot. Function
        // instantiation is independent of statement order, and this retains
        // the binding's original priority among distinct source spellings.
        if let (Some(first), Some(winner)) = (statements.first().copied(), statements.pop()) {
            result.function_anchors.push((first, winner));
        }
        result.earlier_functions.extend(statements);
    }
    result.earlier_functions.sort();
    result.function_anchors.sort();

    // Moving a var into the staged body block must not erase the native
    // early error for a conflicting lexical declaration in that body.
    let mut simple_catch_overlap = false;
    if !var_scopes.is_empty() || !result.functions.is_empty() {
        for (scope, pattern_path) in &plan.catch_pattern_scopes {
            if plan.scopes[scope.0].var_env != *body_scope
                || !var_scopes
                    .iter()
                    .any(|(_, source_scope)| scope_is_ancestor(&plan.scopes, *scope, *source_scope))
            {
                continue;
            }
            let catch_names = plan
                .bindings
                .iter()
                .filter(|binding| {
                    binding.owner == *scope
                        && binding
                            .sites
                            .iter()
                            .any(|site| site.starts_with(pattern_path))
                })
                .map(|binding| binding.raw.as_str())
                .collect::<Vec<_>>();
            let overlaps = catch_names.iter().any(|name| {
                var_scopes.iter().any(|(var_name, source_scope)| {
                    var_name == name && scope_is_ancestor(&plan.scopes, *scope, *source_scope)
                })
            });
            // A simple catch parameter permits a same-name var. Its initializer
            // still writes the catch binding at the original lexical site.
            // Destructured catch parameters retain the original early error.
            if overlaps {
                if sexpr_at_path(std::slice::from_ref(callable), pattern_path)
                    .is_some_and(SExpr::is_atom)
                {
                    simple_catch_overlap = true;
                } else {
                    result.hold = true;
                }
            }
        }
        for (scope, pattern_path) in &plan.lexical_declaration_sites {
            if plan.scopes[scope.0].var_env != *body_scope {
                continue;
            }
            let lexical_names = plan
                .bindings
                .iter()
                .filter(|binding| {
                    binding.owner == *scope
                        && binding
                            .sites
                            .iter()
                            .any(|site| site.starts_with(pattern_path))
                })
                .map(|binding| binding.raw.as_str())
                .collect::<Vec<_>>();
            if lexical_names.iter().any(|name| {
                var_scopes.iter().any(|(var_name, source_scope)| {
                    var_name == name && scope_is_ancestor(&plan.scopes, *scope, *source_scope)
                }) || (result.functions.iter().any(|function| function == name)
                    && scope_is_ancestor(&plan.scopes, *scope, *body_scope))
            }) {
                result.hold = true;
            }
        }
    }
    if has_duplicate_functions || simple_catch_overlap {
        // Seeding a distinct body var before a function can reverse which
        // source spelling keeps the preferred JS name. Keep the original
        // callable when that would make a function's observable name unstable.
        for (var_name, _) in &var_scopes {
            if result.functions.contains(var_name) {
                continue;
            }
            let key = crate::codegen::names::emitted_identifier_key(var_name);
            if result
                .functions
                .iter()
                .any(|function| crate::codegen::names::emitted_identifier_key(function) == key)
            {
                result.hold = true;
            }
        }
    }
    Ok(result)
}

#[derive(Debug)]
struct OpaqueObservation {
    scope: ScopeId,
    physical_name: String,
    span: Span,
    direct_eval: bool,
}

#[derive(Debug)]
struct EmbeddedIndex {
    start: usize,
    end: usize,
    occurrence: Vec<usize>,
}

#[derive(Debug)]
struct LabelBinding {
    raw: String,
    sites: Vec<Vec<usize>>,
    conflicts: HashSet<usize>,
}

#[derive(Debug)]
struct InlineExport {
    path: Vec<usize>,
    bindings: Vec<BindingId>,
}

#[derive(Debug)]
struct LiveExport {
    form_index: usize,
    specs: Vec<(usize, BindingId)>,
}

#[derive(Debug)]
struct BareExport {
    form_index: usize,
    binding: BindingId,
}

#[derive(Clone, Copy, Debug)]
enum ShorthandKind {
    ObjectValue,
    ObjectPattern,
    ObjectPatternDefault,
    Import,
}

#[derive(Debug)]
struct ShorthandItem {
    binding: BindingId,
    kind: ShorthandKind,
}

impl NamePlan {
    pub(super) fn build(forms: &[SExpr]) -> Result<Self, String> {
        let mut plan = Self::build_lexical(forms)?;
        plan.collect_inline_exports(forms);
        plan.collect_live_exports(forms);
        plan.collect_bare_exports(forms);
        plan.allocate_names();
        plan.allocate_label_names();
        plan.check_opaque_conflicts();
        Ok(plan)
    }

    fn build_lexical(forms: &[SExpr]) -> Result<Self, String> {
        let mut plan = Self::default();
        let module = plan.new_scope(None, None, None);
        plan.visit_sequence(forms, &[], 0, module)?;
        Ok(plan)
    }

    pub(super) fn diagnostic(&self) -> Option<&Diagnostic> {
        self.diagnostic.as_ref()
    }

    fn collect_inline_exports(&mut self, forms: &[SExpr]) {
        for (index, form) in forms.iter().enumerate() {
            let Some(values) = form.as_list() else {
                continue;
            };
            if values.first().and_then(SExpr::as_form_head) != Some("export") {
                continue;
            }
            let Some(declaration) = values.get(1).and_then(SExpr::as_list) else {
                continue;
            };
            let (declaration, declaration_path) =
                if declaration.first().and_then(SExpr::as_form_head) == Some("async") {
                    let Some(payload) = declaration.get(1).and_then(SExpr::as_list) else {
                        continue;
                    };
                    (payload, vec![index, 1, 1])
                } else {
                    (declaration, vec![index, 1])
                };
            let Some(head) = declaration.first().and_then(SExpr::as_form_head) else {
                continue;
            };
            if !matches!(
                head,
                "const" | "let" | "var" | "function" | "function*" | "class"
            ) {
                continue;
            }
            let names_path = child_path(&declaration_path, 1);
            let mut definitions: Vec<_> = self
                .resolved
                .iter()
                .filter_map(|(path, binding)| {
                    (path.starts_with(&names_path)
                        && self.roles.get(path) == Some(&OccurrenceRole::Definition))
                    .then_some((path.clone(), *binding))
                })
                .collect();
            definitions.sort_by(|left, right| left.0.cmp(&right.0));
            let mut bindings = Vec::new();
            for (_, binding) in definitions {
                if !bindings.contains(&binding) {
                    bindings.push(binding);
                }
            }
            if !bindings.is_empty() {
                self.inline_exports.push(InlineExport {
                    path: vec![index],
                    bindings,
                });
            }
        }
    }

    fn collect_live_exports(&mut self, forms: &[SExpr]) {
        for (form_index, form) in forms.iter().enumerate() {
            let Some(values) = form.as_list() else {
                continue;
            };
            if values.first().and_then(SExpr::as_form_head) != Some("export") {
                continue;
            }
            let Some(names) = values.get(1).and_then(SExpr::as_list) else {
                continue;
            };
            if names.first().and_then(SExpr::as_form_head) != Some("names") {
                continue;
            }
            let specs = names
                .iter()
                .enumerate()
                .skip(1)
                .filter_map(|(spec_index, spec)| {
                    if !spec.is_atom() {
                        return None;
                    }
                    let path = vec![form_index, 1, spec_index];
                    self.resolved
                        .get(&path)
                        .copied()
                        .map(|binding| (spec_index, binding))
                })
                .collect::<Vec<_>>();
            if !specs.is_empty() {
                self.live_exports.push(LiveExport { form_index, specs });
            }
        }
    }

    fn collect_bare_exports(&mut self, forms: &[SExpr]) {
        for (form_index, form) in forms.iter().enumerate() {
            let Some(values) = form.as_list() else {
                continue;
            };
            if values.first().and_then(SExpr::as_form_head) != Some("export") {
                continue;
            }
            if !values.get(1).is_some_and(SExpr::is_atom) {
                continue;
            }
            if let Some(binding) = self.resolved.get(&vec![form_index, 1]).copied() {
                self.bare_exports.push(BareExport {
                    form_index,
                    binding,
                });
            }
        }
    }

    #[cfg(test)]
    fn selected_for_raw(&self, raw: &str) -> Option<&String> {
        self.bindings
            .iter()
            .enumerate()
            .find(|(_, binding)| binding.raw == raw)
            .and_then(|(index, _)| self.renamed.get(&BindingId(index)))
    }

    fn couple(&mut self, left: BindingId, right: BindingId) {
        if left != right
            && !self.coupled.contains(&(left, right))
            && !self.coupled.contains(&(right, left))
        {
            self.coupled.push((left, right));
        }
    }

    fn remember_shorthand(&mut self, path: &[usize], kind: ShorthandKind) {
        let Some(binding) = self.resolved.get(path).copied() else {
            return;
        };
        self.shorthands
            .insert(path.to_vec(), ShorthandItem { binding, kind });
    }

    fn remember_pattern_default_shorthand(&mut self, item_path: &[usize], binding_path: &[usize]) {
        let Some(binding) = self.resolved.get(binding_path).copied() else {
            return;
        };
        self.shorthands.insert(
            item_path.to_vec(),
            ShorthandItem {
                binding,
                kind: ShorthandKind::ObjectPatternDefault,
            },
        );
    }

    fn new_scope(
        &mut self,
        parent: Option<ScopeId>,
        var_env: Option<ScopeId>,
        parameter_parent: Option<ScopeId>,
    ) -> ScopeId {
        let id = ScopeId(self.scopes.len());
        let inherited_var_env = parent.map_or(id, |parent| self.scopes[parent.0].var_env);
        let inherited_parameter_parent =
            parent.and_then(|parent| self.scopes[parent.0].parameter_parent);
        self.scopes.push(Scope {
            parent,
            var_env: var_env.unwrap_or(inherited_var_env),
            parameter_parent: parameter_parent.or(inherited_parameter_parent),
            bindings: HashMap::new(),
        });
        id
    }

    fn new_var_scope(&mut self, parent: ScopeId, parameter_parent: Option<ScopeId>) -> ScopeId {
        let id = ScopeId(self.scopes.len());
        self.scopes.push(Scope {
            parent: Some(parent),
            var_env: id,
            parameter_parent,
            bindings: HashMap::new(),
        });
        id
    }

    fn declare(&mut self, scope: ScopeId, raw: &str, path: &[usize]) -> BindingId {
        if let Some(id) = self.scopes[scope.0].bindings.get(raw).copied() {
            if !self.bindings[id.0].sites.contains(&path.to_vec()) {
                self.bindings[id.0].sites.push(path.to_vec());
            }
            self.resolved.insert(path.to_vec(), id);
            self.roles.insert(path.to_vec(), OccurrenceRole::Definition);
            return id;
        }
        let id = BindingId(self.bindings.len());
        self.bindings.push(Binding {
            raw: raw.to_owned(),
            owner: scope,
            sites: vec![path.to_vec()],
        });
        self.scopes[scope.0].bindings.insert(raw.to_owned(), id);
        self.resolved.insert(path.to_vec(), id);
        self.roles.insert(path.to_vec(), OccurrenceRole::Definition);
        id
    }

    fn declare_var(&mut self, scope: ScopeId, raw: &str, path: &[usize]) -> BindingId {
        let env = self.scopes[scope.0].var_env;
        if let Some(id) = self.scopes[env.0].bindings.get(raw).copied() {
            if !self.bindings[id.0].sites.contains(&path.to_vec()) {
                self.bindings[id.0].sites.push(path.to_vec());
            }
            self.resolved.insert(path.to_vec(), id);
            self.roles.insert(path.to_vec(), OccurrenceRole::Definition);
            return id;
        }
        if let Some(params) = self.scopes[env.0].parameter_parent {
            if let Some(parameter) = self.scopes[params.0].bindings.get(raw).copied() {
                // A parameter-default expression creates the writer's separate
                // body var environment. Keep a distinct identity, but couple
                // its emitted spelling to the parameter's implicit copy.
                let body_binding = self.declare(env, raw, path);
                self.couple(parameter, body_binding);
                self.parameter_body_var_ids.insert(parameter);
                return body_binding;
            }
        } else if let Some(parent) = self.scopes[env.0].parent
            && let Some(id) = self.scopes[parent.0].bindings.get(raw).copied()
        {
            // With simple parameters, JavaScript var redeclaration is the
            // parameter binding itself.
            if !self.bindings[id.0].sites.contains(&path.to_vec()) {
                self.bindings[id.0].sites.push(path.to_vec());
            }
            self.resolved.insert(path.to_vec(), id);
            self.roles.insert(path.to_vec(), OccurrenceRole::Definition);
            self.parameter_body_var_ids.insert(id);
            return id;
        }
        self.declare(env, raw, path)
    }

    fn declare_body_function(&mut self, scope: ScopeId, raw: &str, path: &[usize]) -> BindingId {
        if !self
            .body_function_declaration_sites
            .iter()
            .any(|(seen_scope, _, seen_path)| *seen_scope == scope && seen_path == path)
        {
            self.body_function_declaration_sites
                .push((scope, raw.to_owned(), path.to_vec()));
        }
        if self.scopes[scope.0].bindings.contains_key(raw) {
            return self.declare(scope, raw, path);
        }
        let env = self.scopes[scope.0].var_env;
        if env == scope {
            if let Some(params) = self.scopes[env.0].parameter_parent {
                if let Some(parameter) = self.scopes[params.0].bindings.get(raw).copied() {
                    let function_binding = self.declare(env, raw, path);
                    self.couple(parameter, function_binding);
                    self.parameter_body_var_ids.insert(parameter);
                    return function_binding;
                }
            } else if let Some(params) = self.scopes[env.0].parent
                && let Some(id) = self.scopes[params.0].bindings.get(raw).copied()
            {
                if !self.bindings[id.0].sites.contains(&path.to_vec()) {
                    self.bindings[id.0].sites.push(path.to_vec());
                }
                self.resolved.insert(path.to_vec(), id);
                self.roles.insert(path.to_vec(), OccurrenceRole::Definition);
                self.parameter_body_var_ids.insert(id);
                return id;
            }
        }
        self.declare(scope, raw, path)
    }

    fn lookup(&self, mut scope: ScopeId, raw: &str) -> Option<BindingId> {
        loop {
            if let Some(id) = self.scopes[scope.0].bindings.get(raw) {
                return Some(*id);
            }
            scope = self.scopes[scope.0].parent?;
        }
    }

    fn bindings_in_source_order(&self, scope: ScopeId) -> Vec<BindingId> {
        let mut bindings: Vec<_> = self.scopes[scope.0].bindings.values().copied().collect();
        bindings.sort_by(|left, right| {
            self.bindings[left.0]
                .sites
                .iter()
                .min()
                .cmp(&self.bindings[right.0].sites.iter().min())
        });
        bindings
    }

    fn visit_sequence(
        &mut self,
        forms: &[SExpr],
        prefix: &[usize],
        start_index: usize,
        scope: ScopeId,
    ) -> Result<(), String> {
        for (index, form) in forms.iter().enumerate() {
            let path = child_path(prefix, start_index + index);
            self.predeclare_direct(form, &path, scope)?;
        }
        for (index, form) in forms.iter().enumerate() {
            let path = child_path(prefix, start_index + index);
            self.predeclare_functions(form, &path, scope)?;
        }
        for (index, form) in forms.iter().enumerate() {
            let path = child_path(prefix, start_index + index);
            self.predeclare_vars(form, &path, scope)?;
        }
        for (index, form) in forms.iter().enumerate() {
            let path = child_path(prefix, start_index + index);
            self.visit_expr(form, &path, scope, true)?;
        }
        Ok(())
    }

    fn predeclare_direct_sequence(
        &mut self,
        forms: &[SExpr],
        prefix: &[usize],
        start: usize,
        scope: ScopeId,
    ) -> Result<(), String> {
        for (index, form) in forms.iter().enumerate() {
            self.predeclare_direct(form, &child_path(prefix, start + index), scope)?;
            self.predeclare_functions(form, &child_path(prefix, start + index), scope)?;
        }
        Ok(())
    }

    fn visit_body_block(
        &mut self,
        forms: &[SExpr],
        prefix: &[usize],
        start: usize,
        parent: ScopeId,
    ) -> Result<(), String> {
        let body_scope = self.new_scope(Some(parent), None, None);
        self.visit_sequence(forms, prefix, start, body_scope)
    }

    fn visit_try(&mut self, args: &[SExpr], path: &[usize], scope: ScopeId) -> Result<(), String> {
        let mut body = Vec::new();
        let mut catch = None;
        let mut finally = None;
        for (index, arg) in args.iter().enumerate() {
            if let Some(values) = arg.as_list() {
                match values.first().and_then(SExpr::as_atom) {
                    Some("catch") => {
                        catch = Some((index, values));
                        continue;
                    }
                    Some("finally") => {
                        finally = Some((index, values));
                        continue;
                    }
                    _ => {}
                }
            }
            body.push((index, arg));
        }
        let try_scope = self.new_scope(Some(scope), None, None);
        for (index, form) in &body {
            let form_path = child_path(path, index + 1);
            self.predeclare_direct(form, &form_path, try_scope)?;
            self.predeclare_functions(form, &form_path, try_scope)?;
        }
        for (index, form) in body {
            self.visit_expr(form, &child_path(path, index + 1), try_scope, true)?;
        }
        if let Some((index, clause)) = catch {
            let catch_scope = self.new_scope(Some(scope), None, None);
            let clause_path = child_path(path, index + 1);
            if let Some(binding) = clause.get(1) {
                let binding_path = child_path(&clause_path, 1);
                self.catch_pattern_paths.push(binding_path.clone());
                self.catch_pattern_scopes
                    .push((catch_scope, binding_path.clone()));
                self.collect_catch_pattern_defs(binding, &binding_path, catch_scope)?;
                self.visit_catch_pattern_defaults(binding, &binding_path, catch_scope)?;
            }
            let catch_body_scope = self.new_scope(Some(catch_scope), None, None);
            self.declaration_regions
                .push((catch_scope, catch_body_scope));
            self.visit_sequence(
                clause.get(2..).unwrap_or_default(),
                &clause_path,
                2,
                catch_body_scope,
            )?;
            let var_env = self.scopes[catch_body_scope.0].var_env;
            let catch_bindings = self.scopes[catch_scope.0]
                .bindings
                .iter()
                .map(|(raw, binding)| (raw.clone(), *binding))
                .collect::<Vec<_>>();
            for (raw, catch_binding) in catch_bindings {
                if let Some(var_binding) = self.scopes[var_env.0].bindings.get(&raw).copied() {
                    self.couple(catch_binding, var_binding);
                }
            }
        }
        if let Some((index, clause)) = finally {
            self.visit_body_block(
                clause.get(1..).unwrap_or_default(),
                &child_path(path, index + 1),
                1,
                scope,
            )?;
        }
        Ok(())
    }

    fn predeclare_direct(
        &mut self,
        form: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        let Some(values) = form.as_list() else {
            return Ok(());
        };
        let Some(head) = values.first().and_then(SExpr::as_form_head) else {
            return Ok(());
        };
        let args = &values[1..];
        match head {
            "export" => {
                if let Some(declaration) = args.first().and_then(SExpr::as_list)
                    && declaration.first().and_then(SExpr::as_form_head).is_some()
                {
                    self.predeclare_direct(&args[0], &child_path(path, 1), scope)?;
                }
            }
            "const" | "let" => {
                if let Some(pattern) = args.first() {
                    let name_path = child_path(path, 1);
                    self.lexical_declaration_sites
                        .push((scope, name_path.clone()));
                    self.collect_pattern_defs(pattern, &name_path, scope)?;
                }
            }
            "class" => {
                if let Some(name) = args.first().and_then(SExpr::as_atom) {
                    self.lexical_declaration_sites
                        .push((scope, child_path(path, 1)));
                    self.declare(scope, name, &child_path(path, 1));
                }
            }
            "import" => {
                if let Some(default) = args.get(1).filter(|item| item.is_atom()) {
                    self.declare(scope, default.as_atom().unwrap(), &child_path(path, 2));
                }
                let named_index = if args.get(1).is_some_and(SExpr::is_atom) {
                    2
                } else {
                    1
                };
                if let Some(specs) = args.get(named_index).and_then(SExpr::as_list) {
                    for (index, spec) in specs.iter().enumerate() {
                        let spec_path = child_path(&child_path(path, named_index + 1), index);
                        if let Some(parts) = spec.as_list()
                            && parts.first().and_then(SExpr::as_atom) == Some("alias")
                        {
                            if let Some(local) = parts.get(2).and_then(SExpr::as_atom) {
                                self.declare(scope, local, &child_path(&spec_path, 2));
                            }
                        } else if let Some(local) = spec.as_atom() {
                            self.declare(scope, local, &spec_path);
                        }
                    }
                }
            }
            "block" => {}
            _ => {}
        }
        Ok(())
    }

    fn predeclare_functions(
        &mut self,
        form: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        let Some(values) = form.as_list() else {
            return Ok(());
        };
        let Some(head) = values.first().and_then(SExpr::as_form_head) else {
            return Ok(());
        };
        let args = &values[1..];
        match head {
            "export" => {
                if args.first().and_then(SExpr::as_atom) == Some("default") {
                    if let Some(value) = args.get(1) {
                        self.predeclare_default_export(value, &child_path(path, 2), scope);
                    }
                } else if let Some(declaration) = args.first().and_then(SExpr::as_list)
                    && declaration.first().and_then(SExpr::as_form_head).is_some()
                {
                    self.predeclare_functions(&args[0], &child_path(path, 1), scope)?;
                }
            }
            "function" | "function*" if args.first().is_some_and(SExpr::is_atom) => {
                self.declare_body_function(scope, args[0].as_atom().unwrap(), &child_path(path, 1));
            }
            "async" => {
                if let Some(payload) = args.first().and_then(SExpr::as_list)
                    && let Some(kind) = payload.first().and_then(SExpr::as_atom)
                    && matches!(kind, "function" | "function*")
                    && let Some(name) = payload.get(1).filter(|item| item.is_atom())
                {
                    self.declare_body_function(
                        scope,
                        name.as_atom().unwrap(),
                        &child_path(&child_path(path, 1), 1),
                    );
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn predeclare_default_export(&mut self, value: &SExpr, path: &[usize], scope: ScopeId) {
        let Some(values) = value.as_list() else {
            return;
        };
        match values.first().and_then(SExpr::as_atom) {
            Some("class") => {
                if let Some(name) = values.get(1).and_then(SExpr::as_atom) {
                    self.declare(scope, name, &child_path(path, 1));
                }
            }
            Some("function" | "function*") => {
                if let Some(name) = values.get(1).and_then(SExpr::as_atom) {
                    self.declare_body_function(scope, name, &child_path(path, 1));
                }
            }
            Some("async") => {
                let Some(payload) = values.get(1).and_then(SExpr::as_list) else {
                    return;
                };
                if matches!(
                    payload.first().and_then(SExpr::as_atom),
                    Some("function" | "function*")
                ) && let Some(name) = payload.get(1).and_then(SExpr::as_atom)
                {
                    self.declare_body_function(scope, name, &child_path(&child_path(path, 1), 1));
                }
            }
            _ => {}
        }
    }

    fn predeclare_vars(
        &mut self,
        form: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        let Some(values) = form.as_list() else {
            return Ok(());
        };
        let Some(head) = values.first().and_then(SExpr::as_form_head) else {
            return Ok(());
        };
        match head {
            "export" => {
                if let Some(declaration) = values.get(1).and_then(SExpr::as_list)
                    && declaration.first().and_then(SExpr::as_form_head).is_some()
                {
                    self.predeclare_vars(&values[1], &child_path(path, 1), scope)?;
                }
            }
            "var" => {
                if let Some(pattern) = values.get(1) {
                    self.collect_var_defs(pattern, &child_path(path, 1), scope)?;
                }
            }
            "block" => self.predeclare_vars_sequence(&values[1..], path, 1, scope)?,
            "if" => {
                if values.len() < 3 {
                    return Ok(());
                }
                for (index, branch) in values.iter().enumerate().take(4).skip(2) {
                    let branch_path = child_path(path, index);
                    self.predeclare_vars_branch(branch, &branch_path, scope)?;
                }
            }
            "while" => {
                self.predeclare_vars_sequence(values.get(2..).unwrap_or_default(), path, 2, scope)?
            }
            "do-while" => {
                self.predeclare_vars_sequence(values.get(2..).unwrap_or_default(), path, 2, scope)?
            }
            "for" => {
                // emit_for ignores the complete form when any header clause
                // is absent; do not let an un-emitted initializer declare.
                if values.len() < 4 {
                    return Ok(());
                }
                if let Some(init) = values.get(1) {
                    self.predeclare_vars(init, &child_path(path, 1), scope)?;
                }
                self.predeclare_vars_sequence(values.get(4..).unwrap_or_default(), path, 4, scope)?
            }
            "for-of" | "for-in" | "for-await-of" => {
                self.predeclare_vars_sequence(values.get(3..).unwrap_or_default(), path, 3, scope)?
            }
            "switch" => {
                for (index, case) in values.iter().enumerate().skip(2) {
                    if let Some(items) = case.as_list() {
                        self.predeclare_vars_sequence(
                            items.get(1..).unwrap_or_default(),
                            &child_path(path, index),
                            1,
                            scope,
                        )?;
                    }
                }
            }
            "try" => {
                let mut catch = None;
                let mut finally = None;
                for (index, clause) in values.iter().enumerate().skip(1) {
                    match clause.as_list().and_then(|items| {
                        items
                            .first()
                            .and_then(SExpr::as_atom)
                            .map(|head| (head, items))
                    }) {
                        Some(("catch", items)) => catch = Some((index, items)),
                        Some(("finally", items)) => finally = Some((index, items)),
                        _ => self.predeclare_vars(clause, &child_path(path, index), scope)?,
                    }
                }
                if let Some((index, items)) = catch {
                    self.predeclare_vars_sequence(
                        items.get(2..).unwrap_or_default(),
                        &child_path(path, index),
                        2,
                        scope,
                    )?;
                }
                if let Some((index, items)) = finally {
                    self.predeclare_vars_sequence(
                        items.get(1..).unwrap_or_default(),
                        &child_path(path, index),
                        1,
                        scope,
                    )?;
                }
            }
            "label" => {
                if let Some(body) = values.get(2) {
                    self.predeclare_vars(body, &child_path(path, 2), scope)?;
                }
            }
            "function" | "function*" | "lambda" | "=>" | "async" => {}
            _ => {}
        }
        Ok(())
    }

    fn predeclare_vars_sequence(
        &mut self,
        forms: &[SExpr],
        prefix: &[usize],
        start_index: usize,
        scope: ScopeId,
    ) -> Result<(), String> {
        for (index, form) in forms.iter().enumerate() {
            self.predeclare_vars(form, &child_path(prefix, start_index + index), scope)?;
        }
        Ok(())
    }

    fn predeclare_vars_branch(
        &mut self,
        branch: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        if let Some(values) = branch.as_list()
            && values.first().and_then(SExpr::as_form_head) == Some("block")
        {
            self.predeclare_vars_sequence(&values[1..], path, 1, scope)?;
        } else {
            self.predeclare_vars(branch, path, scope)?;
        }
        Ok(())
    }

    fn visit_expr(
        &mut self,
        expr: &SExpr,
        path: &[usize],
        scope: ScopeId,
        statement: bool,
    ) -> Result<(), String> {
        match expr {
            SExpr::Atom(_) => {
                self.visit_atom(expr, path, scope, OccurrenceRole::Value);
                Ok(())
            }
            SExpr::List { values, .. } if values.is_empty() => Ok(()),
            SExpr::List { values, .. } => {
                let dispatch = values.first().and_then(SExpr::as_form_head);
                if let Some(head) = dispatch {
                    let args = &values[1..];
                    match head {
                        "const" | "let" | "var" => {
                            if head == "var"
                                && !self.var_declaration_sites.iter().any(
                                    |(env, _, seen_path, _)| {
                                        *env == self.scopes[scope.0].var_env && seen_path == path
                                    },
                                )
                            {
                                let position = if statement {
                                    VarDeclarationPosition::Statement
                                } else if self
                                    .for_initializer_paths
                                    .last()
                                    .is_some_and(|initializer| initializer == path)
                                {
                                    VarDeclarationPosition::ForInitializer
                                } else {
                                    VarDeclarationPosition::Expression
                                };
                                self.var_declaration_sites.push((
                                    self.scopes[scope.0].var_env,
                                    scope,
                                    path.to_vec(),
                                    position,
                                ));
                            }
                            if let Some(pattern) = args.first() {
                                self.visit_pattern_defaults(pattern, &child_path(path, 1), scope)?;
                            }
                            if let Some(init) = args.get(1) {
                                self.visit_expr(init, &child_path(path, 2), scope, false)?;
                            }
                        }
                        "block" => {
                            let block = self.new_scope(Some(scope), None, None);
                            self.visit_sequence(&values[1..], path, 1, block)?;
                        }
                        "function" | "function*" => {
                            self.visit_function(args, path, scope, statement, head == "function*")?;
                        }
                        "class" => self.visit_class(args, path, scope, statement)?,
                        "class-expr" => self.visit_class_expr(args, path, scope)?,
                        "lambda" | "=>" => {
                            self.visit_callable(args, path, scope, None, head == "lambda")?;
                        }
                        "async" => self.visit_async(args, path, scope, statement)?,
                        "if" => {
                            if args.is_empty() {
                                return Ok(());
                            }
                            // The writer emits the condition even when no arm is
                            // present; in that shape the generated `if` guards the
                            // following statement. Keep its lookup in the plan.
                            self.visit_expr(&args[0], &child_path(path, 1), scope, false)?;
                            for (index, branch) in args.iter().enumerate().take(3).skip(1) {
                                self.visit_branch(branch, &child_path(path, index + 1), scope)?;
                            }
                        }
                        "return" | "throw" => {
                            if let Some(value) = args.first() {
                                self.visit_expr(value, &child_path(path, 1), scope, false)?;
                            }
                        }
                        "await" => {
                            if let Some(value) = args.first() {
                                self.visit_expr(value, &child_path(path, 1), scope, false)?;
                            }
                        }
                        "yield" | "yield*" => {
                            if let Some(value) = args.first() {
                                self.visit_expr(value, &child_path(path, 1), scope, false)?;
                            }
                        }
                        "get" => {
                            if args.len() >= 2 {
                                self.visit_expr(&args[0], &child_path(path, 1), scope, false)?;
                                self.visit_expr(&args[1], &child_path(path, 2), scope, false)?;
                            }
                        }
                        "new" => {
                            if !args.is_empty() {
                                self.visit_all(args, path, 1, scope)?;
                            }
                        }
                        "." => {
                            if args.len() >= 2 {
                                self.visit_expr(&args[0], &child_path(path, 1), scope, false)?;
                                if args[1].is_atom() || args[1].as_keyword().is_some() {
                                    self.visit_method_slot(&args[1], &child_path(path, 2), scope);
                                } else {
                                    self.visit_expr(&args[1], &child_path(path, 2), scope, false)?;
                                }
                                self.visit_all(&args[2..], path, 3, scope)?;
                            }
                        }
                        "array" => {
                            for (index, item) in args.iter().enumerate() {
                                let item_path = child_path(path, index + 1);
                                if let Some(parts) = item.as_list()
                                    && parts.first().and_then(SExpr::as_atom) == Some("spread")
                                {
                                    if let Some(value) = parts.get(1) {
                                        self.visit_expr(
                                            value,
                                            &child_path(&item_path, 1),
                                            scope,
                                            false,
                                        )?;
                                    }
                                } else {
                                    self.visit_expr(item, &item_path, scope, false)?;
                                }
                            }
                        }
                        "object" => self.visit_object_values(args, path, scope)?,
                        "template" => self.visit_template(args, path, scope)?,
                        "tag" => self.visit_tag(args, path, scope)?,
                        "regex" | "debugger" => {}
                        "default" => {
                            if args.len() >= 2 {
                                self.visit_assignment_pattern(
                                    &args[0],
                                    &child_path(path, 1),
                                    scope,
                                )?;
                                self.visit_expr(&args[1], &child_path(path, 2), scope, false)?;
                            }
                        }
                        "rest" => {
                            if let Some(pattern) = args.first() {
                                self.visit_assignment_pattern(
                                    pattern,
                                    &child_path(path, 1),
                                    scope,
                                )?;
                            }
                        }
                        "alias" => {
                            if args.len() >= 2 {
                                self.visit_assignment_pattern(
                                    &args[1],
                                    &child_path(path, 2),
                                    scope,
                                )?;
                                if let Some(default) = args.get(2) {
                                    self.visit_expr(default, &child_path(path, 3), scope, false)?;
                                }
                            }
                        }
                        "dynamic-import" => {
                            if let Some(module) = args.first() {
                                self.visit_expr(module, &child_path(path, 1), scope, false)?;
                            }
                        }
                        "export" => self.visit_export(args, path, scope)?,
                        "while" => {
                            if let Some(test) = args.first() {
                                self.visit_expr(test, &child_path(path, 1), scope, false)?;
                            }
                            self.visit_body_block(
                                args.get(1..).unwrap_or_default(),
                                path,
                                2,
                                scope,
                            )?;
                        }
                        "do-while" => {
                            if let Some(test) = args.first() {
                                self.visit_expr(test, &child_path(path, 1), scope, false)?;
                            }
                            self.visit_body_block(
                                args.get(1..).unwrap_or_default(),
                                path,
                                2,
                                scope,
                            )?;
                        }
                        "for" => {
                            if args.len() >= 3 {
                                let loop_scope = self.new_scope(Some(scope), None, None);
                                if let Some(init) = args.first() {
                                    let init_path = child_path(path, 1);
                                    self.predeclare_direct(init, &init_path, loop_scope)?;
                                    self.for_initializer_paths.push(init_path.clone());
                                    let result =
                                        self.visit_expr(init, &init_path, loop_scope, false);
                                    self.for_initializer_paths.pop();
                                    result?;
                                }
                                for (index, clause) in args.iter().enumerate().take(3).skip(1) {
                                    self.visit_expr(
                                        clause,
                                        &child_path(path, index + 1),
                                        loop_scope,
                                        false,
                                    )?;
                                }
                                self.visit_body_block(
                                    args.get(3..).unwrap_or_default(),
                                    path,
                                    4,
                                    loop_scope,
                                )?;
                            }
                        }
                        "for-of" | "for-in" | "for-await-of" => {
                            if args.len() >= 2 {
                                let loop_scope = self.new_scope(Some(scope), None, None);
                                self.lexical_declaration_sites
                                    .push((loop_scope, child_path(path, 1)));
                                self.collect_pattern_defs(
                                    &args[0],
                                    &child_path(path, 1),
                                    loop_scope,
                                )?;
                                self.visit_pattern_defaults(
                                    &args[0],
                                    &child_path(path, 1),
                                    loop_scope,
                                )?;
                                self.visit_expr(&args[1], &child_path(path, 2), loop_scope, false)?;
                                self.visit_body_block(
                                    args.get(2..).unwrap_or_default(),
                                    path,
                                    3,
                                    loop_scope,
                                )?;
                            }
                        }
                        "switch" => {
                            if let Some(discriminant) = args.first() {
                                self.visit_expr(discriminant, &child_path(path, 1), scope, false)?;
                            }
                            let switch_scope = self.new_scope(Some(scope), None, None);
                            for (index, case) in args.iter().enumerate().skip(1) {
                                if let Some(items) = case.as_list() {
                                    self.predeclare_direct_sequence(
                                        items.get(1..).unwrap_or_default(),
                                        &child_path(path, index + 1),
                                        1,
                                        switch_scope,
                                    )?;
                                }
                            }
                            for (index, case) in args.iter().enumerate().skip(1) {
                                if let Some(items) = case.as_list() {
                                    if let Some(test) = items
                                        .first()
                                        .filter(|test| test.as_atom() != Some("default"))
                                    {
                                        self.visit_expr(
                                            test,
                                            &child_path(&child_path(path, index + 1), 0),
                                            switch_scope,
                                            false,
                                        )?;
                                    }
                                    self.visit_sequence(
                                        items.get(1..).unwrap_or_default(),
                                        &child_path(path, index + 1),
                                        1,
                                        switch_scope,
                                    )?;
                                }
                            }
                        }
                        "try" => self.visit_try(args, path, scope)?,
                        "break" | "continue" => {
                            if let Some(name) = args.first().and_then(SExpr::as_atom)
                                && let Some(index) = self
                                    .active_labels
                                    .iter()
                                    .skip(self.label_boundaries.last().copied().unwrap_or(0))
                                    .rev()
                                    .copied()
                                    .find(|index| self.labels[*index].raw == name)
                            {
                                let path = child_path(path, 1);
                                self.labels[index].sites.push(path);
                            }
                        }
                        "label" => {
                            if let (Some(name), Some(body)) =
                                (args.first().and_then(SExpr::as_atom), args.get(1))
                            {
                                let index = self.labels.len();
                                let physical = crate::codegen::names::emitted_identifier_key(name);
                                let conflicts = self
                                    .active_labels
                                    .iter()
                                    .skip(self.label_boundaries.last().copied().unwrap_or(0))
                                    .copied()
                                    .filter(|active| {
                                        crate::codegen::names::emitted_identifier_key(
                                            &self.labels[*active].raw,
                                        ) == physical
                                    })
                                    .collect();
                                let def_path = child_path(path, 1);
                                self.labels.push(LabelBinding {
                                    raw: name.to_owned(),
                                    sites: vec![def_path.clone()],
                                    conflicts,
                                });
                                self.active_labels.push(index);
                                self.visit_expr(body, &child_path(path, 2), scope, true)?;
                                self.active_labels.pop();
                            }
                        }
                        "import" => self.visit_import(args, path, scope)?,
                        "spread" => {
                            if let Some(value) = args.first() {
                                self.visit_expr(value, &child_path(path, 1), scope, false)?;
                            }
                        }
                        "?" => {
                            if args.len() >= 3 {
                                for (index, value) in args.iter().enumerate().take(3) {
                                    self.visit_expr(
                                        value,
                                        &child_path(path, index + 1),
                                        scope,
                                        false,
                                    )?;
                                }
                            }
                        }
                        "=" => {
                            if args.len() >= 2 {
                                self.visit_assignment_pattern(
                                    &args[0],
                                    &child_path(path, 1),
                                    scope,
                                )?;
                                self.visit_expr(&args[1], &child_path(path, 2), scope, false)?;
                            }
                        }
                        "+=" | "-=" | "*=" | "/=" | "%=" | "**=" | "<<=" | ">>=" | ">>>="
                        | "&=" | "|=" | "^=" | "&&=" | "||=" | "??=" => {
                            if args.len() >= 2 {
                                for (index, value) in args.iter().enumerate().take(2) {
                                    self.visit_expr(
                                        value,
                                        &child_path(path, index + 1),
                                        scope,
                                        false,
                                    )?;
                                }
                            }
                        }
                        "++" | "--" | "!" | "~" | "typeof" | "void" | "delete" => {
                            if let Some(value) = args.first() {
                                self.visit_expr(value, &child_path(path, 1), scope, false)?;
                            }
                        }
                        "+" | "-" | "*" | "/" | "%" | "**" | "===" | "!==" | "==" | "!=" | "<"
                        | ">" | "<=" | ">=" | "&&" | "||" | "??" | "&" | "|" | "^" | "<<"
                        | ">>" | ">>>" | "in" | "instanceof" | "seq" => {
                            self.visit_all(args, path, 1, scope)?;
                        }
                        _ if crate::codegen::emit::RAW_WRITER_STRUCTURAL_HEADS.contains(&head) => {
                            return Err(format!(
                                "unsupported structural role `{head}` at {path:?}"
                            ));
                        }
                        _ => {
                            // Unknown heads are ordinary calls in the live writer.
                            self.record_direct_eval(&values[0], expr, path, scope);
                            self.visit_callee(&values[0], &child_path(path, 0), scope)?;
                            self.visit_all(args, path, 1, scope)?;
                        }
                    }
                } else {
                    // Resolution-aware dispatch already selected the call path.
                    self.record_direct_eval(&values[0], expr, path, scope);
                    self.visit_callee(&values[0], &child_path(path, 0), scope)?;
                    self.visit_all(&values[1..], path, 1, scope)?;
                }
                Ok(())
            }
            SExpr::Cons { .. }
            | SExpr::Keyword { .. }
            | SExpr::String { .. }
            | SExpr::Number { .. }
            | SExpr::Bool { .. }
            | SExpr::Null { .. } => Ok(()),
        }
    }

    fn visit_template(
        &mut self,
        args: &[SExpr],
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        let is_icu = args
            .first()
            .is_some_and(|first| matches!(first, SExpr::String { .. }))
            && (args.len() == 1
                || args
                    .get(1)
                    .is_some_and(|value| value.as_keyword().is_some()));
        if is_icu {
            for index in (2..args.len()).step_by(2) {
                self.visit_expr(&args[index], &child_path(path, index + 1), scope, false)?;
            }
        } else {
            self.visit_all(args, path, 1, scope)?;
        }
        Ok(())
    }

    fn visit_tag(&mut self, args: &[SExpr], path: &[usize], scope: ScopeId) -> Result<(), String> {
        if args.len() < 2 {
            return Ok(());
        }
        if let Some(tag) = args.first() {
            self.visit_expr(tag, &child_path(path, 1), scope, false)?;
        }
        if let Some(template) = args.get(1) {
            if let Some(values) = template.as_list()
                && values.first().and_then(SExpr::as_atom) == Some("template")
            {
                self.visit_template(&values[1..], &child_path(path, 2), scope)?;
            } else {
                self.visit_expr(template, &child_path(path, 2), scope, false)?;
            }
        }
        Ok(())
    }

    fn visit_assignment_pattern(
        &mut self,
        pattern: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        if pattern.is_atom() {
            self.visit_atom(pattern, path, scope, OccurrenceRole::Value);
            return Ok(());
        }
        let Some(values) = pattern.as_list() else {
            return Ok(());
        };
        match values.first().and_then(SExpr::as_atom) {
            Some("object") => {
                for (index, item) in values.iter().enumerate().skip(1) {
                    let item_path = child_path(path, index);
                    if item.is_atom() {
                        self.visit_atom(item, &item_path, scope, OccurrenceRole::Value);
                        self.remember_shorthand(&item_path, ShorthandKind::ObjectPattern);
                        continue;
                    }
                    let Some(parts) = item.as_list() else {
                        continue;
                    };
                    match parts.first().and_then(SExpr::as_atom) {
                        Some("alias") if parts.len() >= 3 => {
                            self.visit_assignment_pattern(
                                &parts[2],
                                &child_path(&item_path, 2),
                                scope,
                            )?;
                            if let Some(default) = parts.get(3) {
                                self.visit_expr(default, &child_path(&item_path, 3), scope, false)?;
                            }
                        }
                        Some("default") if parts.len() >= 3 => {
                            self.visit_assignment_pattern(
                                &parts[1],
                                &child_path(&item_path, 1),
                                scope,
                            )?;
                            if parts[1].is_atom() {
                                self.remember_pattern_default_shorthand(
                                    &item_path,
                                    &child_path(&item_path, 1),
                                );
                            }
                            self.visit_expr(&parts[2], &child_path(&item_path, 2), scope, false)?;
                        }
                        Some("rest" | "spread") if parts.len() >= 2 => {
                            self.visit_assignment_pattern(
                                &parts[1],
                                &child_path(&item_path, 1),
                                scope,
                            )?;
                        }
                        _ => {
                            return Err(format!(
                                "unsupported assignment object pattern at {item_path:?}"
                            ));
                        }
                    }
                }
            }
            Some("array") => {
                for (index, item) in values.iter().enumerate().skip(1) {
                    if item.as_atom() != Some("_") {
                        self.visit_assignment_pattern(item, &child_path(path, index), scope)?;
                    }
                }
            }
            Some("default") if values.len() >= 3 => {
                self.visit_assignment_pattern(&values[1], &child_path(path, 1), scope)?;
                self.visit_expr(&values[2], &child_path(path, 2), scope, false)?;
            }
            Some("rest" | "spread") if values.len() >= 2 => {
                self.visit_assignment_pattern(&values[1], &child_path(path, 1), scope)?;
            }
            Some("alias") if values.len() >= 3 => {
                self.visit_assignment_pattern(&values[2], &child_path(path, 2), scope)?;
                if let Some(default) = values.get(3) {
                    self.visit_expr(default, &child_path(path, 3), scope, false)?;
                }
            }
            _ => self.visit_expr(pattern, path, scope, false)?,
        }
        Ok(())
    }

    fn visit_callee(
        &mut self,
        callee: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        if callee.is_atom() {
            self.visit_atom(callee, path, scope, OccurrenceRole::Callee);
            Ok(())
        } else {
            self.visit_expr(callee, path, scope, false)
        }
    }

    fn record_direct_eval(
        &mut self,
        callee: &SExpr,
        expr: &SExpr,
        _path: &[usize],
        scope: ScopeId,
    ) {
        let Some(raw) = callee.as_atom() else { return };
        let eval_key = crate::codegen::names::emitted_identifier_key("eval");
        if crate::codegen::names::emitted_identifier_key(raw) == eval_key
            && self.lookup(scope, raw).is_none()
        {
            self.opaque.push(OpaqueObservation {
                scope,
                physical_name: String::new(),
                span: expr.span(),
                direct_eval: true,
            });
        }
    }

    fn visit_object_values(
        &mut self,
        args: &[SExpr],
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        for (index, item) in args.iter().enumerate() {
            let item_path = child_path(path, index + 1);
            if item.is_atom() {
                self.visit_atom(item, &item_path, scope, OccurrenceRole::Value);
                self.remember_shorthand(&item_path, ShorthandKind::ObjectValue);
            } else if let Some(parts) = item.as_list() {
                if parts.first().and_then(SExpr::as_atom) == Some("spread") {
                    if let Some(value) = parts.get(1) {
                        self.visit_expr(value, &child_path(&item_path, 1), scope, false)?;
                    }
                } else if let Some(key) = parts.first() {
                    // The object writer emits the property expression and,
                    // when present, the value expression. Computed marker
                    // syntax is structural and only its operand is executable.
                    let key_path = child_path(&item_path, 0);
                    if let Some(key_parts) = key.as_list()
                        && key_parts.first().and_then(SExpr::as_atom) == Some("computed")
                    {
                        if let Some(value) = key_parts.get(1) {
                            self.visit_expr(value, &child_path(&key_path, 1), scope, false)?;
                        }
                    } else if !key.is_atom() {
                        // An explicit atom in property position is data. The
                        // live object writer emits it as a key without source
                        // binding lookup; only computed keys and values run as
                        // expressions.
                        self.visit_expr(key, &key_path, scope, false)?;
                    }
                    if let Some(value) = parts.get(1) {
                        self.visit_expr(value, &child_path(&item_path, 1), scope, false)?;
                    }
                }
            } else {
                self.visit_expr(item, &item_path, scope, false)?;
            }
        }
        Ok(())
    }

    fn visit_import(
        &mut self,
        args: &[SExpr],
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        if let Some(module) = args.first() {
            self.visit_expr(module, &child_path(path, 1), scope, false)?;
        }
        if args.get(1).is_some_and(SExpr::is_atom) {
            self.visit_atom(
                &args[1],
                &child_path(path, 2),
                scope,
                OccurrenceRole::Definition,
            );
        }
        let named_index = if args.get(1).is_some_and(SExpr::is_atom) {
            2
        } else {
            1
        };
        if let Some(specs) = args.get(named_index).and_then(SExpr::as_list) {
            let specs_path = child_path(path, named_index + 1);
            for (index, spec) in specs.iter().enumerate() {
                let spec_path = child_path(&specs_path, index);
                if let Some(parts) = spec.as_list()
                    && parts.first().and_then(SExpr::as_atom) == Some("alias")
                {
                    // Original/exported name is a property; local alias is a binding.
                    if let Some(local) = parts.get(2) {
                        self.visit_atom(
                            local,
                            &child_path(&spec_path, 2),
                            scope,
                            OccurrenceRole::Definition,
                        );
                    }
                } else if spec.is_atom() {
                    self.visit_atom(spec, &spec_path, scope, OccurrenceRole::Definition);
                    self.remember_shorthand(&spec_path, ShorthandKind::Import);
                }
            }
        }
        Ok(())
    }

    fn visit_class(
        &mut self,
        args: &[SExpr],
        path: &[usize],
        scope: ScopeId,
        _statement: bool,
    ) -> Result<(), String> {
        if args.first().is_some_and(SExpr::is_atom) {
            self.visit_atom(
                &args[0],
                &child_path(path, 1),
                scope,
                OccurrenceRole::Definition,
            );
        }
        if let Some(superclass) = args
            .get(1)
            .and_then(SExpr::as_list)
            .and_then(|items| items.first())
        {
            self.visit_expr(
                superclass,
                &child_path(&child_path(path, 2), 0),
                scope,
                false,
            )?;
        }
        for (index, member) in args.iter().enumerate().skip(2) {
            self.visit_class_member(member, &child_path(path, index + 1), scope)?;
        }
        Ok(())
    }

    fn visit_class_expr(
        &mut self,
        args: &[SExpr],
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        if let Some(superclass) = args
            .first()
            .and_then(SExpr::as_list)
            .and_then(|items| items.first())
        {
            self.visit_expr(
                superclass,
                &child_path(&child_path(path, 1), 0),
                scope,
                false,
            )?;
        }
        for (index, member) in args.iter().enumerate().skip(1) {
            self.visit_class_member(member, &child_path(path, index + 1), scope)?;
        }
        Ok(())
    }

    fn visit_class_member(
        &mut self,
        member: &SExpr,
        path: &[usize],
        outer: ScopeId,
    ) -> Result<(), String> {
        let Some(values) = member.as_list() else {
            return Ok(());
        };
        let Some(head) = values.first().and_then(SExpr::as_atom) else {
            return Ok(());
        };
        match head {
            "static" | "async" => {
                if let Some(inner) = values.get(1) {
                    self.visit_class_member(inner, &child_path(path, 1), outer)?;
                }
            }
            "field" => {
                if let Some(value) = values.get(2) {
                    self.visit_expr(value, &child_path(path, 2), outer, false)?;
                }
                if let Some(name) = values.get(1).and_then(SExpr::as_list)
                    && name.first().and_then(SExpr::as_atom) == Some("computed")
                    && let Some(expr) = name.get(1)
                {
                    self.visit_expr(expr, &child_path(&child_path(path, 1), 1), outer, false)?;
                }
            }
            "get" | "set" => {
                self.visit_class_method(values, path, outer, 2, 3)?;
            }
            "constructor" => {
                self.visit_class_method(values, path, outer, 1, 2)?;
            }
            _ => self.visit_class_method(values, path, outer, 1, 2)?,
        }
        Ok(())
    }

    fn visit_class_method(
        &mut self,
        values: &[SExpr],
        path: &[usize],
        outer: ScopeId,
        params_index: usize,
        body_index: usize,
    ) -> Result<(), String> {
        let params_scope = self.new_scope(Some(outer), None, None);
        if let Some(params) = values.get(params_index) {
            self.collect_param_defs(params, &child_path(path, params_index), params_scope)?;
            self.visit_param_defaults(params, &child_path(path, params_index), params_scope)?;
        }
        let body_scope = self.new_var_scope(params_scope, None);
        self.declaration_regions.push((params_scope, body_scope));
        self.label_boundaries.push(self.active_labels.len());
        let result = self.visit_sequence(
            values.get(body_index..).unwrap_or_default(),
            path,
            body_index,
            body_scope,
        );
        self.label_boundaries.pop();
        result
    }

    fn visit_export(
        &mut self,
        args: &[SExpr],
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        let Some(first) = args.first() else {
            return Ok(());
        };
        if first.as_atom() == Some("default") {
            if let Some(value) = args.get(1) {
                let declaration = named_default_export(value);
                self.visit_expr(value, &child_path(path, 2), scope, declaration)?;
            }
            return Ok(());
        }
        if let Some(values) = first.as_list()
            && values.first().and_then(SExpr::as_atom) == Some("names")
        {
            for (index, spec) in values.iter().enumerate().skip(1) {
                let spec_path = child_path(&child_path(path, 1), index);
                if let Some(parts) = spec.as_list()
                    && parts.first().and_then(SExpr::as_atom) == Some("alias")
                    && parts.len() >= 3
                {
                    self.visit_expr(&parts[1], &child_path(&spec_path, 1), scope, false)?;
                } else {
                    self.visit_expr(spec, &spec_path, scope, false)?;
                }
            }
            return Ok(());
        }
        if let Some(values) = first.as_list()
            && values.first().and_then(SExpr::as_form_head).is_some()
        {
            self.visit_expr(first, &child_path(path, 1), scope, true)?;
            return Ok(());
        }
        if first.is_atom() {
            self.visit_expr(first, &child_path(path, 1), scope, false)?;
        }
        Ok(())
    }

    fn visit_async(
        &mut self,
        args: &[SExpr],
        path: &[usize],
        scope: ScopeId,
        statement: bool,
    ) -> Result<(), String> {
        let Some(payload) = args.first() else {
            return Ok(());
        };
        let payload_path = child_path(path, 1);
        if let Some(values) = payload.as_list()
            && let Some(raw_head) = values.first().and_then(SExpr::as_atom)
            && matches!(raw_head, "=>" | "lambda" | "function" | "function*")
        {
            let payload_args = &values[1..];
            if matches!(raw_head, "function" | "function*") {
                self.visit_function(
                    payload_args,
                    &payload_path,
                    scope,
                    statement,
                    raw_head == "function*",
                )?;
            } else {
                self.visit_callable(
                    payload_args,
                    &payload_path,
                    scope,
                    None,
                    raw_head == "lambda",
                )?;
            }
        } else {
            self.visit_expr(payload, &payload_path, scope, false)?;
        }
        Ok(())
    }

    fn visit_function(
        &mut self,
        args: &[SExpr],
        path: &[usize],
        outer: ScopeId,
        declaration: bool,
        generator: bool,
    ) -> Result<(), String> {
        let anonymous_generator = generator && args.first().is_some_and(SExpr::is_list);
        let (name_index, params_index, body_index) = if anonymous_generator {
            (None, Some(0), 1)
        } else {
            let name_index = args.first().filter(|item| item.is_atom()).map(|_| 0);
            let params_index = if name_index.is_some() { 1 } else { 0 };
            (
                name_index,
                args.get(params_index).map(|_| params_index),
                params_index + 1,
            )
        };
        let mut inner = outer;
        if let Some(index) = name_index {
            let name = args[index].as_atom().unwrap();
            if declaration {
                self.declare_body_function(outer, name, &child_path(path, index + 1));
            } else {
                inner = self.new_scope(Some(outer), None, None);
                self.declare(inner, name, &child_path(path, index + 1));
            }
        }
        let param_scope = self.new_scope(Some(inner), None, None);
        let mut has_parameter_expression = false;
        if let Some(index) = params_index {
            self.collect_param_defs(&args[index], &child_path(path, index + 1), param_scope)?;
            has_parameter_expression =
                self.visit_param_defaults(&args[index], &child_path(path, index + 1), param_scope)?;
        }
        let body_scope =
            self.new_var_scope(param_scope, has_parameter_expression.then_some(param_scope));
        self.callable_regions
            .insert(path.to_vec(), (param_scope, body_scope));
        self.declaration_regions.push((param_scope, body_scope));
        let body = args.get(body_index..).unwrap_or_default();
        self.label_boundaries.push(self.active_labels.len());
        let result = self.visit_sequence(body, path, body_index + 1, body_scope);
        self.label_boundaries.pop();
        result
    }

    fn visit_callable(
        &mut self,
        args: &[SExpr],
        path: &[usize],
        outer: ScopeId,
        _name: Option<&str>,
        arrow: bool,
    ) -> Result<(), String> {
        let param_scope = self.new_scope(Some(outer), None, None);
        let mut has_parameter_expression = false;
        if let Some(params) = args.first() {
            self.collect_param_defs(params, &child_path(path, 1), param_scope)?;
            has_parameter_expression =
                self.visit_param_defaults(params, &child_path(path, 1), param_scope)?;
        }
        let body_scope =
            self.new_var_scope(param_scope, has_parameter_expression.then_some(param_scope));
        self.callable_regions
            .insert(path.to_vec(), (param_scope, body_scope));
        self.declaration_regions.push((param_scope, body_scope));
        let body = args.get(1..).unwrap_or_default();
        self.label_boundaries.push(self.active_labels.len());
        let result = if arrow
            && body.len() == 1
            && body[0]
                .as_list()
                .is_some_and(|values| values.first().and_then(SExpr::as_form_head) == Some("block"))
        {
            let block = body[0].as_list().unwrap();
            self.visit_sequence(&block[1..], &child_path(path, 2), 1, body_scope)
        } else if arrow && body.len() == 1 {
            self.visit_expr(&body[0], &child_path(path, 2), body_scope, false)
        } else {
            self.visit_sequence(body, path, 2, body_scope)
        };
        self.label_boundaries.pop();
        result
    }

    fn collect_param_defs(
        &mut self,
        params: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        let Some(items) = params.as_list() else {
            return Err(format!("unsupported parameter shape at {path:?}"));
        };
        for (index, param) in items.iter().enumerate() {
            let param_path = child_path(path, index);
            self.collect_pattern_defs(param, &param_path, scope)?;
        }
        Ok(())
    }

    fn collect_pattern_defs(
        &mut self,
        pattern: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        if let Some(raw) = pattern.as_atom() {
            self.declare(scope, raw, path);
            return Ok(());
        }
        let Some(values) = pattern.as_list() else {
            return Err(format!("unsupported binding pattern at {path:?}"));
        };
        let Some(head) = values.first().and_then(SExpr::as_atom) else {
            return Err(format!("unsupported binding pattern at {path:?}"));
        };
        match head {
            "default" if values.len() >= 3 => {
                self.collect_pattern_defs(&values[1], &child_path(path, 1), scope)
            }
            "default" => Ok(()),
            "rest" | "spread" if values.len() >= 2 => {
                self.collect_pattern_defs(&values[1], &child_path(path, 1), scope)
            }
            "alias" if values.len() >= 3 => {
                self.collect_pattern_defs(&values[2], &child_path(path, 2), scope)
            }
            "array" => {
                for (index, item) in values.iter().enumerate().skip(1) {
                    if item.as_atom() == Some("_") {
                        continue;
                    }
                    self.collect_pattern_defs(item, &child_path(path, index), scope)?;
                }
                Ok(())
            }
            "object" => {
                for (index, item) in values.iter().enumerate().skip(1) {
                    let item_path = child_path(path, index);
                    if item.is_atom() {
                        self.collect_pattern_defs(item, &item_path, scope)?;
                        self.remember_shorthand(&item_path, ShorthandKind::ObjectPattern);
                        continue;
                    }
                    let Some(parts) = item.as_list() else {
                        continue;
                    };
                    match parts.first().and_then(SExpr::as_atom) {
                        Some("default") if parts.len() >= 3 => {
                            self.collect_pattern_defs(
                                &parts[1],
                                &child_path(&item_path, 1),
                                scope,
                            )?;
                            if parts[1].is_atom() {
                                self.remember_pattern_default_shorthand(
                                    &item_path,
                                    &child_path(&item_path, 1),
                                );
                            }
                        }
                        Some("rest" | "spread") if parts.len() >= 2 => {
                            self.collect_pattern_defs(
                                &parts[1],
                                &child_path(&item_path, 1),
                                scope,
                            )?;
                        }
                        Some("alias") if parts.len() >= 3 => {
                            self.collect_pattern_defs(
                                &parts[2],
                                &child_path(&item_path, 2),
                                scope,
                            )?;
                        }
                        // Incomplete known markers and unknown legacy pattern
                        // members are writer-owned syntax. Preserve them so
                        // the actual pattern emitter can keep its diagnostics.
                        _ => {}
                    }
                }
                Ok(())
            }
            _ => Err(format!("unsupported binding pattern `{head}` at {path:?}")),
        }
    }

    fn collect_catch_pattern_defs(
        &mut self,
        pattern: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        if let Some(raw) = pattern.as_atom() {
            self.declare(scope, raw, path);
            return Ok(());
        }
        let Some(values) = pattern.as_list() else {
            return Err(format!("unsupported catch binding at {path:?}"));
        };
        match values.first().and_then(SExpr::as_atom) {
            Some("array") => {
                for (index, item) in values.iter().enumerate().skip(1) {
                    if item.as_atom() != Some("_") {
                        self.collect_catch_pattern_defs(item, &child_path(path, index), scope)?;
                    }
                }
                Ok(())
            }
            Some("object") => {
                for (index, item) in values.iter().enumerate().skip(1) {
                    let item_path = child_path(path, index);
                    if item.is_atom() {
                        self.declare(scope, item.as_atom().unwrap_or_default(), &item_path);
                        self.remember_shorthand(&item_path, ShorthandKind::ObjectPattern);
                        continue;
                    }
                    let Some(parts) = item.as_list() else {
                        continue;
                    };
                    if parts.first().and_then(SExpr::as_atom) == Some("spread") {
                        if let Some(value) = parts.get(1) {
                            self.collect_catch_pattern_defs(
                                value,
                                &child_path(&item_path, 1),
                                scope,
                            )?;
                        }
                        continue;
                    }
                    if parts.len() < 2 {
                        continue;
                    }
                    // The historical catch writer consumes key/value pairs as
                    // raw object-pattern syntax, unlike emit_params' alias form.
                    self.collect_catch_pattern_value(&parts[1], &child_path(&item_path, 1), scope)?;
                }
                Ok(())
            }
            Some("default") if values.len() >= 3 => {
                self.ordinary_pattern_paths.push(child_path(path, 1));
                self.collect_pattern_defs(&values[1], &child_path(path, 1), scope)
            }
            Some("default") => Ok(()),
            Some("spread") if values.len() >= 2 => {
                self.collect_catch_pattern_defs(&values[1], &child_path(path, 1), scope)
            }
            Some("rest") if values.len() >= 2 => {
                self.ordinary_pattern_paths.push(child_path(path, 1));
                self.collect_pattern_defs(&values[1], &child_path(path, 1), scope)
            }
            Some("alias") if values.len() >= 3 => {
                self.ordinary_pattern_paths.push(child_path(path, 2));
                self.collect_pattern_defs(&values[2], &child_path(path, 2), scope)
            }
            _ => self.collect_pattern_defs(pattern, path, scope),
        }
    }

    fn collect_catch_pattern_value(
        &mut self,
        value: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        let Some(values) = value.as_list() else {
            return self.collect_catch_pattern_defs(value, path, scope);
        };
        match values.first().and_then(SExpr::as_atom) {
            Some("default" | "rest" | "spread" | "alias") => {
                if values.first().and_then(SExpr::as_atom) == Some("spread") {
                    self.collect_catch_pattern_defs(value, path, scope)
                } else {
                    self.ordinary_pattern_paths.push(path.to_vec());
                    self.collect_pattern_defs(value, path, scope)
                }
            }
            Some("object" | "array") => self.collect_catch_pattern_defs(value, path, scope),
            _ => self.collect_pattern_defs(value, path, scope),
        }
    }

    fn visit_catch_pattern_value_defaults(
        &mut self,
        value: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        let head = value
            .as_list()
            .and_then(|values| values.first())
            .and_then(SExpr::as_atom);
        match head {
            Some("default" | "rest" | "alias") => {
                self.visit_pattern_defaults(value, path, scope).map(|_| ())
            }
            Some("object" | "array" | "spread") => {
                self.visit_catch_pattern_defaults(value, path, scope)
            }
            _ => Ok(()),
        }
    }

    fn visit_catch_pattern_defaults(
        &mut self,
        pattern: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        let Some(values) = pattern.as_list() else {
            return Ok(());
        };
        match values.first().and_then(SExpr::as_atom) {
            Some("default") if values.len() >= 3 => {
                self.visit_pattern_defaults(pattern, path, scope)?;
            }
            Some("spread") if values.len() >= 2 => {
                self.visit_catch_pattern_defaults(&values[1], &child_path(path, 1), scope)?;
            }
            Some("rest") if values.len() >= 2 => {
                self.visit_pattern_defaults(pattern, path, scope)?;
            }
            Some("array") => {
                for (index, item) in values.iter().enumerate().skip(1) {
                    self.visit_catch_pattern_defaults(item, &child_path(path, index), scope)?;
                }
            }
            Some("object") => {
                for (index, item) in values.iter().enumerate().skip(1) {
                    let item_path = child_path(path, index);
                    if let Some(parts) = item.as_list() {
                        if parts.first().and_then(SExpr::as_atom) == Some("spread") {
                            if let Some(value) = parts.get(1) {
                                self.visit_catch_pattern_value_defaults(
                                    value,
                                    &child_path(&item_path, 1),
                                    scope,
                                )?;
                            }
                        } else if parts.len() >= 2 {
                            if let Some(key) = parts.first()
                                && key.as_list().is_some()
                            {
                                let key_path = child_path(&item_path, 0);
                                if key
                                    .as_list()
                                    .and_then(|v| v.first())
                                    .and_then(SExpr::as_atom)
                                    == Some("computed")
                                {
                                    if let Some(computed) = key.as_list().and_then(|v| v.get(1)) {
                                        self.visit_expr(
                                            computed,
                                            &child_path(&key_path, 1),
                                            scope,
                                            false,
                                        )?;
                                    }
                                } else {
                                    self.visit_expr(key, &key_path, scope, false)?;
                                }
                            }
                            self.visit_catch_pattern_value_defaults(
                                &parts[1],
                                &child_path(&item_path, 1),
                                scope,
                            )?;
                        }
                    }
                }
            }
            Some("alias") if values.len() >= 3 => {
                self.visit_pattern_defaults(pattern, path, scope)?;
            }
            _ => {
                self.visit_pattern_defaults(pattern, path, scope)?;
            }
        }
        Ok(())
    }

    fn collect_var_defs(
        &mut self,
        pattern: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        if let Some(raw) = pattern.as_atom() {
            self.declare_var(scope, raw, path);
            return Ok(());
        }
        let Some(values) = pattern.as_list() else {
            return Err(format!("unsupported var pattern at {path:?}"));
        };
        match values.first().and_then(SExpr::as_atom) {
            Some("default") if values.len() >= 3 => {
                self.collect_var_defs(&values[1], &child_path(path, 1), scope)
            }
            Some("default") => Ok(()),
            Some("rest" | "spread") if values.len() >= 2 => {
                self.collect_var_defs(&values[1], &child_path(path, 1), scope)
            }
            Some("alias") if values.len() >= 3 => {
                self.collect_var_defs(&values[2], &child_path(path, 2), scope)
            }
            Some("array" | "object") => {
                for (index, item) in values.iter().enumerate().skip(1) {
                    let item_path = child_path(path, index);
                    if values[0].as_atom() == Some("array") && item.as_atom() == Some("_") {
                        continue;
                    }
                    if values[0].as_atom() == Some("object")
                        && let Some(parts) = item.as_list()
                    {
                        match parts.first().and_then(SExpr::as_atom) {
                            Some("alias") if parts.len() >= 3 => {
                                self.collect_var_defs(
                                    &parts[2],
                                    &child_path(&item_path, 2),
                                    scope,
                                )?;
                                continue;
                            }
                            Some("default" | "rest" | "spread") if parts.len() >= 2 => {
                                self.collect_var_defs(
                                    &parts[1],
                                    &child_path(&item_path, 1),
                                    scope,
                                )?;
                                if parts.first().and_then(SExpr::as_atom) == Some("default")
                                    && parts[1].is_atom()
                                {
                                    self.remember_pattern_default_shorthand(
                                        &item_path,
                                        &child_path(&item_path, 1),
                                    );
                                }
                                continue;
                            }
                            _ => {
                                return Err(format!(
                                    "unsupported object var pattern at {item_path:?}"
                                ));
                            }
                        }
                    }
                    self.collect_var_defs(item, &item_path, scope)?;
                    if values[0].as_atom() == Some("object") && item.is_atom() {
                        self.remember_shorthand(&item_path, ShorthandKind::ObjectPattern);
                    }
                }
                Ok(())
            }
            _ => Err(format!("unsupported var pattern at {path:?}")),
        }
    }

    fn visit_param_defaults(
        &mut self,
        params: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<bool, String> {
        let Some(items) = params.as_list() else {
            return Ok(false);
        };
        let mut contains_expression = false;
        for (index, param) in items.iter().enumerate() {
            let param_path = child_path(path, index);
            contains_expression |= self.visit_pattern_defaults(param, &param_path, scope)?;
        }
        Ok(contains_expression)
    }

    fn visit_pattern_defaults(
        &mut self,
        pattern: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<bool, String> {
        let Some(values) = pattern.as_list() else {
            return Ok(false);
        };
        let mut contains_expression = false;
        match values.first().and_then(SExpr::as_atom) {
            Some("alias") if values.len() >= 3 => {
                let key_path = child_path(path, 1);
                if let Some(key) = values[1].as_list()
                    && key.first().and_then(SExpr::as_atom) == Some("computed")
                {
                    if key.len() != 2 {
                        return Err(format!(
                            "computed pattern key requires exactly one expression at {key_path:?}"
                        ));
                    }
                    contains_expression = true;
                    self.visit_expr(&key[1], &child_path(&key_path, 1), scope, false)?;
                } else {
                    contains_expression |= is_negative_numeric_pattern_key(&values[1]);
                }
                contains_expression |=
                    self.visit_pattern_defaults(&values[2], &child_path(path, 2), scope)?;
                if let Some(default) = values.get(3) {
                    contains_expression = true;
                    self.visit_expr(default, &child_path(path, 3), scope, false)?;
                }
            }
            Some("default") if values.len() >= 3 => {
                contains_expression = true;
                self.visit_expr(&values[2], &child_path(path, 2), scope, false)?;
                contains_expression |=
                    self.visit_pattern_defaults(&values[1], &child_path(path, 1), scope)?;
            }
            Some("rest" | "spread") if values.len() >= 2 => {
                contains_expression |=
                    self.visit_pattern_defaults(&values[1], &child_path(path, 1), scope)?;
            }
            Some("array" | "object") => {
                for (index, item) in values.iter().enumerate().skip(1) {
                    let item_path = child_path(path, index);
                    contains_expression |= self.visit_pattern_defaults(item, &item_path, scope)?;
                }
            }
            _ => {}
        }
        Ok(contains_expression)
    }

    fn visit_branch(
        &mut self,
        branch: &SExpr,
        path: &[usize],
        parent: ScopeId,
    ) -> Result<(), String> {
        if let Some(values) = branch.as_list()
            && values.first().and_then(SExpr::as_form_head) == Some("block")
        {
            let block = self.new_scope(Some(parent), None, None);
            self.visit_sequence(&values[1..], path, 1, block)
        } else {
            let block = self.new_scope(Some(parent), None, None);
            self.visit_single_sequence(branch, path, block)
        }
    }

    fn visit_single_sequence(
        &mut self,
        form: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        self.predeclare_direct(form, path, scope)?;
        self.predeclare_functions(form, path, scope)?;
        self.predeclare_vars(form, path, scope)?;
        self.visit_expr(form, path, scope, true)
    }

    fn visit_all(
        &mut self,
        values: &[SExpr],
        prefix: &[usize],
        start: usize,
        scope: ScopeId,
    ) -> Result<(), String> {
        for (offset, value) in values.iter().enumerate() {
            self.visit_expr(value, &child_path(prefix, start + offset), scope, false)?;
        }
        Ok(())
    }

    fn visit_atom(&mut self, atom: &SExpr, path: &[usize], scope: ScopeId, role: OccurrenceRole) {
        if atom.is_compiler_undefined() {
            self.semantic_undefined.insert(path.to_vec(), scope);
            return;
        }
        let Some(raw) = atom.as_atom() else { return };
        if matches!(raw, "this" | "super" | "true" | "false" | "null") {
            return;
        }
        if let Some((root, root_range, opaque_names)) = parse_opaque_member(raw) {
            if let Some(binding) = self.lookup(scope, root) {
                self.embedded_roots.insert(path.to_vec(), root_range);
                self.resolved.insert(path.to_vec(), binding);
                self.roles.insert(path.to_vec(), role);
                self.occurrence_scopes.insert(path.to_vec(), scope);
                if !self.bindings[binding.0].sites.contains(&path.to_vec()) {
                    self.bindings[binding.0].sites.push(path.to_vec());
                }
            } else {
                self.foreign.insert(path.to_vec(), root.to_owned());
                self.roles.insert(path.to_vec(), role);
                self.occurrence_scopes.insert(path.to_vec(), scope);
            }
            let simple_indices = simple_bracket_roots(raw);
            for (index, (start, end, name)) in simple_indices.iter().enumerate() {
                self.record_embedded_index(raw, path, scope, *start..*end, name, index);
            }
            for index in opaque_names {
                self.opaque.push(OpaqueObservation {
                    scope,
                    physical_name: index,
                    span: atom.span(),
                    direct_eval: false,
                });
            }
            return;
        }
        let root = raw.split_once(':').map_or(raw, |(root, _)| root);
        if let Some(binding) = self.lookup(scope, root) {
            self.resolved.insert(path.to_vec(), binding);
            self.roles.insert(path.to_vec(), role);
            self.occurrence_scopes.insert(path.to_vec(), scope);
            if !self.bindings[binding.0].sites.contains(&path.to_vec()) {
                self.bindings[binding.0].sites.push(path.to_vec());
            }
        } else {
            self.foreign.insert(path.to_vec(), root.to_owned());
            self.roles.insert(path.to_vec(), role);
            self.occurrence_scopes.insert(path.to_vec(), scope);
            if role == OccurrenceRole::Callee
                && atom.name_res() != NameRes::Unresolved
                && public_kernel_dispatches(raw)
            {
                let inert = format!("{raw}!");
                if crate::codegen::names::emitted_identifier_key(&inert)
                    == crate::codegen::names::emitted_identifier_key(raw)
                {
                    self.transported_foreign.insert(path.to_vec(), inert);
                } else {
                    self.diagnostic = Some(Diagnostic {
                        severity: Severity::Error,
                        message: format!("cannot preserve selected foreign call `{raw}` through public kernel JSON transport"),
                        span: atom.span(),
                        suggestion: Some("use an explicit identifier whose writer output does not collide with a structural form".to_owned()),
                    });
                }
            }
        }
    }

    fn record_embedded_index(
        &mut self,
        full_raw: &str,
        path: &[usize],
        scope: ScopeId,
        range: Range<usize>,
        raw: &str,
        slot: usize,
    ) {
        let start = range.start;
        let end = range.end;
        let occurrence = embedded_occurrence_path(path, slot);
        if let Some(binding) = self.lookup(scope, raw) {
            self.resolved.insert(occurrence.clone(), binding);
            self.roles.insert(occurrence.clone(), OccurrenceRole::Value);
            self.occurrence_scopes.insert(occurrence.clone(), scope);
            if !self.bindings[binding.0].sites.contains(&occurrence) {
                self.bindings[binding.0].sites.push(occurrence.clone());
            }
        } else {
            let physical = contextual_bracket_root(full_raw, start)
                .unwrap_or_else(|| crate::codegen::names::emitted_identifier_key(raw));
            self.foreign.insert(occurrence.clone(), physical);
            self.roles.insert(occurrence.clone(), OccurrenceRole::Value);
            self.occurrence_scopes.insert(occurrence.clone(), scope);
        }
        self.embedded_indices
            .entry(path.to_vec())
            .or_default()
            .push(EmbeddedIndex {
                start,
                end,
                occurrence,
            });
    }

    fn visit_method_slot(&mut self, method: &SExpr, path: &[usize], scope: ScopeId) {
        let Some(raw) = method.as_atom().or_else(|| method.as_keyword()) else {
            return;
        };
        let indices = simple_bracket_roots(raw);
        for (slot, (start, end, name)) in indices.iter().enumerate() {
            self.record_embedded_index(raw, path, scope, *start..*end, name, slot);
        }
        for physical_name in opaque_names_for_atom(raw) {
            self.opaque.push(OpaqueObservation {
                scope,
                physical_name,
                span: method.span(),
                direct_eval: false,
            });
        }
    }

    fn check_opaque_conflicts(&mut self) {
        for observation in &self.opaque {
            let mut visible_keys = HashSet::new();
            let mut scope = Some(observation.scope);
            while let Some(scope_id) = scope {
                let current = &self.scopes[scope_id.0];
                for binding_id in self.bindings_in_source_order(scope_id) {
                    let binding = &self.bindings[binding_id.0];
                    let preferred = crate::codegen::names::emitted_identifier_key(&binding.raw);
                    if !visible_keys.insert(preferred.clone()) {
                        continue;
                    }
                    let selected = self
                        .renamed
                        .get(&binding_id)
                        .map_or(binding.raw.as_str(), String::as_str);
                    let relevant =
                        observation.direct_eval || preferred == observation.physical_name;
                    if relevant
                        && crate::codegen::names::emitted_identifier_key(selected)
                            != crate::codegen::names::emitted_identifier_key(&binding.raw)
                    {
                        self.diagnostic = Some(Diagnostic {
                            severity: Severity::Error,
                            message: format!(
                                "opaque JavaScript reference may observe renamed binding `{}`",
                                binding.raw
                            ),
                            span: observation.span,
                            suggestion: Some(if observation.direct_eval {
                                "use an explicit Lykn reference or remove the normalization collision".to_owned()
                            } else {
                                "use structural `get` or ordinary Lykn forms for this executable member reference".to_owned()
                            }),
                        });
                        return;
                    }
                }
                scope = current.parent;
            }
        }
    }

    fn allocate_names(&mut self) {
        let mut foreign_keys = HashSet::new();
        for raw in self.foreign.values() {
            foreign_keys.insert(crate::codegen::names::emitted_identifier_key(raw));
        }
        let mut parent: Vec<usize> = (0..self.bindings.len()).collect();
        fn root(parent: &mut [usize], index: usize) -> usize {
            if parent[index] != index {
                parent[index] = root(parent, parent[index]);
            }
            parent[index]
        }
        for (left, right) in &self.coupled {
            let left_root = root(&mut parent, left.0);
            let right_root = root(&mut parent, right.0);
            if left_root != right_root {
                parent[right_root] = left_root;
            }
        }
        let mut pinned = HashSet::new();
        let mut opaque_keys = HashSet::new();
        for observation in &self.opaque {
            if observation.direct_eval {
                let mut visible_keys = HashSet::new();
                let mut scope = Some(observation.scope);
                while let Some(scope_id) = scope {
                    let current = &self.scopes[scope_id.0];
                    for binding_id in self.bindings_in_source_order(scope_id) {
                        let key = crate::codegen::names::emitted_identifier_key(
                            &self.bindings[binding_id.0].raw,
                        );
                        if visible_keys.insert(key) {
                            pinned.insert(root(&mut parent, binding_id.0));
                        }
                    }
                    scope = current.parent;
                }
            } else {
                let mut scope = Some(observation.scope);
                let mut found = false;
                while let Some(scope_id) = scope {
                    let current = &self.scopes[scope_id.0];
                    if let Some(binding_id) =
                        self.bindings_in_source_order(scope_id)
                            .iter()
                            .find(|binding_id| {
                                crate::codegen::names::emitted_identifier_key(
                                    &self.bindings[binding_id.0].raw,
                                ) == observation.physical_name
                            })
                    {
                        pinned.insert(root(&mut parent, binding_id.0));
                        found = true;
                        break;
                    }
                    scope = current.parent;
                }
                if !found {
                    opaque_keys.insert(observation.physical_name.clone());
                }
            }
        }
        foreign_keys.extend(opaque_keys);
        let mut must_move = HashSet::new();
        let mut transport_inert = HashMap::new();
        // The plain kernel JSON transport preserves only the public SExpr
        // shape. A resolved callee head that collides with a JS writer form
        // would become that form again after its binding mark is serialized
        // away, so give that binding an inert emitted identifier.
        for (path, binding_id) in &self.resolved {
            if self.roles.get(path) == Some(&OccurrenceRole::Callee) {
                let raw = &self.bindings[binding_id.0].raw;
                if public_kernel_dispatches(raw) {
                    let inert = format!("{raw}!");
                    let group = root(&mut parent, binding_id.0);
                    if crate::codegen::names::emitted_identifier_key(&inert)
                        == crate::codegen::names::emitted_identifier_key(raw)
                    {
                        transport_inert.insert(group, inert);
                    } else {
                        must_move.insert(group);
                    }
                }
            }
        }
        for (path, binding_id) in &self.resolved {
            let binding = &self.bindings[binding_id.0];
            let key = crate::codegen::names::emitted_identifier_key(&binding.raw);
            let mut scope = self.occurrence_scopes.get(path).copied();
            while let Some(scope_id) = scope {
                if scope_id == binding.owner {
                    break;
                }
                let current = &self.scopes[scope_id.0];
                for blocker_id in current.bindings.values() {
                    let blocker = &self.bindings[blocker_id.0];
                    if root(&mut parent, blocker_id.0) == root(&mut parent, binding_id.0)
                        || crate::codegen::names::emitted_identifier_key(&blocker.raw) != key
                    {
                        continue;
                    }
                    let blocker_group = root(&mut parent, blocker_id.0);
                    let binding_group = root(&mut parent, binding_id.0);
                    if pinned.contains(&blocker_group) {
                        must_move.insert(binding_group);
                    } else {
                        must_move.insert(blocker_group);
                    }
                }
                scope = current.parent;
            }
        }
        for (path, raw) in &self.foreign {
            let key = crate::codegen::names::emitted_identifier_key(raw);
            let mut scope = self.occurrence_scopes.get(path).copied();
            while let Some(scope_id) = scope {
                let current = &self.scopes[scope_id.0];
                for binding_id in current.bindings.values() {
                    if crate::codegen::names::emitted_identifier_key(
                        &self.bindings[binding_id.0].raw,
                    ) == key
                    {
                        must_move.insert(root(&mut parent, binding_id.0));
                    }
                }
                scope = current.parent;
            }
        }
        let mut same_owner_keys: HashMap<(ScopeId, String), Vec<usize>> = HashMap::new();
        for (index, binding) in self.bindings.iter().enumerate() {
            same_owner_keys
                .entry((
                    binding.owner,
                    crate::codegen::names::emitted_identifier_key(&binding.raw),
                ))
                .or_default()
                .push(index);
        }
        for group in same_owner_keys.values_mut() {
            group.sort_by(|left, right| {
                pinned
                    .contains(&root(&mut parent, *right))
                    .cmp(&pinned.contains(&root(&mut parent, *left)))
                    .then_with(|| {
                        self.bindings[*left]
                            .sites
                            .iter()
                            .min()
                            .cmp(&self.bindings[*right].sites.iter().min())
                    })
            });
            let mut retained = None;
            for binding_id in group.iter() {
                let binding_group = root(&mut parent, *binding_id);
                if retained == Some(binding_group) {
                    continue;
                }
                if retained.is_some() {
                    must_move.insert(binding_group);
                } else {
                    retained = Some(binding_group);
                }
            }
        }
        for (outer_region, body_region) in &self.declaration_regions {
            let outer = &self.scopes[outer_region.0].bindings;
            let body = &self.scopes[body_region.0].bindings;
            for outer_id in outer.values() {
                let outer_binding = &self.bindings[outer_id.0];
                let key = crate::codegen::names::emitted_identifier_key(&outer_binding.raw);
                for body_id in body.values() {
                    if root(&mut parent, outer_id.0) == root(&mut parent, body_id.0)
                        || crate::codegen::names::emitted_identifier_key(
                            &self.bindings[body_id.0].raw,
                        ) != key
                    {
                        continue;
                    }
                    let outer_group = root(&mut parent, outer_id.0);
                    let body_group = root(&mut parent, body_id.0);
                    if pinned.contains(&outer_group) {
                        must_move.insert(body_group);
                    } else if pinned.contains(&body_group) {
                        must_move.insert(outer_group);
                    } else {
                        must_move.insert(body_group);
                    }
                }
            }
        }
        let mut preferred_keys = HashSet::new();
        for binding in &self.bindings {
            preferred_keys.insert(crate::codegen::names::emitted_identifier_key(&binding.raw));
        }
        let fallback_reserved: HashSet<String> =
            foreign_keys.iter().cloned().chain(preferred_keys).collect();
        let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
        for index in 0..self.bindings.len() {
            let group = root(&mut parent, index);
            groups.entry(group).or_default().push(index);
        }
        let mut order: Vec<usize> = groups.keys().copied().collect();
        order.sort_by(|left, right| {
            pinned
                .contains(right)
                .cmp(&pinned.contains(left))
                .then_with(|| {
                    let left_site = groups[left]
                        .iter()
                        .flat_map(|index| self.bindings[*index].sites.iter())
                        .min();
                    let right_site = groups[right]
                        .iter()
                        .flat_map(|index| self.bindings[*index].sites.iter())
                        .min();
                    left_site.cmp(&right_site)
                })
        });
        let mut fresh_taken = HashSet::new();
        for group_id in order {
            let indices = &groups[&group_id];
            let first = indices[0];
            let raw = &self.bindings[first].raw;
            let selected = if must_move.contains(&group_id) {
                let mut suffix = 0usize;
                loop {
                    let candidate = format!("{raw}__lyknName{suffix}");
                    suffix = suffix.checked_add(1).expect("finite allocation");
                    let key = crate::codegen::names::emitted_identifier_key(&candidate);
                    if !fallback_reserved.contains(&key) && fresh_taken.insert(key) {
                        break candidate;
                    }
                }
            } else if let Some(inert) = transport_inert.get(&group_id) {
                inert.clone()
            } else {
                raw.clone()
            };
            for index in indices {
                self.renamed.insert(BindingId(*index), selected.clone());
            }
        }
    }

    fn allocate_label_names(&mut self) {
        let preferred: HashSet<String> = self
            .labels
            .iter()
            .map(|label| crate::codegen::names::emitted_identifier_key(&label.raw))
            .collect();
        let mut selected: Vec<String> = Vec::with_capacity(self.labels.len());
        let mut taken = HashSet::new();
        for label in &self.labels {
            let key = crate::codegen::names::emitted_identifier_key(&label.raw);
            let conflicts = label.conflicts.iter().any(|prior| {
                crate::codegen::names::emitted_identifier_key(&selected[*prior]) == key
            });
            let name = if conflicts {
                let mut suffix = 0usize;
                loop {
                    let candidate = format!("{}__lyknName{suffix}", label.raw);
                    suffix = suffix.checked_add(1).expect("finite label allocation");
                    let candidate_key = crate::codegen::names::emitted_identifier_key(&candidate);
                    if !preferred.contains(&candidate_key) && taken.insert(candidate_key) {
                        break candidate;
                    }
                }
            } else {
                taken.insert(key);
                label.raw.clone()
            };
            for path in &label.sites {
                if name != label.raw {
                    self.label_rewrites.insert(path.clone(), name.clone());
                }
            }
            selected.push(name);
        }
    }

    pub(super) fn rewrite(&self, forms: &mut Vec<SExpr>) {
        for (index, form) in forms.iter_mut().enumerate() {
            self.rewrite_node(form, &mut vec![index]);
        }
        self.rewrite_shorthands(forms);
        self.rewrite_live_exports(forms);
        self.rewrite_bare_exports(forms);
        self.rewrite_inline_exports(forms);
    }

    fn rewrite_shorthands(&self, forms: &mut [SExpr]) {
        let mut shorthands = self.shorthands.iter().collect::<Vec<_>>();
        shorthands.sort_by(|left, right| left.0.cmp(right.0));
        for (path, shorthand) in shorthands {
            let raw = &self.bindings[shorthand.binding.0].raw;
            let Some(local) = self.renamed.get(&shorthand.binding) else {
                continue;
            };
            if crate::codegen::names::emitted_identifier_key(raw)
                == crate::codegen::names::emitted_identifier_key(local)
            {
                continue;
            }
            let Some(node) = sexpr_at_path_mut(forms, path) else {
                continue;
            };
            let span = node.span();
            let public_key = crate::codegen::names::emitted_identifier_key(raw);
            let local = SExpr::atom(local.clone(), span);
            let default = (matches!(shorthand.kind, ShorthandKind::ObjectPatternDefault))
                .then(|| node.as_list().and_then(|values| values.get(2)).cloned())
                .flatten();
            let catch_pattern = self
                .catch_pattern_paths
                .iter()
                .any(|pattern| path.starts_with(pattern))
                && !self
                    .ordinary_pattern_paths
                    .iter()
                    .any(|pattern| path.starts_with(pattern));
            let replacement = match shorthand.kind {
                ShorthandKind::ObjectValue if public_key == "__proto__" => SExpr::List {
                    origin: None,
                    values: vec![
                        SExpr::List {
                            origin: None,
                            values: vec![
                                SExpr::atom("computed".to_owned(), span),
                                SExpr::String {
                                    value: public_key,
                                    span,
                                },
                            ],
                            span,
                        },
                        local,
                    ],
                    span,
                },
                ShorthandKind::ObjectValue => SExpr::List {
                    origin: None,
                    values: vec![SExpr::atom(public_key, span), local],
                    span,
                },
                ShorthandKind::ObjectPattern if catch_pattern => SExpr::List {
                    origin: None,
                    values: vec![SExpr::atom(public_key, span), local],
                    span,
                },
                ShorthandKind::ObjectPattern => SExpr::List {
                    origin: None,
                    values: vec![
                        SExpr::atom("alias".to_owned(), span),
                        SExpr::atom(public_key, span),
                        local,
                    ],
                    span,
                },
                ShorthandKind::ObjectPatternDefault => {
                    let Some(default) = default else {
                        continue;
                    };
                    if catch_pattern {
                        SExpr::List {
                            origin: None,
                            values: vec![
                                SExpr::atom(public_key, span),
                                SExpr::List {
                                    origin: None,
                                    values: vec![
                                        SExpr::atom("default".to_owned(), span),
                                        local,
                                        default,
                                    ],
                                    span,
                                },
                            ],
                            span,
                        }
                    } else {
                        SExpr::List {
                            origin: None,
                            values: vec![
                                SExpr::atom("alias".to_owned(), span),
                                SExpr::atom(public_key, span),
                                local,
                                default,
                            ],
                            span,
                        }
                    }
                }
                ShorthandKind::Import => SExpr::List {
                    origin: None,
                    values: vec![
                        SExpr::atom("alias".to_owned(), span),
                        SExpr::atom(public_key, span),
                        local,
                    ],
                    span,
                },
            };
            *node = replacement;
        }
    }

    fn rewrite_inline_exports(&self, forms: &mut Vec<SExpr>) {
        let mut exports = self.inline_exports.iter().collect::<Vec<_>>();
        exports.sort_by(|left, right| right.path.cmp(&left.path));
        for export in exports {
            let moved = export.bindings.iter().any(|binding| {
                self.renamed
                    .get(binding)
                    .is_some_and(|name| name != &self.bindings[binding.0].raw)
            });
            if !moved {
                continue;
            }
            let Some(index) = export.path.first().copied() else {
                continue;
            };
            let Some(declaration) = forms
                .get(index)
                .and_then(SExpr::as_list)
                .and_then(|values| values.get(1))
                .cloned()
            else {
                continue;
            };
            let span = declaration.span();
            let mut names = vec![SExpr::atom("names".to_owned(), span)];
            for binding in &export.bindings {
                let raw = &self.bindings[binding.0].raw;
                let local = self
                    .renamed
                    .get(binding)
                    .map_or(raw.as_str(), String::as_str);
                names.push(SExpr::List {
                    origin: None,
                    values: vec![
                        SExpr::atom("alias".to_owned(), span),
                        SExpr::atom(local.to_owned(), span),
                        SExpr::atom(raw.clone(), span),
                    ],
                    span,
                });
            }
            let export_names = SExpr::List {
                origin: None,
                values: vec![
                    SExpr::atom("export".to_owned(), span),
                    SExpr::List {
                        origin: None,
                        values: names,
                        span,
                    },
                ],
                span,
            };
            forms.splice(index..=index, [declaration, export_names]);
        }
    }

    fn rewrite_live_exports(&self, forms: &mut [SExpr]) {
        for export in &self.live_exports {
            let Some(form) = forms.get_mut(export.form_index) else {
                continue;
            };
            let SExpr::List { values, .. } = form else {
                continue;
            };
            let Some(SExpr::List { values: names, .. }) = values.get_mut(1) else {
                continue;
            };
            for (spec_index, binding) in &export.specs {
                let raw = &self.bindings[binding.0].raw;
                let Some(local) = self.renamed.get(binding) else {
                    continue;
                };
                if local == raw {
                    continue;
                }
                let span = names[*spec_index].span();
                names[*spec_index] = SExpr::List {
                    origin: None,
                    values: vec![
                        SExpr::atom("alias".to_owned(), span),
                        SExpr::atom(local.clone(), span),
                        SExpr::atom(raw.clone(), span),
                    ],
                    span,
                };
            }
        }
    }

    fn rewrite_bare_exports(&self, forms: &mut [SExpr]) {
        for export in &self.bare_exports {
            let raw = &self.bindings[export.binding.0].raw;
            let Some(local) = self.renamed.get(&export.binding) else {
                continue;
            };
            let span = forms[export.form_index].span();
            forms[export.form_index] = SExpr::List {
                origin: None,
                values: vec![
                    SExpr::atom("export".to_owned(), span),
                    SExpr::List {
                        origin: None,
                        values: vec![
                            SExpr::atom("names".to_owned(), span),
                            SExpr::List {
                                origin: None,
                                values: vec![
                                    SExpr::atom("alias".to_owned(), span),
                                    SExpr::atom(local.clone(), span),
                                    SExpr::atom(raw.clone(), span),
                                ],
                                span,
                            },
                        ],
                        span,
                    },
                ],
                span,
            };
        }
    }

    fn rewrite_node(&self, node: &mut SExpr, path: &mut Vec<usize>) {
        if let Some(name) = self.transported_foreign.get(path) {
            node.rename_atom(name);
            return;
        }
        if let Some(name) = self.label_rewrites.get(path) {
            node.rename_atom(name);
            return;
        }
        if let Some(scope) = self.semantic_undefined.get(path)
            && self.semantic_undefined_is_shadowed(*scope)
        {
            let span = node.span();
            *node = SExpr::List {
                origin: None,
                values: vec![
                    SExpr::atom("void", span),
                    SExpr::Number { value: 0.0, span },
                ],
                span,
            };
            return;
        }
        if let Some(rewritten) = self.rewritten_atom_text(node, path) {
            match node {
                SExpr::Atom(_) => {
                    node.rename_atom(&rewritten);
                }
                SExpr::Keyword { value, .. } => *value = rewritten,
                _ => {}
            }
            return;
        }
        if node.is_atom() && !self.roles.contains_key(path) {
            // Selected structural heads are dispatch, not value occurrences.
            return;
        }
        if let SExpr::List { values, .. } = node {
            for (index, child) in values.iter_mut().enumerate() {
                path.push(index);
                self.rewrite_node(child, path);
                path.pop();
            }
        }
    }

    fn rewritten_atom_text(&self, node: &SExpr, path: &[usize]) -> Option<String> {
        let original = node.as_atom().or_else(|| node.as_keyword())?;
        let mut edits = Vec::<(Range<usize>, String)>::new();
        if let Some(binding) = self.resolved.get(path)
            && let Some(name) = self.renamed.get(binding)
        {
            if let Some(root_range) = self.embedded_roots.get(path) {
                edits.push((
                    root_range.clone(),
                    crate::codegen::names::emitted_identifier_key(name),
                ));
            } else if let Some((_, suffix)) = original.split_once(':') {
                let root_end = original.len() - suffix.len() - 1;
                edits.push((
                    0..root_end,
                    crate::codegen::names::emitted_identifier_key(name),
                ));
            } else if name != &self.bindings[binding.0].raw {
                edits.push((0..original.len(), name.clone()));
            }
        }
        if let Some(indices) = self.embedded_indices.get(path) {
            let emitted_indices =
                simple_bracket_roots(&crate::codegen::names::emitted_identifier_key(original));
            for (position, index) in indices.iter().enumerate() {
                let Some(binding) = self.resolved.get(&index.occurrence) else {
                    continue;
                };
                let name = self
                    .renamed
                    .get(binding)
                    .map_or(self.bindings[binding.0].raw.as_str(), String::as_str);
                let selected_key = crate::codegen::names::emitted_identifier_key(name);
                if emitted_indices
                    .get(position)
                    .is_some_and(|(_, _, current)| current != &selected_key)
                {
                    edits.push((index.start..index.end, selected_key));
                }
            }
        }
        let mut rewritten = original.to_owned();
        edits.sort_by_key(|edit| std::cmp::Reverse(edit.0.start));
        for (range, replacement) in edits {
            rewritten.replace_range(range, &replacement);
        }
        (rewritten != original).then_some(rewritten)
    }

    fn semantic_undefined_is_shadowed(&self, mut scope: ScopeId) -> bool {
        let key = crate::codegen::names::emitted_identifier_key("undefined");
        loop {
            for binding_id in self.scopes[scope.0].bindings.values() {
                let binding = &self.bindings[binding_id.0];
                if crate::codegen::names::emitted_identifier_key(&binding.raw) == key {
                    let selected = self
                        .renamed
                        .get(binding_id)
                        .map_or(binding.raw.as_str(), String::as_str);
                    if crate::codegen::names::emitted_identifier_key(selected) == key {
                        return true;
                    }
                }
            }
            let Some(parent) = self.scopes[scope.0].parent else {
                return false;
            };
            scope = parent;
        }
    }
}

fn child_path(prefix: &[usize], child: usize) -> Vec<usize> {
    let mut path = prefix.to_vec();
    path.push(child);
    path
}

fn scope_is_ancestor(scopes: &[Scope], ancestor: ScopeId, mut descendant: ScopeId) -> bool {
    loop {
        if ancestor == descendant {
            return true;
        }
        let Some(parent) = scopes[descendant.0].parent else {
            return false;
        };
        descendant = parent;
    }
}

fn sexpr_at_path<'a>(forms: &'a [SExpr], path: &[usize]) -> Option<&'a SExpr> {
    let (root, tail) = path.split_first()?;
    let mut node = forms.get(*root)?;
    for child in tail {
        let SExpr::List { values, .. } = node else {
            return None;
        };
        node = values.get(*child)?;
    }
    Some(node)
}

pub(super) fn sexpr_at_path_mut<'a>(
    forms: &'a mut [SExpr],
    path: &[usize],
) -> Option<&'a mut SExpr> {
    let (root, tail) = path.split_first()?;
    let mut node = forms.get_mut(*root)?;
    for child in tail {
        let SExpr::List { values, .. } = node else {
            return None;
        };
        node = values.get_mut(*child)?;
    }
    Some(node)
}

fn named_default_export(value: &SExpr) -> bool {
    let Some(values) = value.as_list() else {
        return false;
    };
    match values.first().and_then(SExpr::as_atom) {
        Some("function" | "function*") => values.get(1).is_some_and(SExpr::is_atom),
        Some("async") => values
            .get(1)
            .and_then(SExpr::as_list)
            .is_some_and(|payload| {
                matches!(
                    payload.first().and_then(SExpr::as_atom),
                    Some("function" | "function*")
                ) && payload.get(1).is_some_and(SExpr::is_atom)
            }),
        _ => false,
    }
}

fn parse_opaque_member(raw: &str) -> Option<(&str, Range<usize>, Vec<String>)> {
    let bracket = raw.find('[')?;
    if bracket == 0 || bracket_contents(raw).is_empty() {
        return None;
    }
    let root = &raw[..bracket];
    let root_end = root.find(['.', ':']).unwrap_or(root.len());
    let root_ident = &root[..root_end];
    if !is_native_identifier_fragment(root_ident) {
        return None;
    }
    Some((root_ident, 0..root_ident.len(), opaque_names_for_atom(raw)))
}

fn embedded_occurrence_path(path: &[usize], slot: usize) -> Vec<usize> {
    let mut occurrence = path.to_vec();
    occurrence.push(usize::MAX);
    occurrence.push(slot);
    occurrence
}

fn simple_bracket_roots(raw: &str) -> Vec<(usize, usize, String)> {
    let mut roots = Vec::new();
    for range in bracket_ranges(raw) {
        let content = &raw[range.clone()];
        let Some((root_len, root)) = simple_bracket_root(content) else {
            continue;
        };
        roots.push((range.start, range.start + root_len, root));
    }
    roots
}

fn simple_bracket_root(contents: &str) -> Option<(usize, String)> {
    let end = contents.find(['.', ':']).unwrap_or(contents.len());
    let root = &contents[..end];
    let mut chars = root.chars();
    let first = chars.next()?;
    let valid_start = first == '_' || first == '$' || first.is_alphabetic() || first == '\\';
    if !valid_start
        || !chars.all(|ch| {
            ch == '_'
                || ch == '$'
                || ch == '-'
                || ch == '?'
                || ch == '!'
                || ch.is_alphanumeric()
                || ch == '\\'
        })
    {
        return None;
    }
    let suffix = &contents[end..];
    if suffix.chars().any(|ch| {
        !(ch == '.'
            || ch == ':'
            || ch == '_'
            || ch == '$'
            || ch == '-'
            || ch == '?'
            || ch == '!'
            || ch.is_alphanumeric()
            || ch == '\\')
    }) {
        return None;
    }
    Some((root.len(), root.to_owned()))
}

fn bracket_contents(raw: &str) -> Vec<&str> {
    bracket_ranges(raw)
        .into_iter()
        .map(|range| &raw[range])
        .collect()
}

fn bracket_ranges(raw: &str) -> Vec<Range<usize>> {
    let mut contents = Vec::new();
    let mut stack = Vec::new();
    let mut quote = None;
    let mut escaped = false;
    for (index, ch) in raw.char_indices() {
        if let Some(delimiter) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == delimiter {
                quote = None;
            }
            continue;
        }
        if ch == '\'' || ch == '"' {
            quote = Some(ch);
        } else if ch == '[' {
            stack.push(index + 1);
        } else if ch == ']'
            && let Some(begin) = stack.pop()
        {
            contents.push(begin..index);
        }
    }
    contents.sort_by_key(|range| range.start);
    contents
}

fn opaque_names_for_atom(raw: &str) -> Vec<String> {
    let raw_contents = bracket_contents(raw);
    let emitted = crate::codegen::names::emitted_identifier_key(raw);
    bracket_contents(&emitted)
        .into_iter()
        .zip(raw_contents)
        .filter(|(_, original)| simple_bracket_root(original).is_none())
        .flat_map(|(physical, _)| opaque_identifier_runs(physical))
        .collect()
}

fn contextual_bracket_root(full_raw: &str, start: usize) -> Option<String> {
    let bracket_index = bracket_ranges(full_raw)
        .iter()
        .position(|range| range.start == start)?;
    let emitted = crate::codegen::names::emitted_identifier_key(full_raw);
    let contents = bracket_ranges(&emitted);
    contents
        .get(bracket_index)
        .and_then(|range| emitted.get(range.clone()))
        .and_then(|text| opaque_identifier_runs(text).into_iter().next())
}

fn opaque_identifier_runs(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut start = None;
    let mut quote = None;
    let mut escaped = false;
    for (index, ch) in text.char_indices() {
        if let Some(delimiter) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == delimiter {
                quote = None;
            }
            continue;
        }
        if ch == '\'' || ch == '"' {
            if let Some(begin) = start.take() {
                names.push(text[begin..index].to_owned());
            }
            quote = Some(ch);
            continue;
        }
        let ident_start = ch == '_' || ch == '$' || ch.is_alphabetic() || ch == '\\';
        let ident_continue = ident_start || ch.is_ascii_digit();
        match (start, ident_continue, ident_start) {
            (None, _, true) => start = Some(index),
            (Some(_), true, _) => {}
            (Some(begin), false, _) => {
                names.push(text[begin..index].to_owned());
                start = None;
            }
            (None, _, false) => {}
        }
    }
    if let Some(begin) = start {
        names.push(text[begin..].to_owned());
    }
    names
}

fn is_native_identifier_fragment(text: &str) -> bool {
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first == '_' || first == '$' || first.is_alphabetic() || first == '\\')
        && chars.all(|ch| {
            ch == '_'
                || ch == '$'
                || ch == '-'
                || ch == '?'
                || ch == '!'
                || ch.is_alphanumeric()
                || ch == '\\'
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Output};

    fn execute_kernel(source: &str) -> Output {
        let mut forms = crate::reader::read(source).expect("kernel fixture parses");
        let plan = NamePlan::build(&forms).expect("kernel fixture roles are supported");
        plan.rewrite(&mut forms);
        let js = crate::codegen::emit_module_js(&forms).expect("real writer emits fixture");
        execute_js(&js)
    }

    fn execute_public_kernel_json(source: &str) -> Output {
        let mut forms = crate::reader::read(source).expect("public fixture parses");
        let plan = NamePlan::build(&forms).expect("public fixture roles are supported");
        plan.rewrite(&mut forms);
        let json = crate::emitter::json::emit_module_json(&forms)
            .expect("public fixture serializes to plain kernel JSON");
        let encoded = serde_json::to_string(&json).expect("JSON source embeds safely");
        let script = format!(
            "import {{ compile }} from './packages/lang/compiler.js';\nconst js = compile(JSON.parse({encoded}));\nawait import(`data:text/javascript;base64,${{btoa(js)}}`);"
        );
        let workspace = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        Command::new("deno")
            .current_dir(workspace)
            .args(["eval", "--config", "project.json", "--ext=js", &script])
            .output()
            .expect("public compiler consumes serialized AST")
    }

    fn execute_js(js: &str) -> Output {
        let temp = tempfile::tempdir().expect("temporary module directory is created");
        let path = temp.path().join("fixture.mjs");
        std::fs::write(&path, js).expect("temporary module writes");
        Command::new("deno")
            .args([
                "run",
                "--no-config",
                "--no-remote",
                "--cached-only",
                "--no-npm",
                "--deny-net",
                "--no-prompt",
            ])
            .arg(&path)
            .output()
            .expect("Deno runs emitted kernel module")
    }

    fn stdout(output: &Output) -> String {
        String::from_utf8(output.stdout.clone()).expect("Deno stdout is UTF-8")
    }

    fn assert_parameter_var_ownership(source: &str, split: bool) {
        let forms = crate::reader::read(source).expect("binding fixture parses");
        let plan = NamePlan::build(&forms).expect("binding fixture roles are supported");
        let item_bindings = plan
            .bindings
            .iter()
            .enumerate()
            .filter(|(_, binding)| binding.raw == "item")
            .map(|(index, _)| BindingId(index))
            .collect::<Vec<_>>();

        assert_eq!(item_bindings.len(), if split { 2 } else { 1 }, "{source}");
        if split {
            let [parameter, body] = item_bindings.as_slice() else {
                panic!("expected parameter and body bindings for {source}");
            };
            assert!(
                plan.coupled.contains(&(*parameter, *body))
                    || plan.coupled.contains(&(*body, *parameter)),
                "parameter and body bindings must retain their emitted-name coupling: {source}"
            );
            assert_eq!(
                plan.renamed.get(parameter),
                plan.renamed.get(body),
                "{source}"
            );
        }
    }

    #[test]
    fn nested_parameter_defaults_split_native_parameter_and_body_var_ownership() {
        // Named functions and generators share visit_function; arrows use the
        // separate visit_callable path. Both nested object and array roles
        // must establish the parameter environment.
        assert_parameter_var_ownership(
            "(function choose ((object (alias \"key\" (default item 5)))) (var item) (return item))",
            true,
        );
        assert_parameter_var_ownership(
            "(function* choose ((object (alias \"key\" (default item 5)))) (var item) (yield item))",
            true,
        );
        assert_parameter_var_ownership(
            "(=> ((array (object (default item 5)))) (var item) item)",
            true,
        );
        assert_parameter_var_ownership(
            "(function choose ((object (alias \"key\" item 5))) (var item) (return item))",
            true,
        );
        assert_parameter_var_ownership(
            "(function choose ((object (default item 5))) (var item) (return item))",
            true,
        );
        assert_parameter_var_ownership(
            "(function choose ((object (alias -1 item))) (var item) (return item))",
            true,
        );
        assert_parameter_var_ownership(
            "(function choose ((object (alias 1 item))) (var item) (return item))",
            false,
        );

        // A destructuring parameter without an initializer retains the
        // existing shared var/parameter identity.
        assert_parameter_var_ownership(
            "(function choose ((object (alias \"key\" item))) (var item) (return item))",
            false,
        );

        // `default` used as a property key is data; a nested callable's
        // default belongs to that callable, not this function's parameters.
        assert_parameter_var_ownership(
            "(function choose ((object (alias default item))) (const inner (=> ((default innerParam 5)) innerParam)) (var item) (return item))",
            false,
        );
    }

    #[test]
    fn tagged_foreign_dispatch_call_survives_plain_kernel_json() {
        let mut forms = crate::reader::read(
            "(console:log (array 1)) (console:log (get (array 2) \"0\")) (console:log (-> 1))",
        )
        .expect("transport fixture parses");
        let SExpr::List { values: outer, .. } = &mut forms[0] else {
            panic!("first form is a list")
        };
        let SExpr::List { values: call, .. } = &mut outer[1] else {
            panic!("first log argument is a call")
        };
        call[0] = call[0].clone().with_name_res(NameRes::BindingRef);
        let SExpr::List {
            values: third_outer,
            ..
        } = &mut forms[2]
        else {
            panic!("third form is a list")
        };
        let SExpr::List {
            values: thread_call,
            ..
        } = &mut third_outer[1]
        else {
            panic!("third log argument is a call")
        };
        thread_call[0] = thread_call[0].clone().with_name_res(NameRes::BindingRef);

        let plan = NamePlan::build(&forms).expect("selected foreign call is planned");
        plan.rewrite(&mut forms);
        let json = crate::emitter::json::emit_module_json(&forms)
            .expect("plain public kernel schema serializes the rewritten AST");
        assert!(json.contains("array!"), "{json}");
        assert!(json.contains("\"->\""), "{json}");
        assert!(!json.contains("->!"), "{json}");
        let encoded = serde_json::to_string(&json).expect("embed JSON source safely");
        let script = format!(
            "import {{ compile }} from './packages/lang/compiler.js';\nconst ast = JSON.parse({encoded});\nconst js = compile(ast);\nglobalThis.array = value => value + 40;\nglobalThis.threadFirst = value => value + 40;\nawait import(`data:text/javascript;base64,${{btoa(js)}}`);"
        );
        let workspace = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let output = Command::new("deno")
            .current_dir(workspace)
            .args(["eval", "--config", "project.json", "--ext=js", &script])
            .output()
            .expect("public compiler runs serialized AST");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, b"41\n2\n41\n");
        assert!(output.stderr.is_empty());
    }

    #[test]
    fn writer_dispatch_census_matches_planner() {
        let mut writer = crate::codegen::emit::RAW_WRITER_STRUCTURAL_HEADS.to_vec();
        let mut planner = PLANNER_WRITER_HEADS.to_vec();
        writer.sort_unstable();
        planner.sort_unstable();
        assert_eq!(planner, writer);
        assert!(public_kernel_dispatches("array"));
        assert!(public_kernel_dispatches("do"));
        assert!(public_kernel_dispatches("assign"));
        assert!(public_kernel_dispatches("rest"));
        assert!(public_kernel_dispatches("class-expr"));
        assert!(!public_kernel_dispatches("->"));
        assert!(!public_kernel_dispatches("alias"));
    }

    #[test]
    fn template_roles_and_legacy_catch_pairs_execute() {
        let source = r#"
            (= globalThis.someName "foreign")
            (const some-name "Lykn")
            (console:log someName (template "hello " some-name))
            (console:log someName (template "Hello, {who}!" :who some-name))
            (const tagger (lambda (strings value) (return value)))
            (console:log (tag tagger (template some-name " tag")))
            (console:log (regex "abc" "g"))
            (regex "ignored" some-name)
            (debugger some-name)
            (console:log (typeof (await (dynamic-import "data:text/javascript,export%20const%20value%20%3D%2047" some-name))))
            (try (throw (object (someName 41)))
              (catch (object some-name) (console:log someName some-name)))
            (try (throw (object (:someName 42)))
              (catch (object (:someName item)) (console:log item)))
            (try (throw (object ("someName" 43)))
              (catch (object ("someName" item)) (console:log item)))
            (try (throw (object (someName 44)))
              (catch (object (someName (default item 8))) (console:log item)))
            (try (throw (object (outer (object (someName 55)))))
              (catch (object (:outer (default (object some-name) (object (someName 7)))))
                (console:log someName some-name)))
            (= globalThis.someName 100)
            (try (throw (object (:outer (object (:someName 8)))))
              (catch (object (:outer (object (:someName some-name))))
                (console:log someName some-name)))
            (try (throw (object (_ 45)))
              (catch (object (_ privateStorage)) (console:log privateStorage)))
            (try (throw (array 1 46))
              (catch (array _ item) (console:log item)))
            "#;
        let mut forms = crate::reader::read(source).expect("role fixture parses");
        let plan = NamePlan::build(&forms).expect("roles match writer");
        plan.rewrite(&mut forms);
        let js = crate::codegen::emit_module_js(&forms).expect("real writer emits fixture");
        let output = execute_js(&js);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            stdout(&output),
            "foreign hello Lykn\nforeign Hello, Lykn!\nLykn\n/abc/g\nobject\nforeign 41\n42\n43\n44\nforeign 55\n100 8\n45\n46\n",
            "emitted JS: {js}"
        );
    }

    #[test]
    fn serialized_legacy_catch_pairs_survive_public_kernel_consumer() {
        let output = execute_public_kernel_json(
            "(try (throw (object (someName 41))) (catch (object (someName item)) (console:log item)))",
        );
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, b"41\n");
        assert!(output.stderr.is_empty());
    }

    #[test]
    fn exact_spelling_shadowing_and_escaped_physical_collision_are_distinct() {
        let mut forms = crate::reader::read(
            r#"(const some-name 1)
               (function pick (someName) (return some-name))
               (console:log (pick 2))
               (const alpha 1)
               (function escaped (\u0061lpha) (return alpha))"#,
        )
        .unwrap();
        let plan = NamePlan::build(&forms).unwrap();
        plan.rewrite(&mut forms);
        let js = crate::codegen::emit_module_js(&forms).unwrap();
        assert!(js.contains("someName__lyknName0"), "{js}");
        assert!(js.contains(r"\u0061lpha__lyknName0"), "{js}");
        assert!(js.contains("return someName;"));

        let same_exact = crate::reader::read(
            "(const some-name 1) (function pick (some-name) (return some-name))",
        )
        .unwrap();
        let plan = NamePlan::build(&same_exact).unwrap();
        assert_eq!(
            plan.bindings
                .iter()
                .filter(|binding| binding.raw == "some-name")
                .count(),
            2
        );
        assert_eq!(
            plan.selected_for_raw("some-name").map(String::as_str),
            Some("some-name")
        );
    }

    #[test]
    fn executed_shadow_foreign_hoist_tdz_defaults_and_dispatch_witnesses() {
        let shadow = execute_kernel(
            "(const some-name 1) (function pick (someName) (return some-name)) (console:log (pick 2))",
        );
        assert!(
            shadow.status.success(),
            "{}",
            String::from_utf8_lossy(&shadow.stderr)
        );
        assert_eq!(stdout(&shadow), "1\n");

        let same_exact = execute_kernel(
            "(const some-name 1) (function pick (some-name) (return some-name)) (console:log (pick 2))",
        );
        assert!(same_exact.status.success());
        assert_eq!(stdout(&same_exact), "2\n");

        let escaped = execute_kernel(
            r#"(const alpha 1) (function pick (\u0061lpha) (return alpha)) (console:log (pick 2))"#,
        );
        assert!(
            escaped.status.success(),
            "{}",
            String::from_utf8_lossy(&escaped.stderr)
        );
        assert_eq!(stdout(&escaped), "1\n");

        let foreign = execute_kernel(
            "(= globalThis:someName 41) (const some-name 1) (console:log someName some-name)",
        );
        assert!(
            foreign.status.success(),
            "{}",
            String::from_utf8_lossy(&foreign.stderr)
        );
        assert_eq!(stdout(&foreign), "41 1\n");

        let forward = execute_kernel(
            "(function entry () (return (helper))) (function helper () (return 41)) (console:log (entry))",
        );
        assert!(
            forward.status.success(),
            "{}",
            String::from_utf8_lossy(&forward.stderr)
        );
        assert_eq!(stdout(&forward), "41\n");

        let tdz = execute_kernel("(const value value)");
        assert!(!tdz.status.success());
        assert!(String::from_utf8_lossy(&tdz.stderr).contains("ReferenceError"));

        let defaults = execute_kernel(
            "(= globalThis:bodyOnly 7) (= globalThis:later 8) (function choose ((default first 40) (default second first) (default excluded bodyOnly) (default excludedVar later)) (const bodyOnly 99) (var later 13) (return (+ excluded excludedVar))) (console:log (choose))",
        );
        assert!(
            defaults.status.success(),
            "{}",
            String::from_utf8_lossy(&defaults.stderr)
        );
        assert_eq!(stdout(&defaults), "15\n");

        let parameter_var = execute_kernel(
            "(function choose ((default item 5)) (var item) (return item)) (console:log (choose))",
        );
        assert!(
            parameter_var.status.success(),
            "{}",
            String::from_utf8_lossy(&parameter_var.stderr)
        );
        assert_eq!(stdout(&parameter_var), "5\n");
        let parameter_var_forms =
            crate::reader::read("(function choose ((default item 5)) (var item) (return item))")
                .unwrap();
        let parameter_var_plan = NamePlan::build(&parameter_var_forms).unwrap();
        assert_eq!(
            parameter_var_plan
                .bindings
                .iter()
                .filter(|binding| binding.raw == "item")
                .count(),
            2
        );

        let selected_builtin = execute_kernel("(const + 0) (console:log (+ 1 2))");
        assert!(
            selected_builtin.status.success(),
            "{}",
            String::from_utf8_lossy(&selected_builtin.stderr)
        );
        assert_eq!(stdout(&selected_builtin), "3\n");

        let ignored = execute_kernel("(const some-name 1 someName) (console:log some-name)");
        assert!(
            ignored.status.success(),
            "{}",
            String::from_utf8_lossy(&ignored.stderr)
        );
        assert_eq!(stdout(&ignored), "1\n");
        let mut ignored_forms = crate::reader::read("(const some-name 1 someName)").unwrap();
        let ignored_plan = NamePlan::build(&ignored_forms).unwrap();
        ignored_plan.rewrite(&mut ignored_forms);
        let ignored_js = crate::codegen::emit_module_js(&ignored_forms).unwrap();
        assert!(ignored_js.contains("const someName = 1;"), "{ignored_js}");
        assert!(!ignored_js.contains("lyknName"), "{ignored_js}");

        let collision = crate::reader::read(
            "(const some-name 1) (const someName 2) (const someName__lyknName0 3)",
        )
        .unwrap();
        let collision_plan = NamePlan::build(&collision).unwrap();
        assert_eq!(
            collision_plan
                .selected_for_raw("someName")
                .map(String::as_str),
            Some("someName__lyknName1")
        );
    }

    #[test]
    fn correction01_branch_callee_slots_function_identity_and_undefined() {
        let implicit_arm = execute_kernel(
            "(const some-name 41) (if true (const someName some-name)) (console:log some-name)",
        );
        assert!(
            implicit_arm.status.success(),
            "{}",
            String::from_utf8_lossy(&implicit_arm.stderr)
        );
        assert_eq!(stdout(&implicit_arm), "41\n");

        let explicit_arm = execute_kernel(
            "(const some-name 41) (if true (block (const someName some-name))) (console:log some-name)",
        );
        assert!(
            explicit_arm.status.success(),
            "{}",
            String::from_utf8_lossy(&explicit_arm.stderr)
        );
        assert_eq!(stdout(&explicit_arm), "41\n");

        let arm_tdz = execute_kernel("(if true (const value value))");
        assert!(!arm_tdz.status.success());
        assert!(String::from_utf8_lossy(&arm_tdz.stderr).contains("ReferenceError"));

        let computed_callee = execute_kernel(
            "(= globalThis:someName 41) (const some-name 1) (console:log ((=> () someName)) some-name)",
        );
        assert!(
            computed_callee.status.success(),
            "{}",
            String::from_utf8_lossy(&computed_callee.stderr)
        );
        assert_eq!(stdout(&computed_callee), "41 1\n");

        let inert_slots_source =
            "(const some-name 1) (? someName) (= someName) (+= someName) (console:log some-name)";
        let mut inert_forms = crate::reader::read(inert_slots_source).unwrap();
        let inert_plan = NamePlan::build(&inert_forms).unwrap();
        assert_eq!(
            inert_plan.selected_for_raw("some-name").map(String::as_str),
            Some("some-name")
        );
        inert_plan.rewrite(&mut inert_forms);
        let inert_js = crate::codegen::emit_module_js(&inert_forms).unwrap();
        assert!(inert_js.contains("const someName = 1;"), "{inert_js}");
        assert_eq!(stdout(&execute_js(&inert_js)), "1\n");

        let one_operand_if = execute_kernel(
            "(const some-name 41) (= globalThis:someName false) (if someName) (console:log \"guarded\" some-name)",
        );
        assert!(
            one_operand_if.status.success(),
            "{}",
            String::from_utf8_lossy(&one_operand_if.stderr)
        );
        assert_eq!(stdout(&one_operand_if), "");
        // `kernel:if` is classified into the native `if` head before this
        // complete-kernel planner runs. Its raw writer API still treats the
        // unclassified spelling as `kernel.if(...)`; keep its operand walk
        // covered here and exercise emitted behavior through native admission.
        let escaped_if = crate::reader::read("(const some-name 41) (kernel:if someName)").unwrap();
        let escaped_plan = NamePlan::build(&escaped_if).unwrap();
        assert!(escaped_plan.foreign.values().any(|name| name == "someName"));
        let zero_operand_if = crate::reader::read("(const some-name 1) (if)").unwrap();
        let zero_operand_plan = NamePlan::build(&zero_operand_if).unwrap();
        assert_eq!(
            zero_operand_plan
                .selected_for_raw("some-name")
                .map(String::as_str),
            Some("some-name")
        );

        let partial_default =
            crate::reader::read("(function partial ((default item)) (var item) (return item))")
                .unwrap();
        let partial_plan = NamePlan::build(&partial_default).unwrap();
        assert_eq!(
            partial_plan
                .bindings
                .iter()
                .filter(|binding| binding.raw == "item")
                .count(),
            1
        );
        assert!(
            !partial_plan
                .scopes
                .iter()
                .any(|scope| scope.parameter_parent.is_some())
        );

        let simple_param_source =
            "(function owner (item) (function item () (return 7)) (var item) (return (item)))";
        let simple_param_forms = crate::reader::read(simple_param_source).unwrap();
        let simple_param_plan = NamePlan::build(&simple_param_forms).unwrap();
        assert_eq!(
            simple_param_plan
                .bindings
                .iter()
                .filter(|binding| binding.raw == "item")
                .count(),
            1
        );
        let simple_param = execute_kernel(
            "(function owner (item) (function item () (return 7)) (var item) (return (item))) (console:log (owner 2))",
        );
        assert!(
            simple_param.status.success(),
            "{}",
            String::from_utf8_lossy(&simple_param.stderr)
        );
        assert_eq!(stdout(&simple_param), "7\n");

        let block_local_source =
            "(function owner (item) (block (function item () (return 7))) (return item))";
        let block_local_forms = crate::reader::read(block_local_source).unwrap();
        let block_local_plan = NamePlan::build(&block_local_forms).unwrap();
        assert_eq!(
            block_local_plan
                .bindings
                .iter()
                .filter(|binding| binding.raw == "item")
                .count(),
            2
        );
        assert_eq!(
            stdout(&execute_kernel(
                "(function owner (item) (block (function item () (return 7))) (return item)) (console:log (owner 5))",
            )),
            "5\n"
        );

        let async_declaration =
            execute_kernel("(async (function later () (return 41))) (console:log (await (later)))");
        assert!(
            async_declaration.status.success(),
            "{}",
            String::from_utf8_lossy(&async_declaration.stderr)
        );
        assert_eq!(stdout(&async_declaration), "41\n");

        let branch_var = execute_kernel(
            "(function owner () (if true (block (var branch-name 41))) (return branch-name)) (console:log (owner))",
        );
        assert!(
            branch_var.status.success(),
            "{}",
            String::from_utf8_lossy(&branch_var.stderr)
        );
        assert_eq!(stdout(&branch_var), "41\n");
        let branch_var_forms = crate::reader::read(
            "(function owner () (if true (block (var branch-name 41))) (return branch-name))",
        )
        .unwrap();
        let branch_var_plan = NamePlan::build(&branch_var_forms).unwrap();
        assert_eq!(
            branch_var_plan
                .bindings
                .iter()
                .filter(|binding| binding.raw == "branch-name")
                .count(),
            1
        );

        let undefined_local = execute_kernel(
            "(const undefined! 41) (function pick (undefined) (return undefined)) (console:log (pick 2))",
        );
        assert!(
            undefined_local.status.success(),
            "{}",
            String::from_utf8_lossy(&undefined_local.stderr)
        );
        assert_eq!(stdout(&undefined_local), "2\n");

        let undefined_foreign = execute_kernel("(const undefined! 41) (console:log undefined)");
        assert!(
            undefined_foreign.status.success(),
            "{}",
            String::from_utf8_lossy(&undefined_foreign.stderr)
        );
        assert_eq!(stdout(&undefined_foreign), "undefined\n");
    }

    #[test]
    fn writer_loop_switch_and_catch_scopes_preserve_outer_reads() {
        let loop_result = execute_kernel(
            "(const outer-name 41) (for-of outerName (array 1) (console:log outer-name))",
        );
        assert!(
            loop_result.status.success(),
            "{}",
            String::from_utf8_lossy(&loop_result.stderr)
        );
        assert_eq!(stdout(&loop_result), "41\n");

        let switch_result = execute_kernel(
            "(const outer-name 41) (switch 0 (0 (let outerName 1) (console:log outer-name)))",
        );
        assert!(
            switch_result.status.success(),
            "{}",
            String::from_utf8_lossy(&switch_result.stderr)
        );
        assert_eq!(stdout(&switch_result), "41\n");

        let catch_result = execute_kernel(
            "(const outer-name 41) (try (throw 0) (catch outerName (console:log outer-name)))",
        );
        assert!(
            catch_result.status.success(),
            "{}",
            String::from_utf8_lossy(&catch_result.stderr)
        );
        assert_eq!(stdout(&catch_result), "41\n");
    }

    #[test]
    fn disjoint_physical_preferences_do_not_force_cross_region_renames() {
        let forms = crate::reader::read(
            "(= globalThis:someName 41) (function isolated (some-name) (return some-name)) (console:log someName) (function sibling (someName) (return someName))",
        )
        .unwrap();
        let plan = NamePlan::build(&forms).unwrap();
        assert_eq!(
            plan.selected_for_raw("some-name").map(String::as_str),
            Some("some-name")
        );
        assert_eq!(
            plan.selected_for_raw("someName").map(String::as_str),
            Some("someName")
        );
    }

    #[test]
    fn function_parameter_and_body_declaration_region_keys_are_separate() {
        let mut forms = crate::reader::read(
            "(function choose (some-name) (const someName 7) (return some-name)) (console:log (choose 41))",
        )
        .unwrap();
        let plan = NamePlan::build(&forms).unwrap();
        assert_eq!(
            plan.selected_for_raw("some-name").map(String::as_str),
            Some("some-name")
        );
        assert_eq!(
            plan.selected_for_raw("someName").map(String::as_str),
            Some("someName__lyknName0")
        );
        plan.rewrite(&mut forms);
        let js = crate::codegen::emit_module_js(&forms).unwrap();
        assert!(js.contains("const someName__lyknName0 = 7;"), "{js}");
        assert_eq!(stdout(&execute_js(&js)), "41\n");
    }

    #[test]
    fn compiler_undefined_fallback_avoids_a_source_binding_capture() {
        let mut forms = crate::reader::read("(const undefined 9) (console:log undefined)").unwrap();
        let span = crate::reader::source_loc::Span::default();
        forms.push(SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("console:log", span),
                SExpr::compiler_undefined(span),
            ],
            span,
        });
        let plan = NamePlan::build(&forms).unwrap();
        plan.rewrite(&mut forms);
        let js = crate::codegen::emit_module_js(&forms).unwrap();
        assert!(js.contains("console.log(void 0);"), "{js}");
        assert_eq!(stdout(&execute_js(&js)), "9\nundefined\n");

        let mut unshadowed = vec![SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("console:log", span),
                SExpr::compiler_undefined(span),
            ],
            span,
        }];
        let plan = NamePlan::build(&unshadowed).unwrap();
        plan.rewrite(&mut unshadowed);
        assert_eq!(
            crate::codegen::emit_module_js(&unshadowed).unwrap(),
            "console.log(undefined);\n"
        );
    }

    #[test]
    fn native_emitter_semantic_undefined_is_safe_beside_exact_source_parameter() {
        use crate::ast::surface::{
            FuncClause, ParamShape, SurfaceForm, TypeAnnotation, TypedParam,
        };
        let span = crate::reader::source_loc::Span::default();
        let source = vec![
            SurfaceForm::Func {
                name: "empty".to_owned(),
                name_span: span,
                clauses: vec![FuncClause {
                    args: vec![ParamShape::Simple(TypedParam {
                        type_ann: TypeAnnotation {
                            name: "any".to_owned(),
                            span,
                            occurrence: None,
                            application: None,
                        },
                        name: "undefined".to_owned(),
                        name_span: span,
                        default_value: None,
                        is_rest: false,
                    })],
                    returns: None,
                    pre: None,
                    post: None,
                    body: Vec::new(),
                    span,
                }],
                span,
            },
            SurfaceForm::FunctionCall {
                head: SExpr::atom("console:log", span),
                args: vec![SExpr::List {
                    origin: None,
                    values: vec![
                        SExpr::atom("empty", span),
                        SExpr::Number { value: 7.0, span },
                    ],
                    span,
                }],
                span,
            },
        ];
        let unit = crate::analysis::analyze(source).expect("synthetic semantic source analyzes");
        let kernel = crate::emitter::emit(&unit, false).expect("native emitter plans whole unit");
        let js = crate::codegen::emit_module_js(&kernel).expect("writer emits planned unit");
        assert!(js.contains("function empty(undefined)"), "{js}");
        assert!(js.contains("return void 0;"), "{js}");
        assert_eq!(stdout(&execute_js(&js)), "undefined\n");
    }

    #[test]
    fn opaque_index_conflict_is_diagnosed_but_structural_and_quoted_reads_execute() {
        let ambiguous = crate::reader::read(
            "(= globalThis:someName 1) (const box (array 41 7)) (function read-box (some-name) (array someName box[someName|0]))",
        )
        .unwrap();
        let ambiguous_plan = NamePlan::build(&ambiguous).unwrap();
        let diagnostic = ambiguous_plan.diagnostic().expect("opaque rename conflict");
        assert!(diagnostic.message.contains("opaque JavaScript reference"));
        assert!(
            diagnostic
                .suggestion
                .as_deref()
                .unwrap_or_default()
                .contains("structural `get`")
        );

        let multiple = crate::reader::read(
            "(= globalThis:someName 1) (const box (array 41 7)) (function read-box (some-name) (return (array someName box[0|someName])))",
        )
        .unwrap();
        let multiple_plan = NamePlan::build(&multiple).unwrap();
        assert!(
            multiple_plan
                .diagnostic()
                .is_some_and(|diagnostic| diagnostic
                    .message
                    .contains("opaque JavaScript reference"))
        );

        let emitted_operand = execute_kernel(
            "(= globalThis:someName 1) (= globalThis:firstPLUSSomeName 0) (const box (array 41 7)) (function read-box (some-name) (console:log (JSON:stringify (array someName box[first+someName])))) (read-box 0)",
        );
        assert!(
            emitted_operand.status.success(),
            "{}",
            String::from_utf8_lossy(&emitted_operand.stderr)
        );
        assert_eq!(stdout(&emitted_operand), "[1,41]\n");

        let explicit = execute_kernel(
            "(= globalThis:someName 1) (const box (array 41 7)) (function read-box (some-name) (console:log (JSON:stringify (array someName (get box some-name))))) (read-box 0)",
        );
        assert!(
            explicit.status.success(),
            "{}",
            String::from_utf8_lossy(&explicit.stderr)
        );
        assert_eq!(stdout(&explicit), "[1,41]\n");

        let quoted = execute_kernel(
            "(= globalThis:someName 1) (const box (object (:someName 33))) (function read-box (some-name) (console:log (JSON:stringify (array someName some-name box[\"someName\"])))) (read-box 0)",
        );
        assert!(
            quoted.status.success(),
            "{}",
            String::from_utf8_lossy(&quoted.stderr)
        );
        assert_eq!(stdout(&quoted), "[1,0,33]\n");

        let keyword = execute_kernel(
            "(const some-name 41) (const box (object (:someName 33))) (console:log (get box :some-name) some-name)",
        );
        assert!(
            keyword.status.success(),
            "{}",
            String::from_utf8_lossy(&keyword.stderr)
        );
        assert_eq!(stdout(&keyword), "33 41\n");

        let eval_free =
            crate::reader::read("(function read-name (some-name) (return (eval \"someName\")))")
                .unwrap();
        let eval_plan = NamePlan::build(&eval_free).unwrap();
        assert!(eval_plan.diagnostic().is_none());

        let escaped_eval = crate::reader::read(
            r#"(function read-name (some-name) (return (\u0065val "someName")))"#,
        )
        .unwrap();
        assert!(
            NamePlan::build(&escaped_eval)
                .unwrap()
                .diagnostic()
                .is_none()
        );

        let normalized_eval =
            crate::reader::read("(function read-name (eval!) (return (eval \"someName\")))")
                .unwrap();
        let normalized_eval_plan = NamePlan::build(&normalized_eval).unwrap();
        assert!(normalized_eval_plan.diagnostic().is_some());

        let eval_conflict = crate::reader::read(
            "(= globalThis:someName 41) (function read-name (some-name) (array someName (eval \"someName\")))",
        )
        .unwrap();
        let eval_plan = NamePlan::build(&eval_conflict).unwrap();
        assert!(eval_plan.diagnostic().is_some_and(|diagnostic| {
            diagnostic
                .suggestion
                .as_deref()
                .unwrap_or_default()
                .contains("explicit Lykn reference")
        }));

        let pinned = execute_kernel(
            "(const some-name 0) (const box (array 41 7)) (function read-box (someName) (console:log (JSON:stringify (array some-name box[someName|0] (get box someName))))) (read-box 1)",
        );
        assert!(
            pinned.status.success(),
            "{}",
            String::from_utf8_lossy(&pinned.stderr)
        );
        assert_eq!(stdout(&pinned), "[0,7,7]\n");
    }

    #[test]
    fn explicit_object_keys_are_data_while_shorthand_tracks_its_binding() {
        let output = execute_kernel(
            "(= globalThis:someName 99) (const someName 41) (console:log (JSON:stringify (object (someName 7)))) (console:log (JSON:stringify (object someName))) (console:log some-name)",
        );
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let output = stdout(&output);
        assert_eq!(output, "{\"someName\":7}\n{\"someName\":41}\n99\n");

        let proto = execute_kernel(
            "(const --proto__ 7) (const __proto__ 41) (const record (object __proto__)) (console:log (Object:hasOwn record \"__proto__\") (get record \"__proto__\") (JSON:stringify record))",
        );
        assert!(
            proto.status.success(),
            "{}",
            String::from_utf8_lossy(&proto.stderr)
        );
        assert_eq!(stdout(&proto), "true 41 {\"__proto__\":41}\n");

        let assignment = execute_kernel(
            "(= globalThis:someName 99) (let someName 0) (= (object someName) (object (:someName 41))) (console:log some-name someName)",
        );
        assert!(
            assignment.status.success(),
            "{}",
            String::from_utf8_lossy(&assignment.stderr)
        );
        assert_eq!(stdout(&assignment), "99 41\n");

        let defaults = execute_kernel(
            "(= globalThis:someName 99) (const (object (default someName 41)) (object)) (console:log some-name someName)",
        );
        assert!(
            defaults.status.success(),
            "{}",
            String::from_utf8_lossy(&defaults.stderr)
        );
        assert_eq!(stdout(&defaults), "99 41\n");

        let alias_default = execute_kernel(
            "(= globalThis:someName 99) (const (object (alias someName some-name 41)) (object)) (console:log someName some-name)",
        );
        assert!(
            alias_default.status.success(),
            "{}",
            String::from_utf8_lossy(&alias_default.stderr)
        );
        assert_eq!(stdout(&alias_default), "99 41\n");

        let assignment_default = execute_kernel(
            "(= globalThis:someName 99) (let someName 0) (= (object (default someName 41)) (object)) (console:log some-name someName)",
        );
        assert!(
            assignment_default.status.success(),
            "{}",
            String::from_utf8_lossy(&assignment_default.stderr)
        );
        assert_eq!(stdout(&assignment_default), "99 41\n");
    }

    #[test]
    fn imports_and_class_method_locals_follow_their_writer_binding_slots() {
        let mut imported = crate::reader::read(
            "(import \"./dep.js\" ((alias exported someName))) (console:log some-name)",
        )
        .unwrap();
        let plan = NamePlan::build(&imported).unwrap();
        plan.rewrite(&mut imported);
        let js = crate::codegen::emit_module_js(&imported).unwrap();
        assert!(js.contains("exported as someName__lyknName0"), "{js}");
        assert!(js.contains("console.log(someName)"), "{js}");

        let mut class = crate::reader::read(
            "(const someName 41) (class Thing () (run (someName) (return someName))) (console:log some-name)",
        )
        .unwrap();
        let plan = NamePlan::build(&class).unwrap();
        plan.rewrite(&mut class);
        let js = crate::codegen::emit_module_js(&class).unwrap();
        assert!(js.contains("const someName__lyknName0 = 41;"), "{js}");
        assert!(js.contains("run(someName)"), "{js}");
        assert!(js.contains("return someName;"), "{js}");
        assert!(js.contains("console.log(someName)"), "{js}");
    }

    #[test]
    fn named_default_generator_and_async_wrappers_resolve_module_names() {
        let generator = execute_kernel(
            "(const some-name 41) (export default (function* genName () (yield some-name))) (console:log (get ((get (genName) \"next\")) \"value\"))",
        );
        assert!(
            generator.status.success(),
            "{}",
            String::from_utf8_lossy(&generator.stderr)
        );
        assert_eq!(stdout(&generator), "41\n");

        let asynchronous = execute_kernel(
            "(const some-name 41) (export default (async (function asyncName () (return some-name)))) (console:log (await (asyncName)))",
        );
        assert!(
            asynchronous.status.success(),
            "{}",
            String::from_utf8_lossy(&asynchronous.stderr)
        );
        assert_eq!(stdout(&asynchronous), "41\n");
    }

    #[test]
    fn inline_and_live_exports_rewrite_only_their_local_binding_slots() {
        let inline = execute_kernel("(export (const some-name 41)) (console:log some-name)");
        assert!(
            inline.status.success(),
            "{}",
            String::from_utf8_lossy(&inline.stderr)
        );
        assert_eq!(stdout(&inline), "41\n");

        let mut live = crate::reader::read(
            "(= globalThis:someName 99) (const some-name 41) (export (names (alias some-name public-name))) (console:log someName some-name)",
        )
        .unwrap();
        let plan = NamePlan::build(&live).unwrap();
        plan.rewrite(&mut live);
        let js = crate::codegen::emit_module_js(&live).unwrap();
        assert!(
            js.contains("export {someName__lyknName0 as publicName};"),
            "{js}"
        );
        let runtime = execute_js(&js);
        assert!(
            runtime.status.success(),
            "{}",
            String::from_utf8_lossy(&runtime.stderr)
        );
        assert_eq!(stdout(&runtime), "99 41\n");
    }

    #[test]
    fn source_declaration_names_stay_public_in_dts_when_kernel_locals_are_renamed() {
        let parsed =
            crate::reader::read("(export (bind some-name 41)) (bind someName 99)").unwrap();
        let resolved = crate::resolver::resolve(&parsed);
        let classified = crate::classifier::classify(&resolved).unwrap();
        let unit = crate::analysis::analyze(classified).unwrap();
        let (dts, warnings) = crate::emitter::dts::emit_dts_module(&unit, "fixture.lykn");
        assert!(warnings.is_empty());
        assert!(dts.contains("export const someName:"), "{dts}");
        assert!(!dts.contains("lyknName"), "{dts}");

        let kernel = crate::emitter::emit(&unit, false).unwrap();
        let js = crate::codegen::emit_module_js(&kernel).unwrap();
        assert!(js.contains("someName__lyknName0"), "{js}");
    }

    #[test]
    fn tagged_bound_callee_rewrites_and_fresh_plans_are_deterministic() {
        let source =
            "(const some-name 1) (function someName () (return 41)) (console:log (someName))";
        let mut first = crate::reader::read(source).unwrap();
        if let SExpr::List { values, .. } = &mut first[2]
            && let SExpr::List { values: call, .. } = &mut values[1]
        {
            call[0] = call[0]
                .clone()
                .with_name_res(crate::ast::sexpr::NameRes::BindingRef);
        }
        let plan = NamePlan::build(&first).unwrap();
        plan.rewrite(&mut first);
        let js = crate::codegen::emit_module_js(&first).unwrap();
        assert!(js.contains("someName__lyknName0()"), "{js}");

        let run = execute_js(&js);
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(stdout(&run), "41\n");

        let fresh_a = crate::reader::read(source).unwrap();
        let fresh_b = crate::reader::read(source).unwrap();
        let mut rewritten_a = fresh_a.clone();
        let mut rewritten_b = fresh_b.clone();
        NamePlan::build(&fresh_a).unwrap().rewrite(&mut rewritten_a);
        NamePlan::build(&fresh_b).unwrap().rewrite(&mut rewritten_b);
        assert_eq!(
            crate::codegen::emit_module_js(&rewritten_a).unwrap(),
            crate::codegen::emit_module_js(&rewritten_b).unwrap()
        );

        let mut contextual =
            crate::reader::read("(const get 1) (console:log (get 2) get:foo)").unwrap();
        if let SExpr::List { values, .. } = &mut contextual[1]
            && let SExpr::List { values: call, .. } = &mut values[1]
        {
            call[0] = call[0]
                .clone()
                .with_name_res(crate::ast::sexpr::NameRes::BindingRef);
        }
        NamePlan::build(&contextual)
            .unwrap()
            .rewrite(&mut contextual);
        let contextual_js = crate::codegen::emit_module_js(&contextual).unwrap();
        assert!(contextual_js.contains("const get = 1;"), "{contextual_js}");
        assert!(
            contextual_js.contains("console.log(get(2), get.foo);"),
            "{contextual_js}"
        );
    }

    #[test]
    fn label_control_slots_do_not_enter_the_value_binding_namespace() {
        let mut forms = crate::reader::read("(const label 1) (label outer (break outer))").unwrap();
        let plan = NamePlan::build(&forms).unwrap();
        plan.rewrite(&mut forms);
        let js = crate::codegen::emit_module_js(&forms).unwrap();
        assert!(js.contains("const label = 1;"), "{js}");
        assert!(js.contains("outer: break outer;"), "{js}");
    }

    #[test]
    fn nested_normalized_labels_keep_distinct_break_and_continue_targets() {
        let broken = execute_kernel(
            "(= globalThis:result 0) (label some-name (label someName (block (= globalThis:result 1) (break some-name) (= globalThis:result 2)))) (console:log globalThis:result)",
        );
        assert!(
            broken.status.success(),
            "{}",
            String::from_utf8_lossy(&broken.stderr)
        );
        assert_eq!(stdout(&broken), "1\n");

        let continued = execute_kernel(
            "(= globalThis:count 0) (label loop-name (while true (block (++ globalThis:count) (label loopName (block (if (=== globalThis:count 1) (continue loop-name) (break loopName)))) (break loop-name)))) (console:log globalThis:count)",
        );
        assert!(
            continued.status.success(),
            "{}",
            String::from_utf8_lossy(&continued.stderr)
        );
        assert_eq!(stdout(&continued), "2\n");
    }

    #[test]
    fn selected_operator_head_keeps_writer_dispatch() {
        let mut forms = crate::reader::read("(const + 1) (+ 2 3)").unwrap();
        let plan = NamePlan::build(&forms).unwrap();
        plan.rewrite(&mut forms);
        let js = crate::codegen::emit_module_js(&forms).unwrap();
        assert!(js.contains("const PLUS = 1;"), "{js}");
        assert!(js.contains("2 + 3"), "{js}");
    }
}
