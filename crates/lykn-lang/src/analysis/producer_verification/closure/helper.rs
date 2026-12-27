//! Proof for the closed, expression-only helper profile.
use super::*;
use crate::analysis::{Assertions, InterfaceMode};
use crate::resolver;
use crate::type_interfaces::versioned::{BinderKey, CallableExport, CallableRef, Scope, Type};

/// Private evidence from this helper's successful source proof.
pub(super) struct HelperBuild {
    pub(super) product: ClosureProduct,
    pub(super) exports: BTreeMap<String, CallableExport>,
}

fn describe_type(ty: &Type, scope: &Scope) -> Result<Value, String> {
    Ok(match ty {
        Type::Builtin(name) => json!({"kind":"builtin","keyword":name}),
        Type::Param(key) if &key.scope == scope => json!({"kind":"param","binderId":key.id}),
        Type::Owner(owner, args) => {
            json!({"kind":"owner","ownerRef":{"moduleId":owner.module_id,"declarationId":owner.declaration_id},
            "arguments":args.iter().map(|t| describe_type(t, scope)).collect::<Result<Vec<_>,_>>()?})
        }
        _ => return Err("unsupported helper type".into()),
    })
}

fn declaration_type(
    ty: &Type,
    scope: &Scope,
    imports: &[NamedImport],
    graph: &InterfaceGraph,
) -> Result<String, String> {
    Ok(match ty {
        Type::Builtin(name) => name.clone(),
        Type::Param(key) if &key.scope == scope => format!("__lykn_T{}", key.id),
        Type::Owner(owner, args) => {
            let alias = imports
                .iter()
                .find(|import| {
                    matches!(
                        graph.resolve_export(&import.specifier, &import.imported),
                        Ok(BoundaryExport::Owner(export)) if &export.owner_ref == owner
                    )
                })
                .ok_or("owner has no imported declaration binding")?;
            let name = to_js_identifier(&alias.local);
            if args.is_empty() {
                name
            } else {
                let args = args
                    .iter()
                    .map(|arg| declaration_type(arg, scope, imports, graph))
                    .collect::<Result<Vec<_>, _>>()?;
                format!("{name}<{}>", args.join(", "))
            }
        }
        _ => return Err("unsupported helper declaration type".into()),
    })
}

fn parse_type(
    expr: &SExpr,
    parameters: &[String],
    scope: &Scope,
    imports: &[NamedImport],
    graph: &InterfaceGraph,
) -> Result<Type, String> {
    if let Some(keyword) = expr.as_keyword() {
        if let Some(slot) = parameters.iter().position(|p| p == keyword) {
            return Ok(Type::Param(BinderKey {
                scope: scope.clone(),
                id: slot as u64,
            }));
        }
        if matches!(keyword, "boolean" | "number" | "string") {
            return Ok(Type::Builtin(keyword.into()));
        }
        return Err(format!("unsupported helper type :{keyword}"));
    }
    let parts = expr.as_list().ok_or("invalid helper type")?;
    let owner_name = parts
        .first()
        .and_then(SExpr::as_keyword)
        .ok_or("invalid applied owner")?;
    let import = imports
        .iter()
        .find(|i| i.local == owner_name)
        .ok_or("result owner must be imported")?;
    let BoundaryExport::Owner(export) = graph
        .resolve_export(&import.specifier, &import.imported)
        .map_err(|e| e.to_string())?
    else {
        return Err("expected imported owner".into());
    };
    let owner = graph
        .owner(&export.owner_ref)
        .ok_or("missing imported owner")?;
    if parts.len() - 1 != owner.parameters.len() {
        return Err("incorrect owner arity".into());
    }
    let args = parts[1..]
        .iter()
        .map(|a| parse_type(a, parameters, scope, imports, graph))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Type::Owner(export.owner_ref.clone(), args))
}

fn leaf(expr: &SExpr, locals: &BTreeMap<String, Type>) -> Result<Type, String> {
    if let Some(name) = expr.as_atom() {
        return locals
            .get(name)
            .cloned()
            .ok_or_else(|| format!("ambient helper read {name:?}"));
    }
    Ok(Type::Builtin(
        match expr {
            SExpr::String { .. } => "string",
            SExpr::Number { value, .. } if value.is_finite() => "number",
            SExpr::Bool { .. } => "boolean",
            _ => return Err("unsupported helper leaf".into()),
        }
        .into(),
    ))
}

fn substitute_field(ty: &Type, scope: &Scope, arguments: &[Type]) -> Result<Type, String> {
    Ok(match ty {
        Type::Param(key) if &key.scope == scope => arguments
            .get(key.id as usize)
            .cloned()
            .ok_or("invalid owner binder")?,
        Type::Builtin(_) => ty.clone(),
        Type::Owner(owner, args) => Type::Owner(
            owner.clone(),
            args.iter()
                .map(|t| substitute_field(t, scope, arguments))
                .collect::<Result<Vec<_>, _>>()?,
        ),
        _ => return Err("unsupported owner field".into()),
    })
}

