//! Internal, version-dispatched interface reader. This validates descriptions;
//! it cannot authenticate a producer or authorize compiler evidence.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

use super::{
    Export, FieldType, Import, InterfaceError, OwnerRef, TypeGraph, Visibility, check_name,
    identifier, invalid, nonempty, owner_label,
};
use crate::codegen::names::{emitted_identifier_key, emitted_text_identifier_key};

const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

/// Binder IDs are local to a declaration, including its namespace.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Scope {
    Owner(OwnerRef),
    Callable(CallableRef),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct BinderKey {
    pub scope: Scope,
    pub id: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CallableRef {
    pub module_id: String,
    pub declaration_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Binder {
    pub binder_id: u64,
    pub name: String,
}

/// Resolved types retain binder identities even when passed to another scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Type {
    Builtin(String),
    Param(BinderKey),
    Owner(OwnerRef, Vec<Type>),
    Function(Vec<Type>, Box<Type>),
}

#[derive(Debug, Clone)]
pub(crate) struct Field {
    pub name: String,
    pub ty: Type,
}

#[derive(Debug, Clone)]
pub(crate) struct Case {
    pub name: String,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProducerProfile {
    id: String,
    version: u32,
    capabilities: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct Owner {
    pub owner_ref: OwnerRef,
    pub name: String,
    pub visibility: Visibility,
    pub runtime_abi: String,
    pub parameters: Vec<Binder>,
    pub producer_profile: ProducerProfile,
    pub cases: Vec<Case>,
}

#[derive(Debug, Clone)]
pub(crate) struct Callable {
    pub callable_ref: CallableRef,
    pub name: String,
    pub parameters: Vec<Binder>,
    pub signature: Type,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CallableExport {
    pub name: String,
    pub callable_ref: CallableRef,
    pub value_export: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub(crate) enum BoundaryExport {
    Owner(Export),
    Callable(CallableExport),
}

#[derive(Debug, Clone)]
pub(crate) struct Module {
    pub module_id: String,
    pub imports: Vec<Import>,
    pub type_definitions: Vec<Owner>,
    pub callables: Vec<Callable>,
    pub exports: Vec<BoundaryExport>,
}

#[derive(Debug, Clone)]
pub(crate) struct InterfaceGraph {
    current: String,
    modules: BTreeMap<String, Module>,
    owners: BTreeMap<OwnerRef, Owner>,
    callables: BTreeMap<CallableRef, Callable>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OwnerInstance {
    pub owner_ref: OwnerRef,
    pub arguments: Vec<Type>,
    pub cases: Vec<InstanceCase>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InstanceCase {
    pub name: String,
    pub fields: Vec<(String, Type)>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Envelope {
    schema: String,
    version: u32,
    current_module_id: String,
    modules: Vec<WireModule>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WireModule {
    module_id: String,
    imports: Vec<Import>,
    type_definitions: Vec<WireOwner>,
    callables: Vec<WireCallable>,
    exports: Vec<BoundaryExport>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WireOwner {
    owner_ref: OwnerRef,
    name: String,
    visibility: Visibility,
    runtime_abi: String,
    parameters: Vec<Binder>,
    producer_profile: ProducerProfile,
    cases: Vec<WireCase>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireCase {
    name: String,
    fields: Vec<WireField>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireField {
    name: String,
    #[serde(rename = "type")]
    ty: WireType,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WireCallable {
    callable_ref: CallableRef,
    name: String,
    parameters: Vec<Binder>,
    signature: WireType,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum WireType {
    Builtin {
        keyword: String,
    },
    Param {
        #[serde(rename = "binderId")]
        binder_id: u64,
    },
    Owner {
        #[serde(rename = "ownerRef")]
        owner_ref: OwnerRef,
        arguments: Vec<WireType>,
    },
    Function {
        parameters: Vec<WireType>,
        result: Box<WireType>,
    },
}

// Serde's struct decoder catches duplicate known members. Scan all objects
// first as well, including maps and members of otherwise unknown objects.
struct Unique;

impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Check;
        impl<'de> Visitor<'de> for Check {
            type Value = Unique;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("JSON data with unique object keys")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Unique, A::Error> {
                use serde::de::Error;
                let mut keys = BTreeSet::new();
                while let Some(key) = map.next_key::<String>()? {
                    if !keys.insert(key.clone()) {
                        return Err(A::Error::custom(format!("duplicate key {key:?}")));
                    }
                    map.next_value::<Unique>()?;
                }
                Ok(Unique)
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Unique, A::Error> {
                while seq.next_element::<Unique>()?.is_some() {}
                Ok(Unique)
            }
            fn visit_bool<E: serde::de::Error>(self, _: bool) -> Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_i64<E: serde::de::Error>(self, _: i64) -> Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_u64<E: serde::de::Error>(self, _: u64) -> Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_f64<E: serde::de::Error>(self, _: f64) -> Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_str<E: serde::de::Error>(self, _: &str) -> Result<Unique, E> {
                Ok(Unique)
            }
            fn visit_unit<E: serde::de::Error>(self) -> Result<Unique, E> {
                Ok(Unique)
            }
        }
        deserializer.deserialize_any(Check)
    }
}

fn profile(version: u32) -> ProducerProfile {
    ProducerProfile {
        id: "lykn.adt.producer".into(),
        version,
        capabilities: vec![
            match version {
                1 => "mutable-payload",
                _ => "outer-case-frozen",
            }
            .into(),
        ],
    }
}

fn check_parameters(parameters: &[Binder], name: &str) -> Result<(), InterfaceError> {
    let mut ids = BTreeSet::new();
    let mut names = BTreeSet::new();
    for parameter in parameters {
        if parameter.binder_id > MAX_SAFE_INTEGER
            || !ids.insert(parameter.binder_id)
            || !names.insert(&parameter.name)
            || !nonempty(&parameter.name)
            || parameter
                .name
                .chars()
                .any(|c| c.is_whitespace() || c == '\u{feff}')
            || parameter.name.contains([
                ':', '.', '[', ']', '/', '(', ')', '{', '}', '"', '\'', ';', ',', '`',
            ])
            || !identifier(&emitted_identifier_key(&parameter.name))
            || parameter.name == "_"
            || parameter.name == name
            || crate::analysis::BuiltinDtsType::parse(&parameter.name).is_some()
        {
            return Err(invalid(format!(
                "declaration {name:?} has invalid or duplicate parameter {:?}",
                parameter.name
            )));
        }
    }
    Ok(())
}

fn lift_type(ty: FieldType) -> WireType {
    match ty {
        FieldType::Builtin { keyword } => WireType::Builtin { keyword },
        FieldType::Adt { owner_ref } => WireType::Owner {
            owner_ref,
            arguments: Vec::new(),
        },
    }
}

fn lift(graph: TypeGraph) -> Envelope {
    let current_module_id = graph.current_module_id().to_owned();
    // TypeGraph has already validated the exact v1 envelope and all its edges.
    let modules = graph
        .modules
        .into_values()
        .map(|module| WireModule {
            module_id: module.module_id,
            imports: module.imports,
            type_definitions: module
                .type_definitions
                .into_iter()
                .map(|owner| WireOwner {
                    owner_ref: owner.owner_ref,
                    name: owner.name,
                    visibility: owner.visibility,
                    runtime_abi: "lykn.adt.v1".into(),
                    parameters: Vec::new(),
                    producer_profile: profile(1),
                    cases: owner
                        .cases
                        .into_iter()
                        .map(|case| WireCase {
                            name: case.name,
                            fields: case
                                .fields
                                .into_iter()
                                .map(|field| WireField {
                                    name: field.name,
                                    ty: lift_type(field.ty),
                                })
                                .collect(),
                        })
                        .collect(),
                })
                .collect(),
            callables: Vec::new(),
            exports: module
                .exports
                .into_iter()
                .map(BoundaryExport::Owner)
                .collect(),
        })
        .collect();
    Envelope {
        schema: "lykn.type-interfaces".into(),
        version: 2,
        current_module_id,
        modules,
    }
}

impl InterfaceGraph {
    /// Decode exactly the selected wire version. A failed v2 decode never
    /// falls back to v1. V1 is validated by its existing reader before lifting.
    pub fn from_json(json: &str) -> Result<Self, InterfaceError> {
        serde_json::from_str::<Unique>(json)?;
        let value: serde_json::Value = serde_json::from_str(json)?;
        check_wire_records(&value)?;
        #[derive(Deserialize)]
        struct Version {
            version: u32,
        }
        let version: Version = serde_json::from_str(json)?;
        match version.version {
            1 => Self::validate(lift(TypeGraph::from_json(json)?), true),
            2 => Self::validate(serde_json::from_str(json)?, false),
            other => Err(invalid(format!("unsupported interface version {other}"))),
        }
    }

    fn validate(input: Envelope, legacy: bool) -> Result<Self, InterfaceError> {
        if input.schema != "lykn.type-interfaces" || input.version != 2 {
            return Err(invalid("expected lykn.type-interfaces v2"));
        }
        if !nonempty(&input.current_module_id) {
            return Err(invalid("currentModuleId must be non-empty"));
        }
        let mut wire = BTreeMap::new();
        for module in input.modules {
            let id = module.module_id.clone();
            if !nonempty(&id) || wire.insert(id.clone(), module).is_some() {
                return Err(invalid(format!("invalid or duplicate module {id:?}")));
            }
        }
        if !wire.contains_key(&input.current_module_id) {
            return Err(invalid(format!(
                "currentModuleId {:?} has no module record",
                input.current_module_id
            )));
        }
        let mut reached = BTreeSet::new();
        let mut pending = vec![input.current_module_id.clone()];
        while let Some(id) = pending.pop() {
            if !reached.insert(id.clone()) {
                continue;
            }
            let module = wire
                .get(&id)
                .ok_or_else(|| invalid(format!("module {id:?} has no module record")))?;
            let mut specifiers = BTreeSet::new();
            for import in &module.imports {
                if !nonempty(&import.specifier) || !specifiers.insert(&import.specifier) {
                    return Err(invalid(format!(
                        "module {id:?} has invalid or duplicate import {:?}",
                        import.specifier
                    )));
                }
                pending.push(import.target_module_id.clone());
            }
        }
        if reached.len() != wire.len() {
            return Err(invalid(
                "modules contains records unreachable from currentModuleId",
            ));
        }

        // Index every declaration and binder table before resolving any type.
        let mut owner_parameters = BTreeMap::new();
        let mut callable_parameters = BTreeMap::new();
        for (id, module) in &wire {
            let mut names = BTreeSet::new();
            for owner in &module.type_definitions {
                let key = &owner.owner_ref;
                if key.module_id != *id
                    || !nonempty(&key.declaration_id)
                    || owner_parameters
                        .insert(key.clone(), owner.parameters.clone())
                        .is_some()
                {
                    return Err(invalid(format!(
                        "invalid or duplicate OwnerRef {:?}",
                        owner_label(key)
                    )));
                }
                check_name(&mut names, &owner.name, id)?;
                check_parameters(&owner.parameters, &owner.name)?;
                let expected = match owner.runtime_abi.as_str() {
                    "lykn.adt.v1" => profile(1),
                    "lykn.adt.v2" => profile(2),
                    _ => {
                        return Err(invalid(format!(
                            "owner {:?} has unsupported runtimeAbi",
                            owner_label(key)
                        )));
                    }
                };
                if owner.producer_profile != expected {
                    return Err(invalid(format!(
                        "owner {:?} has inconsistent producerProfile",
                        owner_label(key)
                    )));
                }
                if owner.cases.is_empty() {
                    return Err(invalid(format!(
                        "owner {:?} has no cases",
                        owner_label(key)
                    )));
                }
                let mut cases = BTreeSet::new();
                for case in &owner.cases {
                    check_name(&mut cases, &case.name, id)?;
                    let mut fields = BTreeSet::new();
                    for field in &case.fields {
                        check_name(&mut fields, &field.name, id)?;
                        if emitted_identifier_key(&field.name) == "tag" {
                            return Err(invalid(format!(
                                "owner {:?} reserves field name \"tag\"",
                                owner_label(key)
                            )));
                        }
                    }
                }
            }
            for callable in &module.callables {
                let key = &callable.callable_ref;
                if key.module_id != *id
                    || !nonempty(&key.declaration_id)
                    || callable_parameters
                        .insert(key.clone(), callable.parameters.clone())
                        .is_some()
                {
                    return Err(invalid(format!(
                        "module {id:?} has invalid or duplicate CallableRef {key:?}"
                    )));
                }
                check_name(&mut names, &callable.name, id)?;
                check_parameters(&callable.parameters, &callable.name)?;
            }
        }
        let mut modules = BTreeMap::new();
        let mut owners = BTreeMap::new();
        let mut callables = BTreeMap::new();
        for (id, module) in wire {
            let mut definitions = Vec::new();
            let mut functions = Vec::new();
            for owner in module.type_definitions {
                let scope = Scope::Owner(owner.owner_ref.clone());
                let mut cases = Vec::new();
                for case in owner.cases {
                    let mut fields = Vec::new();
                    for field in case.fields {
                        let ty = resolve_type(
                            field.ty,
                            &scope,
                            &owner.parameters,
                            &owner_parameters,
                            false,
                        )?;
                        fields.push(Field {
                            name: field.name,
                            ty,
                        });
                    }
                    cases.push(Case {
                        name: case.name,
                        fields,
                    });
                }
                let resolved = Owner {
                    owner_ref: owner.owner_ref,
                    name: owner.name,
                    visibility: owner.visibility,
                    runtime_abi: owner.runtime_abi,
                    parameters: owner.parameters,
                    producer_profile: owner.producer_profile,
                    cases,
                };
                owners.insert(resolved.owner_ref.clone(), resolved.clone());
                definitions.push(resolved);
            }
            for callable in module.callables {
                let scope = Scope::Callable(callable.callable_ref.clone());
                let signature = resolve_type(
                    callable.signature,
                    &scope,
                    &callable.parameters,
                    &owner_parameters,
                    false,
                )?;
                if !matches!(signature, Type::Function(..)) {
                    return Err(invalid(format!(
                        "callable {:?} signature must be a function",
                        callable.callable_ref
                    )));
                }
                let resolved = Callable {
                    callable_ref: callable.callable_ref,
                    name: callable.name,
                    parameters: callable.parameters,
                    signature,
                };
                callables.insert(resolved.callable_ref.clone(), resolved.clone());
                functions.push(resolved);
            }
            modules.insert(
                id.clone(),
                Module {
                    module_id: id,
                    imports: module.imports,
                    type_definitions: definitions,
                    callables: functions,
                    exports: module.exports,
                },
            );
        }
        let graph = Self {
            current: input.current_module_id,
            modules,
            owners,
            callables,
        };
        graph.validate_edges(legacy)?;
        Ok(graph)
    }

    fn validate_edges(&self, legacy: bool) -> Result<(), InterfaceError> {
        for (id, module) in &self.modules {
            let mut names = BTreeSet::new();
            let mut physical = BTreeSet::new();
            for export in &module.exports {
                match export {
                    BoundaryExport::Owner(export) => {
                        check_name(&mut names, &export.name, id)?;
                        let owner = self.owners.get(&export.owner_ref).ok_or_else(|| {
                            invalid(format!(
                                "OwnerRef {:?} is unresolved",
                                owner_label(&export.owner_ref)
                            ))
                        })?;
                        if owner.visibility != Visibility::Public {
                            return Err(invalid(format!(
                                "OwnerRef {:?} is private",
                                owner_label(&export.owner_ref)
                            )));
                        }
                        let expected: BTreeSet<_> =
                            owner.cases.iter().map(|c| c.name.as_str()).collect();
                        let provided: BTreeSet<_> =
                            export.case_exports.keys().map(String::as_str).collect();
                        if expected != provided {
                            return Err(invalid(format!(
                                "module {id:?} has malformed caseExports for {:?}",
                                export.name
                            )));
                        }
                        for name in std::iter::once(&export.namespace_export)
                            .chain(std::iter::once(&export.owner_token_export))
                            .chain(export.case_exports.values())
                        {
                            check_physical(&mut physical, name, id)?;
                        }
                        if !legacy {
                            check_abi_name(
                                &export.owner_token_export,
                                &owner.runtime_abi,
                                "owner",
                                id,
                            )?;
                            for name in export.case_exports.values() {
                                check_abi_name(name, &owner.runtime_abi, "case", id)?;
                            }
                        }
                        if !legacy && !self.owner_route(id, &export.owner_ref) {
                            return Err(invalid(format!(
                                "module {id:?} has no defining import route for {:?}",
                                export.name
                            )));
                        }
                    }
                    BoundaryExport::Callable(export) => {
                        check_name(&mut names, &export.name, id)?;
                        check_physical(&mut physical, &export.value_export, id)?;
                        if !self.callables.contains_key(&export.callable_ref) {
                            return Err(invalid(format!(
                                "CallableRef {:?} is unresolved",
                                export.callable_ref
                            )));
                        }
                        if !self.callable_route(id, &export.callable_ref) {
                            return Err(invalid(format!(
                                "module {id:?} has no defining import route for {:?}",
                                export.name
                            )));
                        }
                    }
                }
            }
        }
        if legacy {
            return Ok(());
        }
        // A nominal reference can use a private owner within its defining
        // module. Crossing a module boundary requires a public, grounded route.
        let mut dependencies = BTreeMap::new();
        for (key, owner) in &self.owners {
            let mut refs = BTreeSet::new();
            for case in &owner.cases {
                for field in &case.fields {
                    self.check_type_edges(&field.ty, &key.module_id, Some(owner), &mut refs)?;
                }
            }
            refs.remove(key);
            dependencies.insert(key.clone(), refs);
        }
        for (key, callable) in &self.callables {
            self.check_type_edges(
                &callable.signature,
                &key.module_id,
                None,
                &mut BTreeSet::new(),
            )?;
        }
        // Mutual recursion is outside the supported source contract. Walk
        // references without expanding definitions.
        for root in dependencies.keys() {
            let mut seen = BTreeSet::new();
            let mut pending: Vec<_> = dependencies[root].iter().collect();
            while let Some(next) = pending.pop() {
                if next == root {
                    return Err(invalid(format!(
                        "mutually recursive owner {:?}",
                        owner_label(root)
                    )));
                }
                if seen.insert(next) {
                    pending.extend(dependencies[next].iter());
                }
            }
        }
        Ok(())
    }

    fn owner_route(&self, start: &str, owner: &OwnerRef) -> bool {
        let mut seen = BTreeSet::new();
        let mut pending = vec![start];
        while let Some(id) = pending.pop() {
            if !seen.insert(id) {
                continue;
            }
            if id == owner.module_id
                && self.modules[id]
                    .exports
                    .iter()
                    .any(|e| matches!(e, BoundaryExport::Owner(x) if &x.owner_ref == owner))
            {
                return true;
            }
            for import in &self.modules[id].imports {
                let target = &self.modules[&import.target_module_id];
                if target
                    .exports
                    .iter()
                    .any(|e| matches!(e, BoundaryExport::Owner(x) if &x.owner_ref == owner))
                {
                    pending.push(&target.module_id);
                }
            }
        }
        false
    }

    fn callable_route(&self, start: &str, callable: &CallableRef) -> bool {
        let mut seen = BTreeSet::new();
        let mut pending = vec![start];
        while let Some(id) = pending.pop() {
            if !seen.insert(id) {
                continue;
            }
            if id == callable.module_id
                && self.modules[id].exports.iter().any(
                    |e| matches!(e, BoundaryExport::Callable(x) if &x.callable_ref == callable),
                )
            {
                return true;
            }
            for import in &self.modules[id].imports {
                let target = &self.modules[&import.target_module_id];
                if target.exports.iter().any(
                    |e| matches!(e, BoundaryExport::Callable(x) if &x.callable_ref == callable),
                ) {
                    pending.push(&target.module_id);
                }
            }
        }
        false
    }

    fn check_type_edges(
        &self,
        ty: &Type,
        module: &str,
        containing: Option<&Owner>,
        refs: &mut BTreeSet<OwnerRef>,
    ) -> Result<(), InterfaceError> {
        match ty {
            Type::Owner(key, args) => {
                let target = &self.owners[key];
                if key.module_id != module
                    && (target.visibility != Visibility::Public || !self.owner_route(module, key))
                {
                    return Err(invalid(format!(
                        "module {module:?} cannot access OwnerRef {:?}",
                        owner_label(key)
                    )));
                }
                if let Some(owner) = containing
                    && &owner.owner_ref == key
                {
                    let expected: Vec<_> = owner
                        .parameters
                        .iter()
                        .map(|p| {
                            Type::Param(BinderKey {
                                scope: Scope::Owner(key.clone()),
                                id: p.binder_id,
                            })
                        })
                        .collect();
                    if args != &expected {
                        return Err(invalid(format!(
                            "nonregular recursive application of {:?}",
                            owner_label(key)
                        )));
                    }
                }
                refs.insert(key.clone());
                for arg in args {
                    self.check_type_edges(arg, module, containing, refs)?;
                }
            }
            Type::Function(args, result) => {
                for arg in args {
                    self.check_type_edges(arg, module, containing, refs)?;
                }
                self.check_type_edges(result, module, containing, refs)?;
            }
            Type::Builtin(_) | Type::Param(_) => {}
        }
        Ok(())
    }

    pub fn current_module_id(&self) -> &str {
        &self.current
    }

    pub fn module(&self, id: &str) -> Option<&Module> {
        self.modules.get(id)
    }

    pub(crate) fn modules(&self) -> impl Iterator<Item = &Module> {
        self.modules.values()
    }

    pub fn owner(&self, key: &OwnerRef) -> Option<&Owner> {
        self.owners.get(key)
    }

    pub fn callable(&self, key: &CallableRef) -> Option<&Callable> {
        self.callables.get(key)
    }

    /// Instantiate one use without changing its declaration or expanding
    /// recursive owners. Substitution is simultaneous and scope-sensitive.
    pub fn instantiate_owner(
        &self,
        key: &OwnerRef,
        arguments: &[Type],
    ) -> Result<OwnerInstance, InterfaceError> {
        let owner = self
            .owner(key)
            .ok_or_else(|| invalid(format!("unknown OwnerRef {:?}", owner_label(key))))?;
        let substitutions =
            self.substitutions(Scope::Owner(key.clone()), &owner.parameters, arguments)?;
        Ok(OwnerInstance {
            owner_ref: key.clone(),
            arguments: arguments.to_vec(),
            cases: owner
                .cases
                .iter()
                .map(|case| InstanceCase {
                    name: case.name.clone(),
                    fields: case
                        .fields
                        .iter()
                        .map(|field| (field.name.clone(), substitute(&field.ty, &substitutions)))
                        .collect(),
                })
                .collect(),
        })
    }

    /// Instantiate a named callable's monomorphic signature for one use.
    pub fn instantiate_callable(
        &self,
        key: &CallableRef,
        arguments: &[Type],
    ) -> Result<Type, InterfaceError> {
        let callable = self
            .callable(key)
            .ok_or_else(|| invalid(format!("unknown CallableRef {key:?}")))?;
        let substitutions = self.substitutions(
            Scope::Callable(key.clone()),
            &callable.parameters,
            arguments,
        )?;
        Ok(substitute(&callable.signature, &substitutions))
    }

    fn substitutions(
        &self,
        scope: Scope,
        parameters: &[Binder],
        arguments: &[Type],
    ) -> Result<BTreeMap<BinderKey, Type>, InterfaceError> {
        if parameters.len() != arguments.len() {
            return Err(invalid(format!(
                "{scope:?} expects {} arguments, got {}",
                parameters.len(),
                arguments.len()
            )));
        }
        for argument in arguments {
            self.check_argument(argument, false)?;
        }
        Ok(parameters
            .iter()
            .zip(arguments)
            .map(|(parameter, argument)| {
                (
                    BinderKey {
                        scope: scope.clone(),
                        id: parameter.binder_id,
                    },
                    argument.clone(),
                )
            })
            .collect())
    }

    fn check_argument(&self, ty: &Type, return_position: bool) -> Result<(), InterfaceError> {
        match ty {
            Type::Builtin(name) => {
                if crate::analysis::BuiltinDtsType::parse(name).is_none()
                    || (name == "void" && !return_position)
                {
                    return Err(invalid(format!("unsupported builtin {name:?}")));
                }
            }
            Type::Param(key) => {
                let parameters = match &key.scope {
                    Scope::Owner(owner) => self.owner(owner).map(|o| &o.parameters),
                    Scope::Callable(callable) => self.callable(callable).map(|c| &c.parameters),
                };
                if !parameters.is_some_and(|p| p.iter().any(|p| p.binder_id == key.id)) {
                    return Err(invalid(format!("unbound parameter {key:?}")));
                }
            }
            Type::Owner(key, arguments) => {
                let owner = self
                    .owner(key)
                    .ok_or_else(|| invalid(format!("unknown OwnerRef {:?}", owner_label(key))))?;
                if owner.parameters.len() != arguments.len() {
                    return Err(invalid(format!(
                        "OwnerRef {:?} has wrong argument count",
                        owner_label(key)
                    )));
                }
                for argument in arguments {
                    self.check_argument(argument, false)?;
                }
            }
            Type::Function(arguments, result) => {
                for argument in arguments {
                    self.check_argument(argument, false)?;
                }
                self.check_argument(result, true)?;
            }
        }
        Ok(())
    }

    /// Resolve an exact literal import and a normalized boundary name.
    pub fn resolve_export(
        &self,
        specifier: &str,
        name: &str,
    ) -> Result<&BoundaryExport, InterfaceError> {
        let current = &self.modules[&self.current];
        let import = current
            .imports
            .iter()
            .find(|i| i.specifier == specifier)
            .ok_or_else(|| {
                invalid(format!(
                    "module {:?} has no import {specifier:?}",
                    self.current
                ))
            })?;
        self.module_export(&import.target_module_id, name)
    }

    pub fn module_export(&self, id: &str, name: &str) -> Result<&BoundaryExport, InterfaceError> {
        let module = self
            .modules
            .get(id)
            .ok_or_else(|| invalid(format!("unknown module {id:?}")))?;
        let name = emitted_identifier_key(name);
        module
            .exports
            .iter()
            .find(|e| {
                let raw = match e {
                    BoundaryExport::Owner(e) => &e.name,
                    BoundaryExport::Callable(e) => &e.name,
                };
                emitted_identifier_key(raw) == name
            })
            .ok_or_else(|| invalid(format!("export {name:?} not found in module {id:?}")))
    }
}

// Serde also supports positional sequences for structs. The wire contract
// permits records only, so check container shapes before typed decoding.
fn check_wire_records(value: &serde_json::Value) -> Result<(), InterfaceError> {
    use serde_json::Value;
    fn record(value: &Value, path: &str) -> Result<(), InterfaceError> {
        if !value.is_object() {
            return Err(invalid(format!("{path} must be a record")));
        }
        Ok(())
    }
    fn member(value: &Value, key: &str, path: &str) -> Result<(), InterfaceError> {
        if let Some(child) = value.get(key) {
            record(child, &format!("{path}.{key}"))?;
        }
        Ok(())
    }
    fn list<'a>(value: &'a Value, key: &str, path: &str) -> Result<&'a [Value], InterfaceError> {
        match value.get(key) {
            None => Ok(&[]),
            Some(child) => child
                .as_array()
                .map(Vec::as_slice)
                .ok_or_else(|| invalid(format!("{path}.{key} must be an array"))),
        }
    }
    fn ty(value: &Value, path: &str) -> Result<(), InterfaceError> {
        record(value, path)?;
        member(value, "ownerRef", path)?;
        for (key, children) in [
            (
                "arguments",
                value.get("arguments").and_then(Value::as_array),
            ),
            (
                "parameters",
                value.get("parameters").and_then(Value::as_array),
            ),
        ] {
            if let Some(children) = children {
                for (i, child) in children.iter().enumerate() {
                    ty(child, &format!("{path}.{key}[{i}]"))?;
                }
            }
        }
        if let Some(result) = value.get("result") {
            ty(result, &format!("{path}.result"))?;
        }
        Ok(())
    }
    record(value, "typeInterfaces")?;
    for (i, module) in list(value, "modules", "typeInterfaces")?.iter().enumerate() {
        let path = format!("modules[{i}]");
        record(module, &path)?;
        for key in ["imports", "typeDefinitions", "callables", "exports"] {
            for (j, item) in list(module, key, &path)?.iter().enumerate() {
                let item_path = format!("{path}.{key}[{j}]");
                record(item, &item_path)?;
                match key {
                    "typeDefinitions" => {
                        member(item, "ownerRef", &item_path)?;
                        member(item, "producerProfile", &item_path)?;
                        for (k, binder) in list(item, "parameters", &item_path)?.iter().enumerate()
                        {
                            record(binder, &format!("{item_path}.parameters[{k}]"))?;
                        }
                        for (k, case) in list(item, "cases", &item_path)?.iter().enumerate() {
                            let case_path = format!("{item_path}.cases[{k}]");
                            record(case, &case_path)?;
                            for (n, field) in list(case, "fields", &case_path)?.iter().enumerate() {
                                let field_path = format!("{case_path}.fields[{n}]");
                                record(field, &field_path)?;
                                if let Some(field_type) = field.get("type") {
                                    ty(field_type, &format!("{field_path}.type"))?;
                                }
                            }
                        }
                    }
                    "callables" => {
                        member(item, "callableRef", &item_path)?;
                        for (k, binder) in list(item, "parameters", &item_path)?.iter().enumerate()
                        {
                            record(binder, &format!("{item_path}.parameters[{k}]"))?;
                        }
                        if let Some(signature) = item.get("signature") {
                            ty(signature, &format!("{item_path}.signature"))?;
                        }
                    }
                    "exports" => {
                        for key in ["ownerRef", "callableRef", "caseExports"] {
                            member(item, key, &item_path)?;
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

fn substitute(ty: &Type, substitutions: &BTreeMap<BinderKey, Type>) -> Type {
    match ty {
        // Do not descend into the replacement. In particular T -> E and
        // E -> T is a swap, even within a nested application or callback.
        Type::Param(key) => substitutions.get(key).unwrap_or(ty).clone(),
        Type::Builtin(_) => ty.clone(),
        Type::Owner(key, args) => Type::Owner(
            key.clone(),
            args.iter()
                .map(|arg| substitute(arg, substitutions))
                .collect(),
        ),
        Type::Function(args, result) => Type::Function(
            args.iter()
                .map(|arg| substitute(arg, substitutions))
                .collect(),
            Box::new(substitute(result, substitutions)),
        ),
    }
}

fn check_abi_name(name: &str, abi: &str, role: &str, module: &str) -> Result<(), InterfaceError> {
    let physical = emitted_text_identifier_key(name);
    if let Some(rest) = physical.strip_prefix("__lykn_adt_v")
        && let Some((version, suffix)) = rest.split_once('_')
        && !version.is_empty()
        && version.bytes().all(|b| b.is_ascii_digit())
    {
        let observed_role = if suffix.starts_with("owner_") {
            Some("owner")
        } else if suffix.starts_with("case_") {
            Some("case")
        } else {
            None
        };
        if let Some(observed_role) = observed_role
            && (abi != format!("lykn.adt.v{version}") || role != observed_role)
        {
            return Err(invalid(format!(
                "module {module:?} has incompatible ABI {role} export {name:?}"
            )));
        }
    }
    Ok(())
}

fn check_physical(
    names: &mut BTreeSet<String>,
    name: &str,
    module: &str,
) -> Result<(), InterfaceError> {
    let physical = emitted_text_identifier_key(name);
    if !identifier(&physical) || !names.insert(physical) {
        return Err(invalid(format!(
            "module {module:?} has invalid or colliding ESM name {name:?}"
        )));
    }
    Ok(())
}

fn resolve_type(
    ty: WireType,
    scope: &Scope,
    parameters: &[Binder],
    owners: &BTreeMap<OwnerRef, Vec<Binder>>,
    return_position: bool,
) -> Result<Type, InterfaceError> {
    Ok(match ty {
        WireType::Builtin { keyword } => {
            if crate::analysis::BuiltinDtsType::parse(&keyword).is_none()
                || (keyword == "void" && !return_position)
            {
                return Err(invalid(format!(
                    "unsupported builtin {keyword:?} in {scope:?}"
                )));
            }
            Type::Builtin(keyword)
        }
        WireType::Param { binder_id } => {
            if !parameters.iter().any(|p| p.binder_id == binder_id) {
                return Err(invalid(format!(
                    "unbound parameter {binder_id} in {scope:?}"
                )));
            }
            Type::Param(BinderKey {
                scope: scope.clone(),
                id: binder_id,
            })
        }
        WireType::Owner {
            owner_ref,
            arguments,
        } => {
            let params = owners.get(&owner_ref).ok_or_else(|| {
                invalid(format!(
                    "OwnerRef {:?} is unresolved in {scope:?}",
                    owner_label(&owner_ref)
                ))
            })?;
            if params.len() != arguments.len() {
                return Err(invalid(format!(
                    "OwnerRef {:?} expects {} arguments, got {}",
                    owner_label(&owner_ref),
                    params.len(),
                    arguments.len()
                )));
            }
            let arguments = arguments
                .into_iter()
                .map(|t| resolve_type(t, scope, parameters, owners, false))
                .collect::<Result<_, _>>()?;
            Type::Owner(owner_ref, arguments)
        }
        WireType::Function {
            parameters: args,
            result,
        } => {
            let args = args
                .into_iter()
                .map(|t| resolve_type(t, scope, parameters, owners, false))
                .collect::<Result<_, _>>()?;
            let result = resolve_type(*result, scope, parameters, owners, true)?;
            Type::Function(args, Box::new(result))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn owner(module: &str, id: &str) -> OwnerRef {
        OwnerRef {
            module_id: module.into(),
            declaration_id: id.into(),
        }
    }

    fn callable(module: &str, id: &str) -> CallableRef {
        CallableRef {
            module_id: module.into(),
            declaration_id: id.into(),
        }
    }

    fn param(id: u64) -> Value {
        json!({"kind":"param", "binderId":id})
    }

    fn builtin(name: &str) -> Value {
        json!({"kind":"builtin", "keyword":name})
    }

    fn application(module: &str, id: &str, args: Vec<Value>) -> Value {
        json!({"kind":"owner", "ownerRef":{"moduleId":module,"declarationId":id},"arguments":args})
    }

    fn fixture() -> Value {
        json!({
            "schema":"lykn.type-interfaces", "version":2, "currentModuleId":"app",
            "modules":[
                {"moduleId":"app","imports":[
                    {"specifier":"./barrel?one#part","targetModuleId":"barrel"},
                    {"specifier":"./direct","targetModuleId":"pkg?one"}
                ],"typeDefinitions":[],"callables":[],"exports":[]},
                {"moduleId":"barrel","imports":[{"specifier":"./pkg","targetModuleId":"pkg?one"}],
                 "typeDefinitions":[],"callables":[],"exports":[
                    {"name":"Renamed","ownerRef":{"moduleId":"pkg?one","declarationId":"Box"},
                     "namespaceExport":"Renamed","ownerTokenExport":"renamedToken","caseExports":{"Wrap":"renamedWrap"}},
                    {"name":"map","callableRef":{"moduleId":"pkg?one","declarationId":"Box"},"valueExport":"mapAlias"}
                ]},
                {"moduleId":"pkg?one","imports":[],"typeDefinitions":[
                    {"ownerRef":{"moduleId":"pkg?one","declarationId":"Box"},"name":"Box",
                     "visibility":"public","runtimeAbi":"lykn.adt.v2",
                     "parameters":[{"binderId":0,"name":"T"},{"binderId":1,"name":"E"}],
                     "producerProfile":{"id":"lykn.adt.producer","version":2,"capabilities":["outer-case-frozen"]},
                     "cases":[{"name":"Wrap","fields":[
                         {"name":"value","type":param(0)},
                         {"name":"meta","type":application("pkg?one","Metadata",vec![param(1)])},
                         {"name":"callback","type":{"kind":"function","parameters":[param(0)],"result":param(1)}},
                         {"name":"next","type":application("pkg?one","Box",vec![param(0),param(1)])}
                     ]}]
                    },
                    {"ownerRef":{"moduleId":"pkg?one","declarationId":"Metadata"},"name":"Metadata",
                     "visibility":"private","runtimeAbi":"lykn.adt.v1",
                     "parameters":[{"binderId":0,"name":"T"}],
                     "producerProfile":{"id":"lykn.adt.producer","version":1,"capabilities":["mutable-payload"]},
                     "cases":[{"name":"Info","fields":[{"name":"data","type":param(0)}]}]}
                ],"callables":[
                    {"callableRef":{"moduleId":"pkg?one","declarationId":"Box"},"name":"map",
                     "parameters":[{"binderId":0,"name":"T"},{"binderId":1,"name":"E"}],
                     "signature":{"kind":"function","parameters":[application("pkg?one","Box",vec![param(0),param(1)])],
                         "result":{"kind":"function","parameters":[param(1)],"result":builtin("void")}}}
                ],"exports":[
                    {"name":"Box","ownerRef":{"moduleId":"pkg?one","declarationId":"Box"},
                     "namespaceExport":"Box","ownerTokenExport":"boxToken","caseExports":{"Wrap":"boxWrap"}},
                    {"name":"map","callableRef":{"moduleId":"pkg?one","declarationId":"Box"},"valueExport":"map"}
                ]}
            ]
        })
    }

    fn read(value: Value) -> Result<InterfaceGraph, InterfaceError> {
        InterfaceGraph::from_json(&value.to_string())
    }

    #[test]
    fn mixed_graph_preserves_boundaries_scopes_and_fresh_instances() {
        let graph = read(fixture()).unwrap();
        assert_eq!(graph.current_module_id(), "app");
        let BoundaryExport::Owner(alias) = graph
            .resolve_export("./barrel?one#part", "Renamed")
            .unwrap()
        else {
            panic!()
        };
        let BoundaryExport::Owner(direct) = graph.resolve_export("./direct", "Box").unwrap() else {
            panic!()
        };
        assert_eq!(alias.owner_ref, direct.owner_ref);
        assert_ne!(alias.owner_token_export, direct.owner_token_export);
        assert!(graph.resolve_export("./barrel", "Renamed").is_err());
        let key = owner("pkg?one", "Box");
        let fun = callable("pkg?one", "Box");
        let owner_t = Type::Param(BinderKey {
            scope: Scope::Owner(key.clone()),
            id: 0,
        });
        let owner_e = Type::Param(BinderKey {
            scope: Scope::Owner(key.clone()),
            id: 1,
        });
        let callable_t = Type::Param(BinderKey {
            scope: Scope::Callable(fun.clone()),
            id: 0,
        });
        assert_ne!(owner_t, callable_t);
        let swap = graph
            .instantiate_owner(&key, &[owner_e.clone(), owner_t.clone()])
            .unwrap();
        assert_eq!(swap.cases[0].fields[0].1, owner_e);
        assert_eq!(
            swap.cases[0].fields[1].1,
            Type::Owner(owner("pkg?one", "Metadata"), vec![owner_t.clone()])
        );
        assert_eq!(
            swap.cases[0].fields[2].1,
            Type::Function(vec![owner_e.clone()], Box::new(owner_t.clone()))
        );
        assert_eq!(
            swap.cases[0].fields[3].1,
            Type::Owner(key.clone(), vec![owner_e, owner_t])
        );
        let text = Type::Builtin("string".into());
        let number = Type::Builtin("number".into());
        let first = graph
            .instantiate_owner(&key, &[text.clone(), number.clone()])
            .unwrap();
        let second = graph
            .instantiate_owner(&key, &[number.clone(), text.clone()])
            .unwrap();
        assert_ne!(first, second);
        assert_eq!(first.cases[0].fields[0].1, text.clone());
        let signature = graph
            .instantiate_callable(&fun, &[text.clone(), number.clone()])
            .unwrap();
        assert_eq!(
            signature,
            Type::Function(
                vec![Type::Owner(key.clone(), vec![text, number.clone()])],
                Box::new(Type::Function(
                    vec![number],
                    Box::new(Type::Builtin("void".into()))
                ))
            )
        );
        assert!(graph.instantiate_owner(&key, &[]).is_err());
        assert!(
            graph
                .instantiate_callable(&fun, &[Type::Builtin("void".into()), callable_t])
                .is_err()
        );
        assert_eq!(
            graph
                .owner(&owner("pkg?one", "Metadata"))
                .unwrap()
                .runtime_abi,
            "lykn.adt.v1"
        );
    }

    #[test]
    fn rejects_duplicates_and_never_downgrades() {
        for text in [
            r#"{"version":2,"version":1}"#,
            r#"{"version":2,"extra":{"a":1,"\u0061":2}}"#,
            r#"{"version":2,"extra":[{"a":1,"a":1}]}"#,
        ] {
            assert!(
                InterfaceGraph::from_json(text)
                    .unwrap_err()
                    .to_string()
                    .contains("duplicate key")
            );
        }
        let mut bad = fixture();
        bad["runtimeAbi"] = json!("lykn.adt.v1");
        assert!(read(bad).is_err());
        let mut bad = fixture();
        bad["modules"][2]["typeDefinitions"][0]
            .as_object_mut()
            .unwrap()
            .remove("parameters");
        assert!(read(bad).is_err());
        let mut bad = fixture();
        bad["version"] = json!(3);
        assert!(
            read(bad)
                .unwrap_err()
                .to_string()
                .contains("unsupported interface version")
        );
        assert!(TypeGraph::from_json(&fixture().to_string()).is_err());
        for version in ["2.0", "2e0", "-0"] {
            assert!(InterfaceGraph::from_json(&format!(r#"{{"version":{version}}}"#)).is_err());
        }
    }

    #[test]
    fn rejects_positional_arrays_in_every_record_position() {
        for path in [
            "",
            "/modules/0",
            "/modules/0/imports/0",
            "/modules/2/typeDefinitions/0",
            "/modules/2/typeDefinitions/0/ownerRef",
            "/modules/2/typeDefinitions/0/parameters/0",
            "/modules/2/typeDefinitions/0/producerProfile",
            "/modules/2/typeDefinitions/0/cases/0",
            "/modules/2/typeDefinitions/0/cases/0/fields/0",
            "/modules/2/typeDefinitions/0/cases/0/fields/0/type",
            "/modules/2/typeDefinitions/0/cases/0/fields/1/type/ownerRef",
            "/modules/2/typeDefinitions/0/cases/0/fields/2/type/parameters/0",
            "/modules/2/callables/0",
            "/modules/2/callables/0/callableRef",
            "/modules/2/callables/0/signature",
            "/modules/2/exports/0",
            "/modules/2/exports/0/caseExports",
            "/modules/2/exports/1/callableRef",
        ] {
            let mut bad = fixture();
            *bad.pointer_mut(path).unwrap() = json!([]);
            assert!(
                read(bad)
                    .unwrap_err()
                    .to_string()
                    .contains("must be a record"),
                "{path}"
            );
        }
        let mut v1 = json!({
            "schema":"lykn.type-interfaces","version":1,"runtimeAbi":"lykn.adt.v1",
            "currentModuleId":"pkg","modules":[{"moduleId":"pkg","imports":[],
                "typeDefinitions":[],"exports":[]}]
        });
        v1["modules"][0] = json!(["pkg", [], [], []]);
        assert!(
            read(v1)
                .unwrap_err()
                .to_string()
                .contains("must be a record")
        );
    }

    #[test]
    fn same_spelling_in_distinct_installations_keeps_distinct_owners() {
        let mut input = fixture();
        input["modules"][0]["imports"]
            .as_array_mut()
            .unwrap()
            .push(json!({"specifier":"./direct?two#part","targetModuleId":"pkg?two#part"}));
        input["modules"].as_array_mut().unwrap().push(json!({
            "moduleId":"pkg?two#part","imports":[],"typeDefinitions":[{
                "ownerRef":{"moduleId":"pkg?two#part","declarationId":"Box"},"name":"Box",
                "visibility":"public","runtimeAbi":"lykn.adt.v2",
                "parameters":[{"binderId":0,"name":"T"},{"binderId":1,"name":"E"}],
                "producerProfile":{"id":"lykn.adt.producer","version":2,"capabilities":["outer-case-frozen"]},
                "cases":[{"name":"Wrap","fields":[{"name":"value","type":param(0)}]}]
            }],"callables":[],"exports":[{
                "name":"Box","ownerRef":{"moduleId":"pkg?two#part","declarationId":"Box"},
                "namespaceExport":"Box","ownerTokenExport":"boxToken","caseExports":{"Wrap":"boxWrap"}
            }]
        }));
        let graph = read(input).unwrap();
        let BoundaryExport::Owner(first) = graph.resolve_export("./direct", "Box").unwrap() else {
            panic!()
        };
        let BoundaryExport::Owner(second) =
            graph.resolve_export("./direct?two#part", "Box").unwrap()
        else {
            panic!()
        };
        assert_ne!(first.owner_ref, second.owner_ref);
        assert_ne!(
            Type::Owner(first.owner_ref.clone(), vec![]),
            Type::Owner(second.owner_ref.clone(), vec![])
        );
        let BoundaryExport::Owner(boundary) = graph.module_export("pkg?two#part", "Box").unwrap()
        else {
            panic!()
        };
        assert_eq!(boundary.owner_ref, second.owner_ref);
    }

    #[test]
    fn rejects_invalid_scopes_types_profiles_and_edges() {
        let mut variants = Vec::new();
        let mut bad = fixture();
        bad["modules"][2]["typeDefinitions"][0]["parameters"][1]["binderId"] = json!(0);
        variants.push(bad);
        let mut bad = fixture();
        bad["modules"][2]["typeDefinitions"][0]["parameters"][0]["binderId"] =
            json!(MAX_SAFE_INTEGER + 1);
        variants.push(bad);
        let mut bad = fixture();
        bad["modules"][2]["typeDefinitions"][0]["parameters"][0]["name"] = json!("string");
        variants.push(bad);
        let mut bad = fixture();
        bad["modules"][2]["typeDefinitions"][1]["cases"][0]["fields"][0]["type"] = param(1);
        variants.push(bad); // ID 1 exists in Box, not Metadata.
        let mut bad = fixture();
        bad["modules"][2]["typeDefinitions"][0]["cases"][0]["fields"][0]["type"] = builtin("void");
        variants.push(bad);
        let mut bad = fixture();
        bad["modules"][2]["typeDefinitions"][0]["cases"][0]["fields"][3]["type"] =
            application("pkg?one", "Box", vec![param(1), param(0)]);
        variants.push(bad);
        let mut bad = fixture();
        bad["modules"][2]["typeDefinitions"][0]["cases"][0]["fields"][1]["type"] =
            application("pkg?one", "Metadata", vec![]);
        variants.push(bad);
        let mut bad = fixture();
        bad["modules"][2]["typeDefinitions"][0]["producerProfile"]["capabilities"] =
            json!(["outer-case-frozen", "outer-case-frozen"]);
        variants.push(bad);
        let mut bad = fixture();
        bad["modules"][2]["typeDefinitions"][0]["runtimeAbi"] = json!("lykn.adt.v1");
        variants.push(bad);
        let mut bad = fixture();
        bad["modules"][1]["exports"][0]["ownerTokenExport"] = json!("__lykn_adt_v1_owner_Box");
        variants.push(bad);
        let mut bad = fixture();
        bad["modules"][1]["exports"][1]["valueExport"] = json!("\\u0052enamed");
        variants.push(bad);
        let mut bad = fixture();
        bad["modules"][1]["exports"][0]["ownerRef"]["declarationId"] = json!("Metadata");
        variants.push(bad);
        let mut bad = fixture();
        bad["modules"][1]["imports"] = json!([]);
        variants.push(bad);
        let mut bad = fixture();
        bad["modules"][0]["imports"][0]["targetModuleId"] = json!("missing");
        variants.push(bad);
        let mut bad = fixture();
        bad["modules"].as_array_mut().unwrap().push(json!({
            "moduleId":"orphan","imports":[],"typeDefinitions":[],"callables":[],"exports":[]}));
        variants.push(bad);
        let mut bad = fixture();
        bad["modules"][2]["typeDefinitions"][1]["cases"][0]["fields"][0]["type"] =
            application("pkg?one", "Box", vec![param(0), param(0)]);
        variants.push(bad); // mutual recursion through the private owner
        let mut bad = fixture();
        bad["modules"][2]["callables"][0]["signature"] = builtin("number");
        variants.push(bad);
        for (index, bad) in variants.into_iter().enumerate() {
            assert!(read(bad).is_err(), "variant {index}");
        }
    }

    #[test]
    fn binder_names_follow_source_and_emitted_identifier_rules() {
        for name in [
            "bad name", "T[", "T]", "T(", "T)", "T{", "T}", "T\"", "T'", "T;", "T,", "T`", "1name",
            "🐙", "T\nname",
        ] {
            for pointer in [
                "/modules/2/typeDefinitions/0/parameters/0/name",
                "/modules/2/callables/0/parameters/0/name",
            ] {
                let mut bad = fixture();
                *bad.pointer_mut(pointer).unwrap() = json!(name);
                assert!(read(bad).is_err(), "{pointer}: {name:?}");
            }
        }
        for name in ["T", "some-type", "ready?", "value!", "Δ", "$T", "_T"] {
            let mut valid = fixture();
            valid["modules"][2]["typeDefinitions"][0]["parameters"][0]["name"] = json!(name);
            valid["modules"][2]["callables"][0]["parameters"][0]["name"] = json!(name);
            assert!(read(valid).is_ok(), "{name:?}");
        }
    }

    #[test]
    fn abi_names_respect_exact_version_and_role() {
        for (pointer, name) in [
            (
                "/modules/1/exports/0/ownerTokenExport",
                "__lykn_adt_v9_owner_Box",
            ),
            (
                "/modules/1/exports/0/ownerTokenExport",
                "__lykn_adt_v02_owner_Box",
            ),
            (
                "/modules/1/exports/0/ownerTokenExport",
                "__lykn_adt_v2_case_Box_Wrap",
            ),
            (
                "/modules/1/exports/0/caseExports/Wrap",
                "__lykn_adt_v2_owner_Box",
            ),
            (
                "/modules/1/exports/0/caseExports/Wrap",
                "__lykn_adt_v9_case_Box_Wrap",
            ),
            (
                "/modules/1/exports/0/caseExports/Wrap",
                "__lykn_adt_v02_case_Box_Wrap",
            ),
            (
                "/modules/1/exports/0/ownerTokenExport",
                "__lykn_adt_v\\u0039_owner_Box",
            ),
        ] {
            let mut bad = fixture();
            *bad.pointer_mut(pointer).unwrap() = json!(name);
            assert!(read(bad).is_err(), "{pointer}: {name:?}");
        }
        for name in [
            "customToken",
            "__lykn_adt_v2_owner_Box",
            "__lykn_adt_vX_owner_Box",
        ] {
            let mut valid = fixture();
            valid["modules"][1]["exports"][0]["ownerTokenExport"] = json!(name);
            assert!(read(valid).is_ok(), "{name:?}");
        }
    }

    #[test]
    fn validated_v1_lifts_without_callable_or_parameter_evidence() {
        let v1 = json!({
            "schema":"lykn.type-interfaces","version":1,"runtimeAbi":"lykn.adt.v1","currentModuleId":"pkg",
            "modules":[{"moduleId":"pkg","imports":[],"typeDefinitions":[{
                "ownerRef":{"moduleId":"pkg","declarationId":"A"},"name":"A","visibility":"public",
                "cases":[{"name":"A","fields":[{"name":"next","type":{"kind":"adt","ownerRef":{"moduleId":"pkg","declarationId":"A"}}}]}]
            }],"exports":[{"name":"A","ownerRef":{"moduleId":"pkg","declarationId":"A"},
                "namespaceExport":"A","ownerTokenExport":"token","caseExports":{"A":"caseA"}}]}]
        });
        let graph = read(v1.clone()).unwrap();
        let key = owner("pkg", "A");
        let a = graph.owner(&key).unwrap();
        assert!(a.parameters.is_empty());
        assert_eq!(a.producer_profile, profile(1));
        assert!(graph.module("pkg").unwrap().callables.is_empty());
        assert_eq!(
            graph.instantiate_owner(&key, &[]).unwrap().cases[0].fields[0].1,
            Type::Owner(key, vec![])
        );
        let mut legacy_names = v1.clone();
        legacy_names["modules"][0]["exports"][0]["ownerTokenExport"] =
            json!("__lykn_adt_v2_case_A_A");
        assert!(read(legacy_names).is_ok());
        let mut bad = v1;
        bad["modules"][0]["typeDefinitions"][0]["cases"][0]["fields"][0]["type"] = builtin("void");
        assert!(read(bad).is_err());
    }
}
