use std::collections::HashMap;

use crate::{
    ast::{
        sexpr::SExpr,
        surface::{ArrayParamElement, DestructuredField, ParamShape, SurfaceForm, TypeAnnotation},
    },
    binding::{BindingKind, binding_names_in_pattern},
    classifier, resolver,
};

use super::{
    BuiltinDtsType,
    local_types::{LocalTypes, OwnerRef},
};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(super) struct FieldLocator {
    pub(super) source_ordinal: usize,
    pub(super) constructor_index: usize,
    pub(super) field_index: usize,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub(super) struct FunctionLocator {
    source_ordinal: usize,
    path: Vec<FunctionPathStep>,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
enum FunctionPathStep {
    Body {
        clause: usize,
        expression: usize,
    },
    ParameterDefault {
        clause: usize,
        parameter: usize,
        nested: Vec<usize>,
    },
    Precondition {
        clause: usize,
    },
    Postcondition {
        clause: usize,
    },
    ModuleBindInitializer {
        pair: usize,
    },
    BindInitializer {
        pair: usize,
    },
    DoBody {
        expression: usize,
    },
    MatchSubject,
    MatchGuard {
        clause: usize,
    },
    MatchBody {
        clause: usize,
        expression: usize,
    },
    Child(usize),
}

struct ClassifiedClause<'a> {
    args: &'a [ParamShape],
    pre: Option<&'a SExpr>,
    body: &'a [SExpr],
    post: Option<&'a SExpr>,
}

#[derive(Debug)]
pub(super) struct LexicalOwners {
    fields: HashMap<FieldLocator, OwnerRef>,
    function_headers: HashMap<FunctionLocator, HashMap<String, OwnerRef>>,
    forward_owners: HashMap<String, OwnerRef>,
    visible: HashMap<String, Option<OwnerRef>>,
}

#[derive(Debug, Default)]
pub(super) struct OwnerFacts {
    fields: HashMap<FieldLocator, OwnerRef>,
    function_headers: HashMap<FunctionLocator, HashMap<String, OwnerRef>>,
}

impl LexicalOwners {
    pub(super) fn new(forward_owners: HashMap<String, OwnerRef>) -> Self {
        Self {
            fields: HashMap::new(),
            function_headers: HashMap::new(),
            forward_owners,
            visible: HashMap::new(),
        }
    }

    pub(super) fn observe_form(
        &mut self,
        forms: &[SurfaceForm],
        source_ordinal: usize,
        form: &SurfaceForm,
        local_types: &LocalTypes,
    ) {
        if self.forward_owners.is_empty() {
            return;
        }
        if let Some(declaration) = local_types.declaration_at_forms(forms, source_ordinal) {
            for (constructor_index, constructor) in declaration.constructors.iter().enumerate() {
                for (field_index, field) in constructor.fields.iter().enumerate() {
                    if BuiltinDtsType::parse(&field.type_ann.name).is_some() {
                        continue;
                    }
                    if let Some(owner) =
                        lookup_owner(&field.type_ann.name, &self.visible, &self.forward_owners)
                    {
                        self.fields.insert(
                            FieldLocator {
                                source_ordinal,
                                constructor_index,
                                field_index,
                            },
                            owner,
                        );
                    }
                }
            }
            if let Some(owner) = self.forward_owners.get(declaration.name).cloned() {
                self.visible
                    .insert(declaration.name.to_string(), Some(owner));
            }
        } else {
            if !self.observe_top_level_bindings(form, source_ordinal) {
                self.observe_top_level_function(form, source_ordinal);
                collect_visible_bindings(form, true, &self.forward_owners, &mut self.visible);
            }
        }
    }

    fn observe_top_level_bindings(&mut self, form: &SurfaceForm, source_ordinal: usize) -> bool {
        let locator = FunctionLocator::root(source_ordinal);
        match form {
            SurfaceForm::Bind { name, value, .. } => {
                self.observe_binding_pair(name, value, 0, &locator);
                true
            }
            SurfaceForm::BindGroup { bindings, .. } => {
                for (pair, binding) in bindings.iter().enumerate() {
                    self.observe_binding_pair(&binding.name, &binding.value, pair, &locator);
                }
                true
            }
            SurfaceForm::Export { inner, .. } => match inner.as_ref() {
                SurfaceForm::Bind { name, value, .. } => {
                    let inline = locator.nested(FunctionPathStep::Child(1));
                    self.observe_binding_pair(name, value, 0, &inline);
                    true
                }
                SurfaceForm::BindGroup { bindings, .. } => {
                    let inline = locator.nested(FunctionPathStep::Child(1));
                    for (pair, binding) in bindings.iter().enumerate() {
                        self.observe_binding_pair(&binding.name, &binding.value, pair, &inline);
                    }
                    true
                }
                _ => false,
            },
            _ => false,
        }
    }

    fn observe_binding_pair(
        &mut self,
        pattern: &SExpr,
        value: &SExpr,
        pair: usize,
        locator: &FunctionLocator,
    ) {
        let mut visible = std::mem::take(&mut self.visible);
        self.observe_expr(
            value,
            &mut visible,
            &locator.nested(FunctionPathStep::ModuleBindInitializer { pair }),
        );
        self.visible = visible;
        let owner = alias_owner(pattern, value, &self.visible, &self.forward_owners);
        introduce_pattern(pattern, owner, &mut self.visible);
    }

    fn observe_top_level_function(&mut self, form: &SurfaceForm, source_ordinal: usize) {
        let Some(function) = function_payload(form) else {
            return;
        };
        let locator = FunctionLocator::root(source_ordinal);
        let mut incoming = self.visible.clone();
        self.observe_surface_function(function, &mut incoming, &locator);
    }

    fn observe_classified_clause(
        &mut self,
        clause: ClassifiedClause<'_>,
        clause_index: usize,
        header_scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        let mut clause_scope = header_scope.clone();
        for shape in clause.args {
            introduce_shape_bindings(shape, &mut clause_scope);
        }
        for (parameter_index, shape) in clause.args.iter().enumerate() {
            self.observe_shape_defaults(
                shape,
                clause_index,
                parameter_index,
                &mut clause_scope,
                locator,
                &mut Vec::new(),
            );
        }
        if let Some(pre) = clause.pre {
            self.observe_expr(
                pre,
                &mut clause_scope,
                &locator.nested(FunctionPathStep::Precondition {
                    clause: clause_index,
                }),
            );
        }
        self.observe_sequence(
            clause.body.iter().enumerate().map(|(index, expression)| {
                (
                    expression,
                    locator.nested(FunctionPathStep::Body {
                        clause: clause_index,
                        expression: index,
                    }),
                )
            }),
            &mut clause_scope,
        );
        if let Some(post) = clause.post {
            self.observe_expr(
                post,
                &mut clause_scope,
                &locator.nested(FunctionPathStep::Postcondition {
                    clause: clause_index,
                }),
            );
        }
    }

    fn observe_shape_defaults(
        &mut self,
        shape: &ParamShape,
        clause: usize,
        parameter: usize,
        scope: &mut HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
        nested: &mut Vec<usize>,
    ) {
        match shape {
            ParamShape::Simple(parameter_shape) => {
                if let Some(value) = &parameter_shape.default_value {
                    self.observe_parameter_default(
                        value, clause, parameter, nested, scope, locator,
                    );
                }
            }
            ParamShape::DestructuredObject { fields, .. } => {
                for (index, field) in fields.iter().enumerate() {
                    nested.push(index);
                    match field {
                        DestructuredField::Simple(parameter_shape) => {
                            if let Some(value) = &parameter_shape.default_value {
                                self.observe_parameter_default(
                                    value, clause, parameter, nested, scope, locator,
                                );
                            }
                        }
                        DestructuredField::Nested { pattern, .. } => self.observe_shape_defaults(
                            pattern, clause, parameter, scope, locator, nested,
                        ),
                    }
                    nested.pop();
                }
            }
            ParamShape::DestructuredArray { elements, .. } => {
                for (index, element) in elements.iter().enumerate() {
                    nested.push(index);
                    match element {
                        ArrayParamElement::Typed(parameter_shape)
                        | ArrayParamElement::Rest(parameter_shape) => {
                            if let Some(value) = &parameter_shape.default_value {
                                self.observe_parameter_default(
                                    value, clause, parameter, nested, scope, locator,
                                );
                            }
                        }
                        ArrayParamElement::Nested { pattern, .. }
                        | ArrayParamElement::NestedWithAlias { pattern, .. } => {
                            self.observe_shape_defaults(
                                pattern, clause, parameter, scope, locator, nested,
                            );
                        }
                        ArrayParamElement::Skip(_) => {}
                    }
                    nested.pop();
                }
            }
        }
    }

    fn observe_parameter_default(
        &mut self,
        value: &SExpr,
        clause: usize,
        parameter: usize,
        nested: &[usize],
        scope: &mut HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        self.observe_expr(
            value,
            scope,
            &locator.nested(FunctionPathStep::ParameterDefault {
                clause,
                parameter,
                nested: nested.to_vec(),
            }),
        );
    }

    fn capture_header(
        &mut self,
        locator: &FunctionLocator,
        function: &SurfaceForm,
        scope: &HashMap<String, Option<OwnerRef>>,
    ) {
        let mut names = Vec::new();
        collect_header_annotations(function, &mut names);
        let mut captured = HashMap::new();
        for annotation in names {
            if BuiltinDtsType::parse(&annotation.name).is_some() {
                continue;
            }
            if let Some(owner) = lookup_owner(&annotation.name, scope, &self.forward_owners) {
                captured.insert(annotation.name.to_string(), owner);
            }
        }
        if !captured.is_empty() {
            self.function_headers.insert(locator.clone(), captured);
        }
    }

    fn observe_sequence<'a>(
        &mut self,
        expressions: impl IntoIterator<Item = (&'a SExpr, FunctionLocator)>,
        scope: &mut HashMap<String, Option<OwnerRef>>,
    ) {
        for (expression, locator) in expressions {
            if is_binding_head(expression) {
                self.observe_binding_form(expression, scope, &locator);
                continue;
            }
            self.observe_expr(expression, scope, &locator);
            for site in resolver::enclosing_declaration_sites_if(expression, &|name| {
                has_ordinary_binding(scope, name)
            }) {
                scope.insert(site.name, None);
            }
        }
    }

    fn observe_binding_form(
        &mut self,
        expression: &SExpr,
        scope: &mut HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        let Some(values) = expression.as_list() else {
            return;
        };
        let slots = if let Some(slots) = resolver::grouped_bind_slots(values) {
            slots
        } else if values.len() == 3 {
            vec![resolver::BindGroupSlot {
                name_index: 1,
                value_index: 2,
            }]
        } else if values.len() == 4 && values[1].is_keyword() {
            vec![resolver::BindGroupSlot {
                name_index: 2,
                value_index: 3,
            }]
        } else {
            return;
        };
        for (pair, slot) in slots.iter().enumerate() {
            let (Some(pattern), Some(value)) =
                (values.get(slot.name_index), values.get(slot.value_index))
            else {
                continue;
            };
            self.observe_expr(
                value,
                scope,
                &locator.nested(FunctionPathStep::BindInitializer { pair }),
            );
            let owner = alias_owner(pattern, value, scope, &self.forward_owners);
            introduce_pattern(pattern, owner, scope);
        }
    }

    fn observe_expr(
        &mut self,
        expression: &SExpr,
        scope: &mut HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        let Some(values) = expression.as_list() else {
            return;
        };
        let Some(head) = values.first().and_then(SExpr::as_form_head) else {
            return;
        };
        if !matches!(
            head,
            "func" | "genfunc" | "fn" | "genfn" | "lambda" | "do" | "match" | "export"
        ) {
            return;
        }
        let Some(classified) = classifier::classify_nested_statement(expression) else {
            return;
        };
        match classified {
            function @ (SurfaceForm::Func { .. }
            | SurfaceForm::Genfunc { .. }
            | SurfaceForm::Fn { .. }
            | SurfaceForm::Genfn { .. }
            | SurfaceForm::Lambda { .. }) => {
                self.observe_surface_function(&function, scope, locator);
            }
            SurfaceForm::Do { body, .. } if head == "do" => {
                let mut local_scope = scope.clone();
                self.observe_sequence(
                    body.iter().enumerate().map(|(index, expression)| {
                        (
                            expression,
                            locator.nested(FunctionPathStep::DoBody { expression: index }),
                        )
                    }),
                    &mut local_scope,
                );
            }
            SurfaceForm::Match { .. } if head == "match" => {
                self.observe_match(expression, scope, locator);
            }
            SurfaceForm::Export { inner, .. } => {
                if let Some(inner_values) = expression.as_list().and_then(|items| items.get(1)) {
                    let inner_locator = locator.nested(FunctionPathStep::Child(1));
                    self.observe_expr(inner_values, scope, &inner_locator);
                } else {
                    self.observe_surface_function(&inner, scope, locator);
                }
            }
            _ => {}
        }
    }

    fn observe_surface_function(
        &mut self,
        function: &SurfaceForm,
        scope: &mut HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        let mut header_scope = scope.clone();
        if let Some(name) = function_name(function) {
            header_scope.insert(name.to_string(), None);
        }
        self.capture_header(locator, function, &header_scope);
        match function {
            SurfaceForm::Func { clauses, .. } => {
                for (clause_index, clause) in clauses.iter().enumerate() {
                    self.observe_classified_clause(
                        ClassifiedClause {
                            args: &clause.args,
                            pre: clause.pre.as_ref(),
                            body: &clause.body,
                            post: clause.post.as_ref(),
                        },
                        clause_index,
                        &header_scope,
                        locator,
                    );
                }
            }
            SurfaceForm::Genfunc { clauses, .. } => {
                for (clause_index, clause) in clauses.iter().enumerate() {
                    self.observe_classified_clause(
                        ClassifiedClause {
                            args: &clause.args,
                            pre: clause.pre.as_ref(),
                            body: &clause.body,
                            post: None,
                        },
                        clause_index,
                        &header_scope,
                        locator,
                    );
                }
            }
            SurfaceForm::Fn { params, body, .. }
            | SurfaceForm::Lambda { params, body, .. }
            | SurfaceForm::Genfn { params, body, .. } => {
                self.observe_classified_clause(
                    ClassifiedClause {
                        args: params,
                        pre: None,
                        body,
                        post: None,
                    },
                    0,
                    &header_scope,
                    locator,
                );
            }
            _ => {}
        }
    }

    fn observe_match(
        &mut self,
        raw: &SExpr,
        scope: &HashMap<String, Option<OwnerRef>>,
        locator: &FunctionLocator,
    ) {
        let Some(values) = raw.as_list() else {
            return;
        };
        if let Some(subject) = values.get(1) {
            self.observe_expr(
                subject,
                &mut scope.clone(),
                &locator.nested(FunctionPathStep::MatchSubject),
            );
        }
        for (clause_index, clause) in crate::classifier::forms::match_clause_scopes(raw)
            .into_iter()
            .enumerate()
        {
            let Some(clause) = clause else {
                continue;
            };
            let mut clause_scope = scope.clone();
            for occurrence in &clause.occurrences {
                if occurrence.kind.shadows_values() {
                    let site = occurrence.project();
                    clause_scope.insert(site.name, None);
                }
            }
            if let Some((_, guard)) = clause.guard {
                self.observe_expr(
                    guard,
                    &mut clause_scope,
                    &locator.nested(FunctionPathStep::MatchGuard {
                        clause: clause_index,
                    }),
                );
            }
            self.observe_sequence(
                clause
                    .body
                    .iter()
                    .enumerate()
                    .map(|(expression_index, expression)| {
                        (
                            expression,
                            locator.nested(FunctionPathStep::MatchBody {
                                clause: clause_index,
                                expression: expression_index,
                            }),
                        )
                    }),
                &mut clause_scope,
            );
        }
    }

    pub(super) fn finish(self) -> OwnerFacts {
        OwnerFacts {
            fields: self.fields,
            function_headers: self.function_headers,
        }
    }
}

impl OwnerFacts {
    pub(super) fn field_owner(&self, locator: FieldLocator) -> Option<&OwnerRef> {
        self.fields.get(&locator)
    }

    pub(super) fn function_owner(
        &self,
        locator: &FunctionLocator,
        annotation: &str,
    ) -> Option<&OwnerRef> {
        self.function_headers.get(locator)?.get(annotation)
    }
}

impl FunctionLocator {
    pub(super) fn root(source_ordinal: usize) -> Self {
        Self {
            source_ordinal,
            path: Vec::new(),
        }
    }

    fn nested(&self, step: FunctionPathStep) -> Self {
        let mut path = self.path.clone();
        path.push(step);
        Self {
            source_ordinal: self.source_ordinal,
            path,
        }
    }
}

fn function_payload(form: &SurfaceForm) -> Option<&SurfaceForm> {
    match form {
        SurfaceForm::Export { inner, .. } => function_payload(inner),
        SurfaceForm::Func { .. }
        | SurfaceForm::Genfunc { .. }
        | SurfaceForm::Fn { .. }
        | SurfaceForm::Genfn { .. }
        | SurfaceForm::Lambda { .. } => Some(form),
        _ => None,
    }
}

fn function_name(function: &SurfaceForm) -> Option<&str> {
    match function {
        SurfaceForm::Func { name, .. } | SurfaceForm::Genfunc { name, .. } => Some(name),
        _ => None,
    }
}

fn collect_header_annotations<'a>(
    function: &'a SurfaceForm,
    annotations: &mut Vec<&'a TypeAnnotation>,
) {
    match function {
        SurfaceForm::Func { clauses, .. } => {
            for clause in clauses {
                collect_clause_annotations(
                    &clause.args,
                    clause.returns.as_ref(),
                    None,
                    annotations,
                );
            }
        }
        SurfaceForm::Genfunc { clauses, .. } => {
            for clause in clauses {
                collect_clause_annotations(
                    &clause.args,
                    clause.returns.as_ref(),
                    clause.yields.as_ref(),
                    annotations,
                );
            }
        }
        SurfaceForm::Fn { params, .. } | SurfaceForm::Lambda { params, .. } => {
            collect_param_annotations(params, annotations);
        }
        SurfaceForm::Genfn { params, yields, .. } => {
            collect_param_annotations(params, annotations);
            annotations.extend(yields.as_ref());
        }
        SurfaceForm::Export { inner, .. } => {
            collect_header_annotations(inner, annotations);
        }
        _ => {}
    }
}

