//! Test-only prototype for exact source-binding identity in completed kernels.
//!
//! This is deliberately not connected to the shipping emitter. The later S07
//! integration must extend the role inventory and place activation after
//! completion finalization, before host invocation/reference materialization.

use crate::ast::sexpr::SExpr;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct ScopeId(usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct BindingId(usize);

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
    sites: Vec<Vec<usize>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OccurrenceRole {
    Definition,
    Value,
    Callee,
}

#[derive(Debug, Default)]
struct NamePlan {
    bindings: Vec<Binding>,
    scopes: Vec<Scope>,
    resolved: HashMap<Vec<usize>, BindingId>,
    foreign: HashMap<Vec<usize>, String>,
    roles: HashMap<Vec<usize>, OccurrenceRole>,
    renamed: HashMap<String, String>,
}

impl NamePlan {
    fn build(forms: &[SExpr]) -> Result<Self, String> {
        let mut plan = Self::default();
        let module = plan.new_scope(None, None, None);
        plan.visit_sequence(forms, &[], 0, module)?;
        plan.allocate_names();
        Ok(plan)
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
            if self.scopes[params.0].bindings.contains_key(raw) {
                // A parameter-default expression creates the writer's separate
                // body var environment. Keep a distinct identity; exact-raw
                // allocation couples the emitted spelling.
                return self.declare(env, raw, path);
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
            return id;
        }
        self.declare(env, raw, path)
    }

    fn declare_body_function(&mut self, scope: ScopeId, raw: &str, path: &[usize]) -> BindingId {
        if self.scopes[scope.0].bindings.contains_key(raw) {
            return self.declare(scope, raw, path);
        }
        let env = self.scopes[scope.0].var_env;
        if env == scope {
            if let Some(params) = self.scopes[env.0].parameter_parent {
                if self.scopes[params.0].bindings.contains_key(raw) {
                    return self.declare(env, raw, path);
                }
            } else if let Some(params) = self.scopes[env.0].parent
                && let Some(id) = self.scopes[params.0].bindings.get(raw).copied()
            {
                if !self.bindings[id.0].sites.contains(&path.to_vec()) {
                    self.bindings[id.0].sites.push(path.to_vec());
                }
                self.resolved.insert(path.to_vec(), id);
                self.roles.insert(path.to_vec(), OccurrenceRole::Definition);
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
            "const" | "let" => {
                if let Some(name) = args.first().and_then(SExpr::as_atom) {
                    let name_path = child_path(path, 1);
                    self.declare(scope, name, &name_path);
                } else if !args.is_empty() {
                    return Err(format!("unsupported non-scalar {head} binding at {path:?}"));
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
            "var" => {
                if let Some(raw) = values.get(1).and_then(SExpr::as_atom) {
                    self.declare_var(scope, raw, &child_path(path, 1));
                } else if values.len() > 1 {
                    return Err(format!("unsupported non-scalar var binding at {path:?}"));
                }
            }
            "block" => self.predeclare_vars_sequence(&values[1..], path, 1, scope)?,
            "if" => {
                if values.len() < 3 {
                    return Ok(());
                }
                for index in 2..values.len().min(4) {
                    let branch_path = child_path(path, index);
                    self.predeclare_vars_branch(&values[index], &branch_path, scope)?;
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
                        "lambda" | "=>" => {
                            self.visit_callable(args, path, scope, None, head == "lambda")?;
                        }
                        "async" => self.visit_async(args, path, scope, statement)?,
                        "if" => {
                            if args.len() < 2 {
                                return Ok(());
                            }
                            if let Some(test) = args.first() {
                                self.visit_expr(test, &child_path(path, 1), scope, false)?;
                            }
                            for index in 1..args.len().min(3) {
                                self.visit_branch(
                                    &args[index],
                                    &child_path(path, index + 1),
                                    scope,
                                )?;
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
                        "?" => {
                            if args.len() >= 3 {
                                for index in 0..3 {
                                    self.visit_expr(
                                        &args[index],
                                        &child_path(path, index + 1),
                                        scope,
                                        false,
                                    )?;
                                }
                            }
                        }
                        "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "**=" | "<<=" | ">>=" | ">>>="
                        | "&=" | "|=" | "^=" | "&&=" | "||=" | "??=" => {
                            if args.len() >= 2 {
                                for index in 0..2 {
                                    self.visit_expr(
                                        &args[index],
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
                        _ if crate::classifier::dispatch::is_kernel_form(head)
                            || crate::classifier::dispatch::is_kernel_only_form(head) =>
                        {
                            return Err(format!(
                                "unsupported structural role `{head}` at {path:?}"
                            ));
                        }
                        _ => {
                            // Unknown heads are ordinary calls in the live writer.
                            self.visit_callee(&values[0], &child_path(path, 0), scope)?;
                            self.visit_all(args, path, 1, scope)?;
                        }
                    }
                } else {
                    // Resolution-aware dispatch already selected the call path.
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
        if let Some(index) = params_index {
            self.collect_param_defs(&args[index], &child_path(path, index + 1), param_scope)?;
            self.visit_param_defaults(&args[index], &child_path(path, index + 1), param_scope)?;
        }
        let split_parameter_env = params_index.is_some_and(|index| {
            args[index].as_list().is_some_and(|params| {
                params.iter().any(|param| {
                    param.as_list().is_some_and(|parts| {
                        parts.first().and_then(SExpr::as_atom) == Some("default")
                            && parts.len() >= 3
                    })
                })
            })
        });
        let body_scope =
            self.new_var_scope(param_scope, split_parameter_env.then_some(param_scope));
        let body = args.get(body_index..).unwrap_or_default();
        self.visit_sequence(body, path, body_index + 1, body_scope)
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
        if let Some(params) = args.first() {
            self.collect_param_defs(params, &child_path(path, 1), param_scope)?;
            self.visit_param_defaults(params, &child_path(path, 1), param_scope)?;
        }
        let split_parameter_env = args.first().is_some_and(|params| {
            params.as_list().is_some_and(|params| {
                params.iter().any(|param| {
                    param.as_list().is_some_and(|parts| {
                        parts.first().and_then(SExpr::as_atom) == Some("default")
                            && parts.len() >= 3
                    })
                })
            })
        });
        let body_scope =
            self.new_var_scope(param_scope, split_parameter_env.then_some(param_scope));
        let body = args.get(1..).unwrap_or_default();
        if arrow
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
        }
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
            if let Some(raw) = param.as_atom() {
                self.declare(scope, raw, &param_path);
            } else if let Some(parts) = param.as_list()
                && parts.first().and_then(SExpr::as_atom) == Some("default")
            {
                if parts.len() >= 3 {
                    let Some(raw) = parts.get(1).and_then(SExpr::as_atom) else {
                        return Err(format!("unsupported default parameter at {param_path:?}"));
                    };
                    self.declare(scope, raw, &child_path(&param_path, 1));
                }
            } else {
                return Err(format!("unsupported parameter role at {param_path:?}"));
            }
        }
        Ok(())
    }

    fn visit_param_defaults(
        &mut self,
        params: &SExpr,
        path: &[usize],
        scope: ScopeId,
    ) -> Result<(), String> {
        let Some(items) = params.as_list() else {
            return Ok(());
        };
        for (index, param) in items.iter().enumerate() {
            let param_path = child_path(path, index);
            if let Some(parts) = param.as_list()
                && parts.first().and_then(SExpr::as_atom) == Some("default")
                && parts.len() >= 3
                && let Some(value) = parts.get(2)
            {
                self.visit_expr(value, &child_path(&param_path, 2), scope, false)?;
            }
        }
        Ok(())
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
        let Some(raw) = atom.as_atom() else { return };
        if matches!(raw, "this" | "super" | "true" | "false" | "null") {
            return;
        }
        let root = raw.split_once(':').map_or(raw, |(root, _)| root);
        if let Some(binding) = self.lookup(scope, root) {
            self.resolved.insert(path.to_vec(), binding);
            self.roles.insert(path.to_vec(), role);
            if !self.bindings[binding.0].sites.contains(&path.to_vec()) {
                self.bindings[binding.0].sites.push(path.to_vec());
            }
        } else {
            self.foreign.insert(path.to_vec(), root.to_owned());
            self.roles.insert(path.to_vec(), role);
        }
    }

    fn allocate_names(&mut self) {
        let mut foreign_keys = HashSet::new();
        for raw in self.foreign.values() {
            foreign_keys.insert(crate::codegen::names::emitted_identifier_key(raw));
        }
        let mut order: Vec<usize> = (0..self.bindings.len()).collect();
        order.sort_by(|left, right| {
            self.bindings[*left]
                .sites
                .iter()
                .min()
                .cmp(&self.bindings[*right].sites.iter().min())
        });
        let mut preferred_keys = HashSet::new();
        for binding in &self.bindings {
            preferred_keys.insert(crate::codegen::names::emitted_identifier_key(&binding.raw));
        }
        let fallback_reserved: HashSet<String> =
            foreign_keys.iter().cloned().chain(preferred_keys).collect();
        let mut occupied = foreign_keys;
        let mut seen_raw = HashSet::new();
        for index in order {
            let raw = self.bindings[index].raw.clone();
            if !seen_raw.insert(raw.clone()) {
                continue;
            }
            let preferred_key = crate::codegen::names::emitted_identifier_key(&raw);
            if occupied.insert(preferred_key) {
                self.renamed.insert(raw.clone(), raw);
                continue;
            }
            let mut suffix = 0usize;
            loop {
                let candidate = format!("{raw}__lyknName{suffix}");
                suffix = suffix.checked_add(1).expect("finite test allocation");
                let key = crate::codegen::names::emitted_identifier_key(&candidate);
                if !fallback_reserved.contains(&key) && occupied.insert(key) {
                    self.renamed.insert(raw.clone(), candidate);
                    break;
                }
            }
        }
    }

    fn rewrite(&self, forms: &mut [SExpr]) {
        for (index, form) in forms.iter_mut().enumerate() {
            self.rewrite_node(form, &mut vec![index]);
        }
    }

    fn rewrite_node(&self, node: &mut SExpr, path: &mut Vec<usize>) {
        if node.is_atom() && !self.roles.contains_key(path) {
            // Selected structural heads are dispatch, not value occurrences.
            return;
        }
        if let Some(binding) = self.resolved.get(path) {
            let raw = &self.bindings[binding.0].raw;
            let Some(name) = self.renamed.get(raw) else {
                return;
            };
            let original = node.as_atom().unwrap_or(raw);
            let replacement = if let Some((_, suffix)) = original.split_once(':') {
                format!("{name}:{suffix}")
            } else {
                name.clone()
            };
            node.rename_atom_for_test(&replacement);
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
}

fn child_path(prefix: &[usize], child: usize) -> Vec<usize> {
    let mut path = prefix.to_vec();
    path.push(child);
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Output};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn execute_kernel(source: &str) -> Output {
        let mut forms = crate::reader::read(source).expect("kernel fixture parses");
        let plan = NamePlan::build(&forms).expect("kernel fixture roles are supported");
        plan.rewrite(&mut forms);
        let js = crate::codegen::emit_module_js(&forms).expect("real writer emits fixture");
        execute_js(&js)
    }

    fn execute_js(js: &str) -> Output {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is after Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "lykn-s07-kernel-{}-{stamp}.mjs",
            std::process::id()
        ));
        std::fs::write(&path, js).expect("temporary module writes");
        let output = Command::new("deno")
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
            .expect("Deno runs emitted kernel module");
        let _ = std::fs::remove_file(path);
        output
    }

    fn stdout(output: &Output) -> String {
        String::from_utf8(output.stdout.clone()).expect("Deno stdout is UTF-8")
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
        assert_eq!(plan.renamed.get("some-name"), Some(&"some-name".to_owned()));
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
            collision_plan.renamed.get("someName"),
            Some(&"someName__lyknName1".to_owned())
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
            inert_plan.renamed.get("some-name"),
            Some(&"some-name".to_owned())
        );
        inert_plan.rewrite(&mut inert_forms);
        let inert_js = crate::codegen::emit_module_js(&inert_forms).unwrap();
        assert!(inert_js.contains("const someName = 1;"), "{inert_js}");
        assert_eq!(stdout(&execute_js(&inert_js)), "1\n");

        let incomplete_if = crate::reader::read("(const some-name 1) (if someName)").unwrap();
        let incomplete_if_plan = NamePlan::build(&incomplete_if).unwrap();
        assert_eq!(
            incomplete_if_plan.renamed.get("some-name"),
            Some(&"some-name".to_owned())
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
    }

    #[test]
    fn unsupported_recognized_structural_roles_fail_closed() {
        let forms = crate::reader::read("(while true (break))").unwrap();
        let error = NamePlan::build(&forms).unwrap_err();
        assert!(error.contains("unsupported structural role `while`"));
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