fn prove(
    expr: &SExpr,
    locals: &BTreeMap<String, Type>,
    result: &Type,
    owner: &crate::type_interfaces::versioned::Owner,
    owner_name: &str,
) -> Result<(), String> {
    let parts = expr.as_list();
    if let Some(parts) = parts
        && matches!(
            parts.first().and_then(SExpr::as_form_head),
            Some("if" | "?")
        )
    {
        if parts.len() != 4 || leaf(&parts[1], locals)? != Type::Builtin("boolean".into()) {
            return Err("helper requires a total boolean conditional".into());
        }
        prove(&parts[2], locals, result, owner, owner_name)?;
        return prove(&parts[3], locals, result, owner, owner_name);
    }
    let head = parts
        .and_then(|p| p.first())
        .and_then(SExpr::as_atom)
        .or_else(|| expr.as_atom())
        .ok_or("expected qualified constructor")?;
    let case_name = head
        .strip_prefix(owner_name)
        .and_then(|s| s.strip_prefix(':'))
        .ok_or("wrong constructor owner")?;
    let case = owner
        .cases
        .iter()
        .find(|c| c.name == case_name)
        .ok_or("unknown helper constructor")?;
    let actuals = parts.map_or(&[][..], |p| &p[1..]);
    if actuals.len() != case.fields.len() || (parts.is_some() && case.fields.is_empty()) {
        return Err("incorrect helper constructor arity".into());
    }
    let Type::Owner(_, arguments) = result else {
        return Err("invalid result owner".into());
    };
    let scope = Scope::Owner(owner.owner_ref.clone());
    for (actual, field) in actuals.iter().zip(&case.fields) {
        if leaf(actual, locals)? != substitute_field(&field.ty, &scope, arguments)? {
            return Err("helper constructor payload type mismatch".into());
        }
    }
    Ok(())
}

