use super::gensym::EmitterGensym;
use crate::ast::sexpr::{AnnotationOccurrenceId, CompletionValueId, IntrinsicId, QualifiedCallId};
use crate::error::LyknError;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub(super) struct QualifiedPatternEmission {
    pub(super) owner_token: String,
    pub(super) tag: String,
    pub(super) fields: Vec<String>,
}

#[derive(Debug, Clone)]
pub(super) struct NamedFieldGuard {
    pub(super) name: String,
    pub(super) type_name: String,
    pub(super) active_owner_ordinal: Option<usize>,
}

#[derive(Debug, Clone)]
pub(super) struct NamedCaseGuard {
    pub(super) tag: String,
    pub(super) fields: Vec<NamedFieldGuard>,
}

#[derive(Debug, Clone)]
pub(super) struct NamedTypeGuard {
    pub(super) owner_token: String,
    pub(super) cases: Vec<NamedCaseGuard>,
    pub(super) type_parameters: Vec<String>,
}

#[derive(Debug, Clone)]
pub(super) enum ProducerFieldGuard {
    Builtin(String),
    Owner(usize),
    Parameter,
    Legacy,
    Missing,
}

/// Describes how the result of an emitted expression will be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExprContext {
    /// Value is unused (top-level form, statement body).
    Statement,
    /// Value is used (bind RHS, function argument).
    Value,
    /// Last expression in a function body with `:returns` — needs `return`.
    Tail,
}

/// Mutable state threaded through the emitter.
#[derive(Debug)]
pub struct EmitterContext {
    pub(super) fp_calls: HashMap<IntrinsicId, Option<String>>,
    pub(super) fp_captures: HashMap<String, String>,
    /// How the current expression's result will be consumed.
    pub expr_context: ExprContext,
    /// Whether to omit type-check assertions and contract checks.
    pub strip_assertions: bool,
    /// The current top-level type declaration has qualified local activation.
    pub(super) active_local_type: bool,
    pub(super) frozen_outer_type: bool,
    pub(super) public_local_type: bool,
    pub(super) active_local_owner_token: Option<String>,
    pub(super) qualified_patterns: HashMap<u64, QualifiedPatternEmission>,
    pub(super) imported_cases: HashMap<QualifiedCallId, Vec<(String, String)>>,
    pub(super) annotation_owner_ordinals: HashMap<AnnotationOccurrenceId, usize>,
    pub(super) named_type_guards: HashMap<usize, NamedTypeGuard>,
    pub(super) producer_field_guards: Option<Vec<Vec<ProducerFieldGuard>>>,
    pub(super) callable_type_parameters: Vec<String>,
    /// Deterministic name generator for intermediate bindings.
    pub gensym: EmitterGensym,
    /// Whether we're currently inside a class body (enables `assign`).
    pub in_class_body: bool,
    /// Keep statement-position matches on their legacy path while a checked
    /// function exit still owns the value returned by its body.
    pub(super) legacy_statement_match: bool,
    /// Permit direct return destinations only inside a selected ordinary
    /// single-clause function body.
    pub(super) direct_return_region: bool,
    pub(super) first_fatal: Option<LyknError>,
    pub(super) completion_value_counter: u64,
    pub(super) completion_value_name_counter: u64,
}

impl EmitterContext {
    pub fn new(strip_assertions: bool) -> Self {
        Self {
            fp_calls: HashMap::new(),
            fp_captures: HashMap::new(),
            expr_context: ExprContext::Statement,
            gensym: EmitterGensym::new(),
            strip_assertions,
            active_local_type: false,
            frozen_outer_type: false,
            public_local_type: false,
            active_local_owner_token: None,
            qualified_patterns: HashMap::new(),
            imported_cases: HashMap::new(),
            annotation_owner_ordinals: HashMap::new(),
            named_type_guards: HashMap::new(),
            producer_field_guards: None,
            callable_type_parameters: Vec::new(),
            in_class_body: false,
            legacy_statement_match: false,
            direct_return_region: false,
            first_fatal: None,
            completion_value_counter: 0,
            completion_value_name_counter: 0,
        }
    }

    pub(super) fn next_completion_value_id(&mut self) -> CompletionValueId {
        let id = CompletionValueId::new(self.completion_value_counter);
        self.completion_value_counter = self
            .completion_value_counter
            .checked_add(1)
            .expect("completion value identity space exhausted");
        id
    }

    pub(super) fn record_fatal(&mut self, error: LyknError) {
        if self.first_fatal.is_none() {
            self.first_fatal = Some(error);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_context_defaults() {
        let ctx = EmitterContext::new(false);
        assert_eq!(ctx.expr_context, ExprContext::Statement);
        assert!(!ctx.strip_assertions);
    }

    #[test]
    fn test_strip_assertions_flag() {
        let ctx = EmitterContext::new(true);
        assert!(ctx.strip_assertions);
    }

    #[test]
    fn test_expr_context_equality() {
        assert_eq!(ExprContext::Statement, ExprContext::Statement);
        assert_ne!(ExprContext::Statement, ExprContext::Value);
        assert_ne!(ExprContext::Value, ExprContext::Tail);
    }
}