fn collect_clause_annotations<'a>(
    args: &'a [ParamShape],
    returns: Option<&'a TypeAnnotation>,
    yields: Option<&'a TypeAnnotation>,
    annotations: &mut Vec<&'a TypeAnnotation>,
) {
    collect_param_annotations(args, annotations);
    annotations.extend(returns);
    annotations.extend(yields);
}

fn collect_param_annotations<'a>(
    args: &'a [ParamShape],
    annotations: &mut Vec<&'a TypeAnnotation>,
) {
    for shape in args {
        annotations.extend(
            shape
                .typed_params()
                .into_iter()
                .map(|parameter| &parameter.type_ann),
        );
        collect_destructured_alias_annotations(shape, annotations);
    }
}

fn collect_destructured_alias_annotations<'a>(
    shape: &'a ParamShape,
    annotations: &mut Vec<&'a TypeAnnotation>,
) {
    match shape {
        ParamShape::Simple(_) => {}
        ParamShape::DestructuredObject { fields, .. } => {
            for field in fields {
                if let DestructuredField::Nested {
                    type_ann, pattern, ..
                } = field
                {
                    annotations.push(type_ann);
                    collect_destructured_alias_annotations(pattern, annotations);
                }
            }
        }
        ParamShape::DestructuredArray { elements, .. } => {
            for element in elements {
                match element {
                    ArrayParamElement::Nested { pattern, .. } => {
                        collect_destructured_alias_annotations(pattern, annotations);
                    }
                    ArrayParamElement::NestedWithAlias {
                        type_ann, pattern, ..
                    } => {
                        annotations.push(type_ann);
                        collect_destructured_alias_annotations(pattern, annotations);
                    }
                    _ => {}
                }
            }
        }
    }
}