pub(super) fn build(
    unit: &ClosureUnit,
    imports: &[NamedImport],
    graph: &InterfaceGraph,
) -> Result<HelperBuild, String> {
    if !matches!(unit.options.profile, Profile::Mutable | Profile::Default) {
        return Err("helper cannot select an owner".into());
    }
    for import in imports {
        if !matches!(
            graph.resolve_export(&import.specifier, &import.imported),
            Ok(BoundaryExport::Owner(_))
        ) {
            return Err("helper imports must name verified owners".into());
        }
    }
    let parsed = reader::read(&unit.source).map_err(|e| e.to_string())?;
    let mut functions = Vec::new();
    let mut exports = BTreeSet::new();
    for form in &parsed {
        let parts = form.as_list().ok_or("invalid helper form")?;
        match parts.first().and_then(SExpr::as_form_head) {
            Some("func") => functions.push(parts),
            Some("exports") => {
                for name in &parts[1..] {
                    let name = name.as_atom().ok_or("invalid helper export")?;
                    if !exports.insert(name.to_owned()) {
                        return Err("duplicate helper export".into());
                    }
                }
            }
            Some("import") => {}
            _ => return Err("unsupported helper declaration".into()),
        }
    }
    let mut callables = Vec::new();
    let mut wire_exports = Vec::new();
    let mut callable_exports = BTreeMap::new();
    let mut function_declarations = String::new();
    let mut names = BTreeSet::new();
    for function in functions {
        if function.len() != 8
            || function[2].as_keyword() != Some("args")
            || function[4].as_keyword() != Some("returns")
            || function[6].as_keyword() != Some("body")
        {
            return Err("helper requires args, returns and one body".into());
        }
        let (name, parameters) = if let Some(signature) = function[1].as_list() {
            let name = signature
                .first()
                .and_then(SExpr::as_atom)
                .ok_or("invalid helper name")?;
            let params = signature[1..]
                .iter()
                .map(|p| {
                    p.as_atom()
                        .filter(|p| source_name(p) && *p != "_")
                        .map(str::to_owned)
                        .ok_or("invalid helper binder")
                })
                .collect::<Result<Vec<_>, _>>()?;
            (name, params)
        } else {
            (
                function[1].as_atom().ok_or("invalid helper name")?,
                Vec::new(),
            )
        };
        if !source_name(name)
            || name == "_"
            || !names.insert(emitted_identifier_key(name))
            || imports
                .iter()
                .any(|i| emitted_identifier_key(&i.local) == emitted_identifier_key(name))
            || parameters.iter().collect::<BTreeSet<_>>().len() != parameters.len()
            || parameters
                .iter()
                .any(|p| crate::analysis::BuiltinDtsType::parse(p).is_some() || p == name)
        {
            return Err("duplicate or conflicting helper binding".into());
        }
        let reference = CallableRef {
            module_id: unit.options.module_id.clone(),
            declaration_id: name.into(),
        };
        let scope = Scope::Callable(reference.clone());
        let parse = |expr| parse_type(expr, &parameters, &scope, imports, graph);
        let args = function[3].as_list().ok_or("invalid helper args")?;
        if args.len() % 2 != 0 {
            return Err("invalid helper args".into());
        }
        let mut locals = BTreeMap::new();
        let mut arg_types = Vec::new();
        for pair in args.chunks_exact(2) {
            let ty = parse(&pair[0])?;
            if !matches!(ty, Type::Builtin(_) | Type::Param(_)) {
                return Err("helper arguments must be builtin or rigid types".into());
            }
            let local = pair[1]
                .as_atom()
                .filter(|n| source_name(n) && *n != "_")
                .ok_or("invalid helper parameter")?;
            if locals
                .keys()
                .any(|n: &String| emitted_identifier_key(n) == emitted_identifier_key(local))
                || imports
                    .iter()
                    .any(|i| emitted_identifier_key(&i.local) == emitted_identifier_key(local))
                || emitted_identifier_key(local) == emitted_identifier_key(name)
            {
                return Err("conflicting helper parameter".into());
            }
            locals.insert(local.to_owned(), ty.clone());
            arg_types.push(ty);
        }
        let result = parse(&function[5])?;
        let Type::Owner(owner_ref, arguments) = &result else {
            return Err("helper must return an imported applied owner".into());
        };
        if arguments
            .iter()
            .any(|arg| !matches!(arg, Type::Builtin(_) | Type::Param(_)))
        {
            return Err("helper result arguments must be builtin or rigid types".into());
        }
        let owner = graph.owner(owner_ref).ok_or("missing result owner")?;
        let owner_name = function[5]
            .as_list()
            .and_then(|p| p.first())
            .and_then(SExpr::as_keyword)
            .ok_or("invalid result owner")?;
        prove(&function[7], &locals, &result, owner, owner_name)?;
        let wire_reference =
            json!({"moduleId":reference.module_id,"declarationId":reference.declaration_id});
        callables.push(json!({"callableRef":wire_reference,"name":name,
            "parameters":parameters.iter().enumerate().map(|(i,p)| json!({"binderId":i,"name":p})).collect::<Vec<_>>(),
            "signature":{"kind":"function","parameters":arg_types.iter().map(|t| describe_type(t, &scope)).collect::<Result<Vec<_>,_>>()?,
                "result":describe_type(&result, &scope)?}}));
        if exports.contains(name) {
            callable_exports.insert(
                emitted_identifier_key(name),
                CallableExport {
                    name: name.into(),
                    callable_ref: reference.clone(),
                    value_export: to_js_identifier(name),
                },
            );
            wire_exports.push(
                json!({"name":name,"callableRef":wire_reference,"valueExport":to_js_identifier(name)}),
            );
            let binders = (0..parameters.len())
                .map(|i| format!("__lykn_T{i}"))
                .collect::<Vec<_>>();
            let binders = if binders.is_empty() {
                String::new()
            } else {
                format!("<{}>", binders.join(", "))
            };
            let args = arg_types
                .iter()
                .enumerate()
                .map(|(i, ty)| {
                    Ok(format!(
                        "arg{i}: {}",
                        declaration_type(ty, &scope, imports, graph)?
                    ))
                })
                .collect::<Result<Vec<_>, String>>()?;
            let result = declaration_type(&result, &scope, imports, graph)?;
            function_declarations.push_str(&format!(
                "export declare function {}{binders}({}): {result};\n",
                to_js_identifier(name),
                args.join(", ")
            ));
        }
    }
    if callables.is_empty() || wire_exports.len() != exports.len() || exports.is_empty() {
        return Err("helper requires explicit defined exports".into());
    }
    let resolved = resolver::resolve(&parsed);
    let forms = crate::classifier::classify_with_options(
        &resolved,
        crate::classifier::ClassifierOptions {
            strict: true,
            kernel_only: false,
        },
    )
    .map_err(|e| format!("{e:?}"))?;
    let lowering = crate::type_interfaces::TypeGraph::for_nominal_lowering(graph);
    let analyzed = super::super::super::analyze_inner(
        forms,
        true,
        None,
        false,
        InterfaceMode::Resolved(&lowering, graph, None, None),
    )
    .map_err(|e| e.to_string())?;
    let kernel = crate::emitter::emit(&analyzed, unit.options.assertions == Assertions::Stripped)
        .map_err(|e| e.to_string())?;
    let javascript = crate::codegen::emit_module_js(&kernel).map_err(|e| e.to_string())?;
    let (mut declaration, warnings) =
        crate::emitter::dts::emit_dts_module(&analyzed, &unit.options.module_id);
    if declaration.is_empty() || !warnings.is_empty() {
        return Err(format!("helper declaration unavailable: {warnings:?}"));
    }
    declaration.push_str(&function_declarations);
    let module = json!({"moduleId":unit.options.module_id,"imports":unit.imports.iter().map(|e|
        json!({"specifier":e.specifier,"targetModuleId":e.target_module_id})).collect::<Vec<_>>(),
        "typeDefinitions":[],"callables":callables,"exports":wire_exports});
    let wire = json!({"schema":"lykn.type-interfaces","version":2,"currentModuleId":unit.options.module_id,"modules":[module]}).to_string();
    Ok(HelperBuild {
        product: ClosureProduct {
            module_id: unit.options.module_id.clone(),
            javascript,
            declaration,
            wire,
        },
        exports: callable_exports,
    })
}