fn introduce_shape_bindings(shape: &ParamShape, visible: &mut HashMap<String, Option<OwnerRef>>) {
    for parameter in shape.typed_params() {
        if parameter.name != "_" {
            visible.insert(parameter.name.clone(), None);
        }
    }
}

fn is_binding_head(expression: &SExpr) -> bool {
    expression
        .as_list()
        .and_then(|values| values.first())
        .and_then(SExpr::as_form_head)
        == Some("bind")
}

fn lookup_owner(
    name: &str,
    visible: &HashMap<String, Option<OwnerRef>>,
    forward_owners: &HashMap<String, OwnerRef>,
) -> Option<OwnerRef> {
    match visible.get(name) {
        Some(owner) => owner.clone(),
        None => forward_owners.get(name).cloned(),
    }
}

fn collect_visible_bindings(
    form: &SurfaceForm,
    aliases_allowed: bool,
    forward_owners: &HashMap<String, OwnerRef>,
    visible: &mut HashMap<String, Option<OwnerRef>>,
) {
    match form {
        SurfaceForm::Bind { name, value, .. } => {
            let owner = aliases_allowed
                .then(|| alias_owner(name, value, visible, forward_owners))
                .flatten();
            introduce_pattern(name, owner, visible);
        }
        SurfaceForm::BindGroup { bindings, .. } => {
            for binding in bindings {
                introduce_pattern(
                    &binding.name,
                    aliases_allowed
                        .then(|| {
                            alias_owner(&binding.name, &binding.value, visible, forward_owners)
                        })
                        .flatten(),
                    visible,
                );
            }
        }
        SurfaceForm::Func { name, .. } | SurfaceForm::Genfunc { name, .. } => {
            visible.insert(name.clone(), None);
        }
        SurfaceForm::Class { name, .. } => {
            if let Some(name) = name.as_atom() {
                visible.insert(name.to_string(), None);
            }
        }
        SurfaceForm::Async { inner, .. } => {
            collect_visible_bindings(inner, false, forward_owners, visible);
        }
        SurfaceForm::Export { inner, .. } => {
            let inline_bind = matches!(
                inner.as_ref(),
                SurfaceForm::Bind { .. } | SurfaceForm::BindGroup { .. }
            );
            collect_visible_bindings(
                inner,
                aliases_allowed && inline_bind,
                forward_owners,
                visible,
            );
        }
        SurfaceForm::KernelPassthrough { raw, .. } => {
            let sites = if raw
                .as_list()
                .and_then(|values| values.first())
                .and_then(SExpr::as_form_head)
                == Some("let")
            {
                crate::binding::kernel_declaration_sites(raw)
            } else {
                resolver::enclosing_declaration_sites_if(raw, &|name| {
                    has_ordinary_binding(visible, name)
                })
            };
            for site in sites {
                visible.insert(site.name, None);
            }
        }
        _ => {}
    }
}

fn alias_owner(
    pattern: &SExpr,
    value: &SExpr,
    visible: &HashMap<String, Option<OwnerRef>>,
    forward_owners: &HashMap<String, OwnerRef>,
) -> Option<OwnerRef> {
    let name = pattern.as_atom()?;
    if name == "_" {
        return None;
    }
    let initializer = plain_identifier(value.as_atom()?)?;
    lookup_owner(initializer, visible, forward_owners)
}

fn has_ordinary_binding(scope: &HashMap<String, Option<OwnerRef>>, name: &str) -> bool {
    scope.get(name).is_some_and(Option::is_none)
}

fn plain_identifier(name: &str) -> Option<&str> {
    (!name.is_empty() && !name.contains([':', '.', '[', ']'])).then_some(name)
}

fn introduce_pattern(
    pattern: &SExpr,
    owner: Option<OwnerRef>,
    visible: &mut HashMap<String, Option<OwnerRef>>,
) {
    let sites = binding_names_in_pattern(pattern, BindingKind::Bind);
    if sites.len() == 1 && pattern.as_atom().is_some() {
        visible.insert(sites[0].name.clone(), owner);
    } else {
        for site in sites {
            visible.insert(site.name, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::analyze;

    fn analyzed(source: &str) -> crate::analysis::AnalyzedUnit {
        let parsed = crate::reader::read(source).expect("fixture parses");
        let resolved = crate::resolver::resolve(&parsed);
        let forms = crate::classifier::classify(&resolved).expect("fixture classifies");
        analyze(forms).expect("fixture analyzes")
    }

    fn owner_at(unit: &crate::analysis::AnalyzedUnit, ordinal: usize) -> OwnerRef {
        unit.local_types
            .owner_at(ordinal)
            .expect("declared owner is registered")
    }

    #[test]
    fn scalar_alias_captures_the_same_unit_owner_used_by_dts() {
        let unit = analyzed(
            "(type Label Missing)\n(bind Alias Label)\n(export (type Envelope (Wrapped :Alias item) (Builtin :string text)))",
        );
        let locator = FieldLocator {
            source_ordinal: 2,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(
            unit.lexical_owners.field_owner(locator),
            Some(&owner_at(&unit, 0))
        );
        let declarations = crate::emitter::dts::emit_dts_module(&unit, "fixture.lykn").0;
        assert!(declarations.contains("item: Label"), "{declarations}");
        assert!(
            declarations.contains("Wrapped(item: Label)"),
            "{declarations}"
        );
        assert!(declarations.contains("text: string"), "{declarations}");
        assert!(
            declarations.contains("Builtin(text: string)"),
            "{declarations}"
        );
    }

    #[test]
    fn grouped_alias_can_capture_a_forward_owner_without_normalizing_spelling() {
        let unit = analyzed(
            "(bind direct Label chain direct)\n(export (type Envelope (Wrapped :chain item) (Raw :Chain other)))\n(export (type Label (Missing)))",
        );
        let chain = FieldLocator {
            source_ordinal: 1,
            constructor_index: 0,
            field_index: 0,
        };
        let case_mismatch = FieldLocator {
            source_ordinal: 1,
            constructor_index: 1,
            field_index: 0,
        };
        assert_eq!(
            unit.lexical_owners.field_owner(chain),
            Some(&owner_at(&unit, 2))
        );
        assert_eq!(unit.lexical_owners.field_owner(case_mismatch), None);
        let declarations = crate::emitter::dts::emit_dts_module(&unit, "fixture.lykn").0;
        assert!(declarations.contains("item: Label"), "{declarations}");
        assert!(declarations.contains("other: Chain"), "{declarations}");
    }

    #[test]
    fn ordinary_shadow_and_non_plain_initializers_keep_raw_field_names() {
        let unit = analyzed(
            "(bind alias Label)\n(export (type Early (Before :alias item)))\n(bind alias (obj :value 5))\n(export (type Late (After :alias item)))\n(type Label Missing)\n(bind member Label:Missing index Label[0] dynamic (get Label \"Missing\"))\n(export (type Other (Member :member a) (Index :index b) (Computed :dynamic c)))",
        );
        let early = FieldLocator {
            source_ordinal: 1,
            constructor_index: 0,
            field_index: 0,
        };
        let late = FieldLocator {
            source_ordinal: 3,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(
            unit.lexical_owners.field_owner(early),
            Some(&owner_at(&unit, 4))
        );
        assert_eq!(unit.lexical_owners.field_owner(late), None);
        for constructor_index in 0..3 {
            let locator = FieldLocator {
                source_ordinal: 6,
                constructor_index,
                field_index: 0,
            };
            assert_eq!(unit.lexical_owners.field_owner(locator), None);
        }
        let declarations = crate::emitter::dts::emit_dts_module(&unit, "fixture.lykn").0;
        assert!(declarations.contains("item: Label"), "{declarations}");
        assert!(declarations.contains("item: alias"), "{declarations}");
        assert!(declarations.contains("a: member"), "{declarations}");
        assert!(declarations.contains("b: index"), "{declarations}");
        assert!(declarations.contains("c: dynamic"), "{declarations}");
    }

    #[test]
    fn inline_export_aliases_capture_but_import_and_late_aliases_are_barriers() {
        let inline = analyzed(
            "(type Label Missing)\n(export (bind Alias Label))\n(export (type Envelope (Wrapped :Alias item)))",
        );
        let inline_field = FieldLocator {
            source_ordinal: 2,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(
            inline.lexical_owners.field_owner(inline_field),
            Some(&owner_at(&inline, 0))
        );

        let imported = analyzed(
            "(import \"./other.js\" (Label))\n(bind Alias Label)\n(export (type Envelope (Wrapped :Alias item)))\n(type Label Missing)",
        );
        let imported_field = FieldLocator {
            source_ordinal: 2,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(imported.lexical_owners.field_owner(imported_field), None);

        let raw = analyzed(
            "(const Alias Label)\n(export (type Envelope (Wrapped :Alias item)))\n(type Label Missing)",
        );
        let raw_field = FieldLocator {
            source_ordinal: 1,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(raw.lexical_owners.field_owner(raw_field), None);

        let ordinary = analyzed(
            "(bind Label (obj :value 5))\n(bind Alias Label)\n(export (type Envelope (Wrapped :Alias item)))\n(type Label Missing)",
        );
        let ordinary_field = FieldLocator {
            source_ordinal: 2,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(ordinary.lexical_owners.field_owner(ordinary_field), None);

        let late_alias = analyzed(
            "(bind Alias Later)\n(export (type Envelope (Wrapped :Alias item)))\n(bind Later Label)\n(type Label Missing)",
        );
        let late_field = FieldLocator {
            source_ordinal: 1,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(late_alias.lexical_owners.field_owner(late_field), None);
    }

    #[test]
    fn expanded_macro_bind_is_observed_as_a_direct_alias() {
        let source = "(macro make-alias (name target) `(bind ,name ,target))\n(type Label Missing)\n(make-alias alias Label)\n(export (type Envelope (Wrapped :alias item)))";
        let parsed = crate::reader::read(source).expect("macro fixture parses");
        let expanded = crate::expander::expand(parsed, None, None).expect("macro expands");
        assert_eq!(expanded.len(), 3);
        assert_eq!(
            expanded[1]
                .as_list()
                .and_then(|values| values.first())
                .and_then(SExpr::as_atom),
            Some("bind"),
            "macro output must be the direct source bind form"
        );
        let resolved = crate::resolver::resolve(&expanded);
        let forms = crate::classifier::classify(&resolved).expect("expanded source classifies");
        let unit = analyze(forms).expect("expanded source analyzes");
        let field = FieldLocator {
            source_ordinal: 2,
            constructor_index: 0,
            field_index: 0,
        };
        assert_eq!(
            unit.lexical_owners.field_owner(field),
            Some(&owner_at(&unit, 0))
        );
        let declarations = crate::emitter::dts::emit_dts_module(&unit, "macro.lykn").0;
        assert!(declarations.contains("item: Label"), "{declarations}");
        assert!(
            declarations.contains("Wrapped(item: Label)"),
            "{declarations}"
        );
    }

    #[test]
    fn function_headers_capture_exact_owner_names_in_module_dts() {
        let unit = analyzed(
            r#"
            (type Packet (PacketCase :string value))
            (type Other (OtherCase :number value))
            (bind PacketAlias Packet)
            (bind OtherAlias Other)
            (console:log PacketAlias OtherAlias)
            (exports named)
            (func named
              (:args (:PacketAlias first) :returns :PacketAlias :body first)
              (:args (:OtherAlias next) :returns :OtherAlias :body next))
            (export (func with-default :args ((default :PacketAlias second undefined)) :returns :PacketAlias :body second))
            (export (func inline :args ((object :PacketAlias field)) :returns :PacketAlias :body field))
            (export (func rest-value :args ((rest :PacketAlias values)) :returns :PacketAlias :body values))
            (export (func unresolved :args (:RawPacket value) :returns :RawPacket :body value))
            "#,
        );
        let (declarations, warnings) = crate::emitter::dts::emit_dts_module(&unit, "fixture.lykn");
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(declarations.matches("export function named(").count(), 2);
        assert!(declarations.contains("first: Packet"), "{declarations}");
        assert!(declarations.contains("second?: Packet"), "{declarations}");
        assert!(declarations.contains("): Packet;"), "{declarations}");
        assert!(declarations.contains("field: Packet"), "{declarations}");
        assert!(
            declarations.contains("...values: Packet[]"),
            "{declarations}"
        );
        assert!(declarations.contains("value: RawPacket"), "{declarations}");

        let standalone = crate::emitter::dts::emit_func_dts(
            "standalone",
            match unit.forms().get(6) {
                Some(SurfaceForm::Func { clauses, .. }) => clauses,
                other => panic!("expected named overload, got {other:?}"),
            },
            true,
            unit.type_registry(),
            "fixture.lykn",
            &mut Vec::new(),
        );
        assert!(standalone.contains("first: PacketAlias"), "{standalone}");
    }

    #[test]
    fn header_scope_includes_recursion_but_precedes_parameter_bindings() {
        let unit = analyzed(
            "(type Packet (PacketCase :string value))\n\
             (bind Alias Packet)\n\
             (func outer :args () :body\n\
             (func header :args (:Alias Alias) :returns :Alias :body\n\
               (func body-shadow :args (:Alias value) :returns :Alias :body value))\n\
               (func Alias :args (:Alias value) :returns :Alias :body value))",
        );
        let owner = owner_at(&unit, 0);
        let outer = FunctionLocator::root(2);
        let header = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 0,
        });
        let recursive = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 1,
        });
        let body_shadow = header.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 0,
        });
        assert_eq!(
            unit.lexical_owners.function_owner(&header, "Alias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&recursive, "Alias"),
            None
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&body_shadow, "Alias"),
            None
        );

        let outer_form = match &unit.forms()[2] {
            SurfaceForm::Func { clauses, .. } => &clauses[0],
            other => panic!("expected outer function, got {other:?}"),
        };
        assert!(matches!(
            classifier::classify_nested_statement(&outer_form.body[0]),
            Some(SurfaceForm::Func { .. })
        ));
        assert!(matches!(
            classifier::classify_nested_statement(&outer_form.body[1]),
            Some(SurfaceForm::Func { .. })
        ));
    }

    #[test]
    fn genfunc_post_is_outside_the_observed_runtime_scope() {
        let unit = analyzed(
            "(type Packet (PacketCase))\n\
             (bind Alias Packet)\n\
             (func outer :args () :body\n\
               (genfunc nested :args () :yields :Alias\n\
                 :post (fn (:Alias ignored) ignored)\n\
                 :body (yield 1)))",
        );
        let nested = FunctionLocator::root(2).nested(FunctionPathStep::Body {
            clause: 0,
            expression: 0,
        });
        assert!(
            unit.lexical_owners
                .function_owner(&nested, "Alias")
                .is_some()
        );
        let post = nested.nested(FunctionPathStep::Postcondition { clause: 0 });
        assert_eq!(unit.lexical_owners.function_owner(&post, "Alias"), None);

        let outer = match &unit.forms()[2] {
            SurfaceForm::Func { clauses, .. } => &clauses[0],
            other => panic!("expected outer function, got {other:?}"),
        };
        let generator = classifier::classify_nested_statement(&outer.body[0])
            .expect("actual generator reclassifies");
        match generator {
            SurfaceForm::Genfunc { clauses, .. } => {
                let post = clauses[0].post.as_ref().expect("fixture post expression");
                assert!(matches!(
                    classifier::classify_nested_statement(post),
                    Some(SurfaceForm::Fn { .. })
                ));
            }
            other => panic!("expected generator, got {other:?}"),
        }
    }

    #[test]
    fn nested_body_do_match_and_grouped_scopes_keep_path_identity() {
        let unit = analyzed(
            "(type Packet (PacketCase :string value))\n\
             (bind ownerAlias Packet)\n\
             (func outer :args () :body\n\
               (func before :args (:ownerAlias value) :returns :ownerAlias :body value)\n\
               (do\n\
             (bind localAlias ownerAlias)\n\
             (func in-do :args (:localAlias value) :returns :localAlias :body value))\n\
             (func after-do :args (:localAlias value) :returns :localAlias :body value)\n\
             (import \"./types.js\" localAlias)\n\
             (func import-shadow :args (:localAlias value) :returns :localAlias :body value)\n\
               (match subject\n\
                 (ownerAlias (func in-match :args (:ownerAlias value) :returns :ownerAlias :body value))\n\
                 (_ (func other-match :args (:ownerAlias value) :returns :ownerAlias :body value)))\n\
               (bind first ownerAlias second (fn (:first value) value)))",
        );
        let owner = owner_at(&unit, 0);
        let outer = FunctionLocator::root(2);
        let before = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 0,
        });
        let do_child = outer
            .nested(FunctionPathStep::Body {
                clause: 0,
                expression: 1,
            })
            .nested(FunctionPathStep::DoBody { expression: 1 });
        let after_do = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 2,
        });
        let import_shadow = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 4,
        });
        let match_root = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 5,
        });
        let in_match = match_root.nested(FunctionPathStep::MatchBody {
            clause: 0,
            expression: 0,
        });
        let other_match = match_root.nested(FunctionPathStep::MatchBody {
            clause: 1,
            expression: 0,
        });
        let grouped_fn = outer
            .nested(FunctionPathStep::Body {
                clause: 0,
                expression: 6,
            })
            .nested(FunctionPathStep::BindInitializer { pair: 1 });

        assert_eq!(
            unit.lexical_owners.function_owner(&before, "ownerAlias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&do_child, "localAlias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&after_do, "localAlias"),
            None
        );
        assert_eq!(
            unit.lexical_owners
                .function_owner(&import_shadow, "localAlias"),
            None
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&in_match, "ownerAlias"),
            None
        );
        assert_eq!(
            unit.lexical_owners
                .function_owner(&other_match, "ownerAlias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&grouped_fn, "first"),
            Some(&owner)
        );

        let outer_clause = match &unit.forms()[2] {
            SurfaceForm::Func { clauses, .. } => &clauses[0],
            other => panic!("expected outer function, got {other:?}"),
        };
        let do_raw = &outer_clause.body[1];
        assert!(matches!(
            classifier::classify_nested_statement(do_raw),
            Some(SurfaceForm::Do { .. })
        ));
        let match_raw = &outer_clause.body[5];
        let classified_match =
            classifier::classify_nested_statement(match_raw).expect("actual match reclassifies");
        let classified_clauses = match classified_match {
            SurfaceForm::Match { clauses, .. } => clauses,
            other => panic!("expected classified match, got {other:?}"),
        };
        for (clause_index, expected_capture) in [(0, false), (1, true)] {
            let raw_function = &classified_clauses[clause_index].body[0];
            let function = classifier::classify_nested_statement(raw_function)
                .expect("actual branch function reclassifies");
            let annotation = match function {
                SurfaceForm::Func { clauses, .. } => {
                    clauses[0].args[0].typed_params()[0].type_ann.name.clone()
                }
                other => panic!("expected branch function, got {other:?}"),
            };
            assert_eq!(annotation, "ownerAlias");
            assert_eq!(
                unit.lexical_owners.function_owner(
                    if clause_index == 0 {
                        &in_match
                    } else {
                        &other_match
                    },
                    &annotation,
                ),
                expected_capture.then_some(&owner),
            );
        }
        let grouped_raw = match &outer_clause.body[6] {
            SExpr::List { values, .. } => values.get(4).expect("second grouped RHS"),
            other => panic!("expected grouped binding, got {other:?}"),
        };
        assert!(matches!(
            classifier::classify_nested_statement(grouped_raw),
            Some(SurfaceForm::Fn { .. })
        ));
    }

    #[test]
    fn module_grouped_binding_initializers_advance_one_pair_at_a_time() {
        let unit = analyzed(
            "(type Packet (PacketCase :string value))\n\
             (bind first Packet second (fn (:first value) value))",
        );
        let owner = owner_at(&unit, 0);
        let second =
            FunctionLocator::root(1).nested(FunctionPathStep::ModuleBindInitializer { pair: 1 });
        assert_eq!(
            unit.lexical_owners.function_owner(&second, "first"),
            Some(&owner)
        );
        let forms = unit.forms();
        let raw = match &forms[1] {
            SurfaceForm::BindGroup { bindings, .. } => &bindings[1].value,
            other => panic!("expected grouped module bind, got {other:?}"),
        };
        let classified = classifier::classify_nested_statement(raw)
            .expect("actual grouped RHS function reclassifies");
        let annotation = match classified {
            SurfaceForm::Fn { params, .. } => params[0].typed_params()[0].type_ann.name.clone(),
            other => panic!("expected function expression, got {other:?}"),
        };
        assert_eq!(annotation, "first");
        assert_eq!(
            unit.lexical_owners.function_owner(&second, &annotation),
            Some(&owner)
        );

        let shadowed = analyzed(
            "(type Packet (PacketCase))\n\
             (bind Alias Packet)\n\
             (func outer :args () :body\n\
               (bind Alias (obj :value 1) nested (fn (:Alias value) value)))",
        );
        let nested = FunctionLocator::root(2)
            .nested(FunctionPathStep::Body {
                clause: 0,
                expression: 0,
            })
            .nested(FunctionPathStep::BindInitializer { pair: 1 });
        assert_eq!(
            shadowed.lexical_owners.function_owner(&nested, "Alias"),
            None
        );
    }

    #[test]
    fn raw_nested_declaration_named_like_an_owner_blocks_alias_capture() {
        let unit = analyzed(
            "(type let LetCase)\n\
             (type Packet PacketCase)\n\
             (bind Alias Packet)\n\
             (func outer :args () :returns :number\n\
               :body\n\
               (let Alias 1)\n\
               (func child :args (:Alias value) :returns :Alias :body value)\n\
               1)",
        );
        let child = FunctionLocator::root(3).nested(FunctionPathStep::Body {
            clause: 0,
            expression: 1,
        });
        assert_eq!(unit.lexical_owners.function_owner(&child, "Alias"), None);

        let outer = match &unit.forms()[3] {
            SurfaceForm::Func { clauses, .. } => &clauses[0],
            other => panic!("expected outer function, got {other:?}"),
        };
        assert!(matches!(
            &outer.body[0],
            SExpr::List { values, .. } if values[0].as_form_head() == Some("let")
        ));
    }

    #[test]
    fn raw_top_level_declaration_named_like_an_owner_blocks_header_fallback() {
        let unit = analyzed(
            "(type let LetCase)\n\
             (kernel:let Packet 1)\n\
             (bind Alias Packet)\n\
             (console:log Alias)\n\
             (export (func later :args (:Alias value) :returns :Alias :body value))\n\
             (type Packet PacketCase)",
        );
        assert_eq!(unit.captured_function_type_name(4, "Alias"), None);
        let declarations = crate::emitter::dts::emit_dts_module(&unit, "fixture.lykn").0;
        assert!(
            declarations.contains("export function later(value: Alias): Alias;"),
            "{declarations}"
        );
    }

    #[test]
    fn escaped_kernel_let_pattern_blocks_owner_capture_after_prefix_stripping() {
        let unit = analyzed(
            "(type Packet PacketCase)\n\
             (kernel:let (array Packet) (array 1))\n\
             (bind Alias Packet)\n\
             (export (func later :args (:Alias value) :returns :Alias :body value))",
        );
        assert_eq!(unit.captured_function_type_name(3, "Alias"), None);
    }

    #[test]
    fn bound_raw_head_remains_a_call_even_when_an_owner_shares_its_name() {
        let unit = analyzed(
            "(type let LetCase)\n\
             (type Packet PacketCase)\n\
             (bind Alias Packet)\n\
             (func outer :args (:any let) :body\n\
               (let Alias 1)\n\
               (func child :args (:Alias value) :returns :Alias :body value))",
        );
        let child = FunctionLocator::root(3).nested(FunctionPathStep::Body {
            clause: 0,
            expression: 1,
        });
        assert_eq!(
            unit.lexical_owners.function_owner(&child, "Alias"),
            Some(&owner_at(&unit, 1))
        );

        let outer = match &unit.forms()[3] {
            SurfaceForm::Func { clauses, .. } => &clauses[0],
            other => panic!("expected outer function, got {other:?}"),
        };
        let SExpr::List { values, .. } = &outer.body[0] else {
            panic!("expected bound raw call")
        };
        assert_eq!(values[0].as_form_head(), None);
    }

    #[test]
    fn cloned_same_span_headers_are_distinct_and_failed_preparation_is_fresh() {
        let parsed = crate::reader::read(
            "(type Packet (PacketCase :string value))\n\
             (bind OwnerAlias Packet)\n\
             (func outer :args () :body\n\
               (func child :args (:OwnerAlias value) :returns :OwnerAlias :body value)\n\
               (bind OwnerAlias 1)\n\
               (func later :args (:OwnerAlias value) :returns :OwnerAlias :body value))",
        )
        .expect("same-span source parses");
        let resolved = crate::resolver::resolve(&parsed);
        let mut forms = crate::classifier::classify(&resolved).expect("source classifies");
        if let SurfaceForm::Func { clauses, .. } = &mut forms[2] {
            let first = clauses[0].body[0].clone();
            clauses[0].body[2] = first;
            assert_eq!(clauses[0].body[0].span(), clauses[0].body[2].span());
        } else {
            panic!("expected outer function");
        }
        let unit = analyze(forms).expect("cloned source analyzes");
        let owner = owner_at(&unit, 0);
        let outer = FunctionLocator::root(2);
        let first = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 0,
        });
        let clone = outer.nested(FunctionPathStep::Body {
            clause: 0,
            expression: 2,
        });
        assert_eq!(
            unit.lexical_owners.function_owner(&first, "OwnerAlias"),
            Some(&owner)
        );
        assert_eq!(
            unit.lexical_owners.function_owner(&clone, "OwnerAlias"),
            None
        );
        let body = match &unit.forms()[2] {
            SurfaceForm::Func { clauses, .. } => &clauses[0].body,
            other => panic!("expected outer function, got {other:?}"),
        };
        for raw in [&body[0], &body[2]] {
            assert!(matches!(
                classifier::classify_nested_statement(raw),
                Some(SurfaceForm::Func { .. })
            ));
        }

        let failed = crate::reader::read("(type Packet (PacketCase)) (type Packet (OtherCase))")
            .expect("failure fixture parses");
        let failed = crate::resolver::resolve(&failed);
        let failed = crate::classifier::classify(&failed).expect("failure fixture classifies");
        assert!(analyze(failed).is_err(), "duplicate preparation must fail");
        let fresh = analyzed(
            "(type Packet (PacketCase))\n\
             (bind OwnerAlias Packet)\n\
             (export (func fresh :args (:OwnerAlias value) :returns :OwnerAlias :body value))",
        );
        assert_eq!(
            fresh.captured_function_type_name(2, "OwnerAlias"),
            Some("Packet")
        );
    }
}
