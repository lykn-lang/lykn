//! In-process producer builds for a closed, self-contained source subset.
//! A wire description is useful for inspection, but cannot issue authority.

use std::{collections::BTreeSet, sync::Arc};

use serde_json::{Value, json};

use super::{AnalyzedUnit, BuiltinDtsType, InterfaceMode, ResolvedType, analyze_inner};
use crate::ast::surface::SurfaceForm;
use crate::classifier;
#[cfg(test)]
use crate::classifier::ClassifierOptions;
use crate::codegen::names::{
    emitted_identifier_key, emitted_text_identifier_key, to_js_identifier,
};
use crate::type_interfaces::versioned::InterfaceGraph;
use crate::{codegen, emitter, reader, resolver};

pub mod closure;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assertions {
    Checked,
    Stripped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Profile {
    /// Freeze every locally declared case.
    Default,
    Mutable,
    FrozenOuter {
        owner: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub module_id: String,
    pub assertions: Assertions,
    pub profile: Profile,
}

/// Each compiler context has a distinct, non-serializable issuer identity.
pub struct ProducerCompiler {
    issuer: Arc<()>,
}

impl Default for ProducerCompiler {
    fn default() -> Self {
        Self::new()
    }
}

/// Only a successful build can construct this result. Its contents are
/// inspectable through borrowed accessors and cannot be replaced by callers.
pub struct ProducerBuild {
    issuer: Arc<()>,
    source: String,
    options: Options,
    wire: String,
    javascript: String,
    declaration: String,
}

impl ProducerBuild {
    pub fn wire(&self) -> &str {
        &self.wire
    }
    pub fn javascript(&self) -> &str {
        &self.javascript
    }
    pub fn declaration(&self) -> &str {
        &self.declaration
    }
}

impl ProducerCompiler {
    pub fn new() -> Self {
        Self {
            issuer: Arc::new(()),
        }
    }

    pub fn build(&self, source: &str, options: &Options) -> Result<ProducerBuild, String> {
        // Only direct type declarations and explicit type exports are
        // supported. Check the authored forms before resolving any input.
        let parsed = reader::read(source).map_err(|e| e.to_string())?;
        for form in &parsed {
            let head = form
                .as_list()
                .and_then(|v| v.first())
                .and_then(|v| v.as_form_head());
            if !matches!(head, Some("type" | "exports")) {
                return Err("producer requires direct, macro-free type and exports forms".into());
            }
        }
        let resolved = resolver::resolve(&parsed);
        let forms = classifier::classify_producer(&resolved).map_err(|e| format!("{e:?}"))?;
        for form in &forms {
            if let SurfaceForm::Type { name, .. } = form
                && BuiltinDtsType::parse(name).is_some()
            {
                return Err(format!("producer type name {name:?} is a built-in type"));
            }
            match form {
                SurfaceForm::Type {
                    name,
                    parameters,
                    constructors,
                    ..
                } if source_name(name)
                    && parameters.iter().all(|p| source_name(&p.name))
                    && constructors.iter().all(|case| {
                        source_name(&case.name)
                            && case.fields.iter().all(|field| source_name(&field.name))
                    }) => {}
                SurfaceForm::Exports {
                    names, type_names, ..
                } if names.is_empty() && !type_names.is_empty() => {}
                _ => {
                    return Err("producer requires direct types and explicit type exports".into());
                }
            }
        }
        let frozen = match &options.profile {
            Profile::Default | Profile::Mutable => None,
            Profile::FrozenOuter { owner } => Some(owner.as_str()),
        };
        let unit = analyze_inner(
            forms,
            true,
            frozen,
            frozen.is_some(),
            if options.profile == Profile::Default {
                InterfaceMode::ProducerFrozen
            } else {
                InterfaceMode::Producer
            },
        )
        .map_err(|e| e.to_string())?;
        if let Some(owner) = frozen
            && !unit.is_public_frozen_outer_owner(owner)
        {
            return Err("frozen producer must select an explicitly exported owner".into());
        }
        let description = describe(&unit, options)?;
        let wire = description.to_string();
        InterfaceGraph::from_json(&wire).map_err(|e| e.to_string())?;
        let kernel = emitter::emit(&unit, options.assertions == Assertions::Stripped)
            .map_err(|e| e.to_string())?;
        check_emitted_exports(&description, &kernel)?;
        let javascript = codegen::emit_module_js(&kernel).map_err(|e| e.to_string())?;
        let (declaration, warnings) = emitter::dts::emit_dts_module(&unit, &options.module_id);
        if declaration.is_empty() || !warnings.is_empty() {
            return Err(format!("producer declaration unavailable: {warnings:?}"));
        }
        check_declaration_exports(&description, &declaration)?;
        Ok(ProducerBuild {
            issuer: self.issuer.clone(),
            source: source.into(),
            options: options.clone(),
            wire,
            javascript,
            declaration,
        })
    }

    /// Check every input and product against the successful build from this
    /// context. Rebuilding is required when that context is unavailable.
    pub(crate) fn verify(
        &self,
        build: &ProducerBuild,
        source: &str,
        options: &Options,
        wire: &str,
        javascript: &str,
        declaration: &str,
    ) -> Result<(), String> {
        if !Arc::ptr_eq(&self.issuer, &build.issuer) {
            return Err("foreign producer compiler; rebuild required".into());
        }
        if source != build.source
            || options != &build.options
            || wire != build.wire
            || javascript != build.javascript
            || declaration != build.declaration
        {
            return Err("producer inputs or products changed; rebuild required".into());
        }
        Ok(())
    }
}

// Keep the first producer subset aligned across the two compilers. Source
// spelling remains the declaration identity; emission performs its usual
// identifier conversion independently.
fn source_name(name: &str) -> bool {
    use icu_properties::{CodePointMapData, props::GeneralCategory};
    let categories = CodePointMapData::<GeneralCategory>::new();
    let letter = |c| {
        matches!(
            categories.get(c),
            GeneralCategory::UppercaseLetter
                | GeneralCategory::LowercaseLetter
                | GeneralCategory::TitlecaseLetter
                | GeneralCategory::ModifierLetter
                | GeneralCategory::OtherLetter
        )
    };
    let number = |c| {
        matches!(
            categories.get(c),
            GeneralCategory::DecimalNumber
                | GeneralCategory::LetterNumber
                | GeneralCategory::OtherNumber
        )
    };
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| matches!(c, '_' | '$') || letter(c))
        && chars.all(|c| matches!(c, '_' | '$' | '-') || letter(c) || number(c))
}

fn described_exports(description: &Value) -> Result<BTreeSet<String>, String> {
    let mut expected = BTreeSet::new();
    let exports = description["modules"][0]["exports"]
        .as_array()
        .ok_or("missing exports")?;
    for export in exports {
        for key in ["namespaceExport", "ownerTokenExport"] {
            let name = export[key].as_str().ok_or("missing ABI binding")?;
            if !expected.insert(emitted_text_identifier_key(name)) {
                return Err("duplicate described export".into());
            }
        }
        for name in export["caseExports"]
            .as_object()
            .ok_or("missing case exports")?
            .values()
        {
            if !expected.insert(emitted_text_identifier_key(
                name.as_str().ok_or("invalid case export")?,
            )) {
                return Err("duplicate described export".into());
            }
        }
    }
    Ok(expected)
}

// Check the actual emitter's export forms before accepting the description.
// These are kernel binding names, so apply the same spelling conversion as
// code generation. Comparing sets also rejects unexpected extra exports.
fn check_emitted_exports(
    description: &Value,
    kernel: &[crate::ast::sexpr::SExpr],
) -> Result<(), String> {
    use crate::ast::sexpr::SExpr;
    let expected = described_exports(description)?;
    let mut actual = BTreeSet::new();
    for form in kernel {
        let Some(parts) = form.as_list() else {
            continue;
        };
        if parts.first().and_then(SExpr::as_form_head) != Some("export") {
            continue;
        }
        let names = parts
            .get(1)
            .and_then(SExpr::as_list)
            .ok_or("unsupported emitted export")?;
        if parts.len() != 2 || names.first().and_then(SExpr::as_form_head) != Some("names") {
            return Err("unsupported emitted export".into());
        }
        for name in names.iter().skip(1) {
            let raw = name.as_atom().ok_or("unsupported emitted export binding")?;
            if !actual.insert(emitted_identifier_key(raw)) {
                return Err("duplicate emitted export".into());
            }
        }
    }
    if expected != actual {
        return Err(format!(
            "emitted exports differ from description: expected {expected:?}, got {actual:?}"
        ));
    }
    Ok(())
}

fn check_declaration_exports(description: &Value, declaration: &str) -> Result<(), String> {
    let expected = described_exports(description)?;
    let mut actual = BTreeSet::new();
    for line in declaration.lines() {
        if line == "export {};" {
            continue;
        }
        let Some(rest) = line.strip_prefix("export ") else {
            continue;
        };
        let rest = rest.strip_prefix("declare ").unwrap_or(rest);
        let name = rest
            .strip_prefix("const ")
            .or_else(|| rest.strip_prefix("function "))
            .or_else(|| rest.strip_prefix("type "))
            .ok_or_else(|| format!("unsupported declaration export: {line}"))?;
        let name = name
            .split([':', '(', '<', ' ', '='])
            .next()
            .ok_or("missing declaration name")?;
        actual.insert(emitted_text_identifier_key(name));
    }
    if expected != actual {
        return Err(format!(
            "declaration exports differ from description: expected {expected:?}, got {actual:?}"
        ));
    }
    Ok(())
}

fn describe(unit: &AnalyzedUnit, options: &Options) -> Result<Value, String> {
    let mut definitions = Vec::new();
    let mut exports = Vec::new();
    for ordinal in 0..unit.forms.len() {
        let Some(decl) = unit.declared_type_at(ordinal) else {
            continue;
        };
        let frozen = unit.frozen_outer_type_at(ordinal);
        let version = if frozen { 2 } else { 1 };
        let public = unit.public_local_type_at(ordinal);
        let reference = json!({"moduleId":options.module_id,"declarationId":decl.name});
        let owner = unit.local_types.owner_at(ordinal).ok_or("missing owner")?;
        let mut cases = Vec::new();
        let mut case_exports = serde_json::Map::new();
        for case in decl.constructors {
            let mut fields = Vec::new();
            for field in &case.fields {
                let ty = unit
                    .resolved_field_type(ordinal, &case.name, &field.name)
                    .ok_or("missing resolved producer field")?;
                let ty = describe_type(unit, options, &owner.declaration, ty)?;
                fields.push(json!({"name":field.name,"type":ty}));
            }
            cases.push(json!({"name":case.name,"fields":fields}));
            case_exports.insert(
                case.name.clone(),
                json!(format!(
                    "__lykn_adt_v{version}_case_{}_{}",
                    to_js_identifier(decl.name),
                    to_js_identifier(&case.name)
                )),
            );
        }
        definitions.push(json!({
            "ownerRef":reference,"name":decl.name,"visibility":if public {"public"} else {"private"},
            "runtimeAbi":format!("lykn.adt.v{version}"),
            "parameters":decl.parameters.iter().enumerate().map(|(slot, p)| json!({"binderId":slot,"name":p.name})).collect::<Vec<_>>(),
            "producerProfile":{"id":"lykn.adt.producer","version":version,
                "capabilities":[if frozen {"outer-case-frozen"} else {"mutable-payload"}]},
            "cases":cases
        }));
        if public {
            let name = to_js_identifier(decl.name);
            exports.push(json!({"name":decl.name,"ownerRef":reference,"namespaceExport":name,
                "ownerTokenExport":format!("__lykn_adt_v{version}_owner_{name}"),"caseExports":case_exports}));
        }
    }
    if exports.is_empty() {
        return Err("producer requires at least one explicit type export".into());
    }
    Ok(
        json!({"schema":"lykn.type-interfaces","version":2,"currentModuleId":options.module_id,
        "modules":[{"moduleId":options.module_id,"imports":[],"typeDefinitions":definitions,
            "callables":[],"exports":exports}]}),
    )
}

fn describe_type(
    unit: &AnalyzedUnit,
    options: &Options,
    scope: &super::DeclarationId,
    ty: &ResolvedType,
) -> Result<Value, String> {
    let owner_ref = |id: &super::DeclarationId| -> Result<Value, String> {
        let name = unit
            .resolved_owner_name(id)
            .ok_or("owner outside producer")?;
        Ok(json!({"moduleId":options.module_id,"declarationId":name}))
    };
    Ok(match ty {
        ResolvedType::Builtin(builtin) => {
            let keyword = match builtin {
                BuiltinDtsType::Number => "number",
                BuiltinDtsType::String => "string",
                BuiltinDtsType::Boolean => "boolean",
                BuiltinDtsType::Function => "function",
                BuiltinDtsType::Object => "object",
                BuiltinDtsType::Array => "array",
                BuiltinDtsType::Symbol => "symbol",
                BuiltinDtsType::Bigint => "bigint",
                BuiltinDtsType::Any => "any",
                BuiltinDtsType::Void => "void",
                BuiltinDtsType::Promise => "promise",
            };
            json!({"kind":"builtin","keyword":keyword})
        }
        ResolvedType::Parameter { owner, slot } => {
            if owner != scope {
                return Err("captured foreign type parameter".into());
            }
            json!({"kind":"param","binderId":slot})
        }
        ResolvedType::MonomorphicOwner(id) => {
            json!({"kind":"owner","ownerRef":owner_ref(id)?,"arguments":[]})
        }
        ResolvedType::Application { owner, arguments } => {
            let arguments = arguments
                .iter()
                .map(|arg| describe_type(unit, options, scope, arg))
                .collect::<Result<Vec<_>, _>>()?;
            json!({"kind":"owner","ownerRef":owner_ref(owner)?,"arguments":arguments})
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::type_interfaces::OwnerRef;

    const SOURCE: &str = "
        (type Metadata :constructors ((Info :object data)))
        (type Reading :constructors ((Stamped :Metadata meta) Missing))
        (type Partner :constructors ((Made :number count)))
        (exports (type Reading) (type Partner))
    ";

    fn options(profile: Profile, assertions: Assertions) -> Options {
        Options {
            module_id: "pkg/reading?one#part".into(),
            profile,
            assertions,
        }
    }

    #[test]
    fn default_freezes_every_local_owner() {
        let compiler = ProducerCompiler::new();
        for assertions in [Assertions::Checked, Assertions::Stripped] {
            let opts = options(Profile::Default, assertions);
            let build = compiler.build(SOURCE, &opts).unwrap();
            let graph = InterfaceGraph::from_json(build.wire()).unwrap();
            for name in ["Metadata", "Reading", "Partner"] {
                let owner = OwnerRef {
                    module_id: opts.module_id.clone(),
                    declaration_id: name.into(),
                };
                assert_eq!(graph.owner(&owner).unwrap().runtime_abi, "lykn.adt.v2");
            }
            assert!(build.declaration().contains("readonly [\"data\"]: object"));
            assert!(
                build
                    .declaration()
                    .contains("__lykn_adt_v2_case_Partner_Made")
            );
            assert!(build.javascript().contains("Object.freeze"));
            compiler
                .verify(
                    &build,
                    SOURCE,
                    &opts,
                    build.wire(),
                    build.javascript(),
                    build.declaration(),
                )
                .unwrap();
        }
    }

    #[test]
    fn builds_and_verifies_mixed_private_and_public_owners() {
        let compiler = ProducerCompiler::new();
        for profile in [
            Profile::Mutable,
            Profile::FrozenOuter {
                owner: "Reading".into(),
            },
        ] {
            for assertions in [Assertions::Checked, Assertions::Stripped] {
                let options = options(profile.clone(), assertions);
                let build = compiler.build(SOURCE, &options).unwrap();
                compiler
                    .verify(
                        &build,
                        SOURCE,
                        &options,
                        build.wire(),
                        build.javascript(),
                        build.declaration(),
                    )
                    .unwrap();
                let graph = InterfaceGraph::from_json(build.wire()).unwrap();
                let owner = |name: &str| OwnerRef {
                    module_id: options.module_id.clone(),
                    declaration_id: name.into(),
                };
                assert_eq!(
                    graph.owner(&owner("Metadata")).unwrap().visibility,
                    crate::type_interfaces::Visibility::Private
                );
                assert_eq!(
                    graph.owner(&owner("Partner")).unwrap().runtime_abi,
                    "lykn.adt.v1"
                );
                let abi = if matches!(profile, Profile::Mutable) {
                    "v1"
                } else {
                    "v2"
                };
                assert_eq!(
                    graph.owner(&owner("Reading")).unwrap().runtime_abi,
                    format!("lykn.adt.{abi}")
                );
                for product in [build.javascript(), build.declaration()] {
                    for name in [
                        format!("__lykn_adt_{abi}_owner_Reading"),
                        format!("__lykn_adt_{abi}_case_Reading_Stamped"),
                        format!("__lykn_adt_{abi}_case_Reading_Missing"),
                        "__lykn_adt_v1_case_Partner_Made".into(),
                    ] {
                        assert!(product.contains(&name), "{name} missing in {product}");
                    }
                }
                assert!(
                    build.declaration().contains("Metadata"),
                    "{}",
                    build.declaration()
                );
                assert!(build.declaration().contains(
                    "declare const __lykn_adt_v1_private_owner_Metadata: unique symbol;"
                ));
                assert!(
                    !build
                        .declaration()
                        .contains("export declare const __lykn_adt_v1_private_owner_Metadata")
                );
                assert!(
                    build.javascript().contains("Symbol.for"),
                    "{}",
                    build.javascript()
                );
                assert!(
                    build.javascript().contains("Object.freeze"),
                    "{}",
                    build.javascript()
                );
            }
        }
    }

    #[test]
    fn names_preserve_source_identity_and_validate_real_exports() {
        let source = "(type Δ-reading :constructors ((nice-case :string nice-field) (Empty))) (exports (type Δ-reading))";
        let compiler = ProducerCompiler::new();
        let opts = options(
            Profile::FrozenOuter {
                owner: "Δ-reading".into(),
            },
            Assertions::Checked,
        );
        let build = compiler.build(source, &opts).unwrap();
        let description: Value = serde_json::from_str(build.wire()).unwrap();
        assert_eq!(
            description["modules"][0]["typeDefinitions"][0]["ownerRef"]["declarationId"],
            "Δ-reading"
        );
        assert!(
            build
                .javascript()
                .contains("__lykn_adt_v2_case_ΔReading_niceCase")
        );
        assert!(
            build
                .declaration()
                .contains("__lykn_adt_v2_case_ΔReading_niceCase")
        );
        assert!(check_emitted_exports(&description, &[]).is_err());
        assert!(
            check_declaration_exports(&description, "export declare const ΔReading: unknown;")
                .is_err()
        );
    }

    #[test]
    fn generic_products_preserve_scoped_slots_and_private_closure() {
        let source = "
            (type (Receipt T) :constructors ((Issued :T value) Pending))
            (type (Pair L R) :constructors ((Both :L left :R right)))
            (type (Batch T)
              :constructors
              ((Pack (:Pair :string (:Receipt :T)) data :number count)
              (Next (:Batch :T) tail)
              (Hidden (:Tag :T) label)
               Empty))
            (type (Tag T) :constructors ((Label :T item)))
            (exports (type Receipt) (type Pair) (type Batch))
        ";
        let compiler = ProducerCompiler::new();
        for profile in [
            Profile::Mutable,
            Profile::FrozenOuter {
                owner: "Batch".into(),
            },
        ] {
            for mode in [Assertions::Checked, Assertions::Stripped] {
                let opts = options(profile.clone(), mode);
                let build = compiler.build(source, &opts).unwrap();
                let graph = InterfaceGraph::from_json(build.wire()).unwrap();
                let key = |name: &str| OwnerRef {
                    module_id: opts.module_id.clone(),
                    declaration_id: name.into(),
                };
                assert_eq!(
                    graph.owner(&key("Tag")).unwrap().visibility,
                    crate::type_interfaces::Visibility::Private
                );
                assert_eq!(graph.owner(&key("Pair")).unwrap().parameters[1].name, "R");
                assert_eq!(
                    graph.owner(&key("Batch")).unwrap().runtime_abi,
                    if matches!(profile, Profile::Mutable) {
                        "lykn.adt.v1"
                    } else {
                        "lykn.adt.v2"
                    }
                );
                assert!(
                    build
                        .declaration()
                        .contains("declare const __lykn_adt_v1_private_owner_Tag: unique symbol;")
                );
                assert!(
                    !build
                        .declaration()
                        .contains("export declare const __lykn_adt_v1_private_owner_Tag")
                );
                assert!(
                    build
                        .declaration()
                        .contains("export declare function __lykn_adt_v1_case_Receipt_Issued<")
                );
                assert!(
                    build
                        .declaration()
                        .contains("export declare const __lykn_adt_v1_case_Receipt_Pending:")
                );
                assert!(build.declaration().contains("export type Receipt<"));
                assert!(
                    build
                        .javascript()
                        .contains("__lykn_adt_v1_case_Receipt_Pending")
                );
                compiler
                    .verify(
                        &build,
                        source,
                        &opts,
                        build.wire(),
                        build.javascript(),
                        build.declaration(),
                    )
                    .unwrap();
            }
        }
    }

    #[test]
    fn generic_private_monomorphic_application_and_invalid_sources() {
        let compiler = ProducerCompiler::new();
        let opts = options(
            Profile::FrozenOuter {
                owner: "Invoice".into(),
            },
            Assertions::Checked,
        );
        let source = "(type (Receipt T) :constructors ((Issued :T value) Pending))
            (type Invoice :constructors ((Billed (:Receipt :number) paid)))
            (exports (type Invoice) (type Receipt))";
        let build = compiler.build(source, &opts).unwrap();
        assert!(
            build.declaration().contains("Receipt<number>"),
            "{}",
            build.declaration()
        );
        assert!(build.javascript().contains("Symbol.for"));
        for invalid in [
            "(type (Box T) :constructors ((Wrap (:Box :number) value))) (exports (type Box))",
            "(type (Pair A B) :constructors ((Wrap (:Pair :B :A) value))) (exports (type Pair))",
            "(type (Box T) :constructors ((Wrap :Free value))) (exports (type Box))",
            "(type (Box T) :constructors ((Wrap :T value))) (type (Other U) :constructors ((Wrap (:Box :U :U) value))) (exports (type Box))",
            "(type (Box T) :constructors ((Wrap :T value))) (export (type (Box T) :constructors ((Wrap :T value))))",
            "(type (Box T) :constructors ((Wrap :T value))) (exports Box)",
        ] {
            let mutable = options(Profile::Mutable, Assertions::Checked);
            assert!(compiler.build(invalid, &mutable).is_err(), "{invalid}");
        }
    }

    #[test]
    fn generic_typescript_and_runtime_products() {
        let source = "
            (type (Receipt T) :constructors ((Issued :T value) Pending))
            (type (Pair L R) :constructors ((Both :L left :R right)))
            (type (Batch T)
              :constructors
              ((Pack (:Pair :string (:Receipt :T)) data :number count)
              (Next (:Batch :T) tail)
              (Hidden (:Tag :T) label)
               Empty))
            (type (Tag T) :constructors ((Label :T item)))
            (exports (type Receipt) (type Pair) (type Batch))
        ";
        let compiler = ProducerCompiler::new();
        let opts = options(
            Profile::FrozenOuter {
                owner: "Batch".into(),
            },
            Assertions::Checked,
        );
        let build = compiler.build(source, &opts).unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("product.js"), build.javascript()).unwrap();
        std::fs::write(dir.path().join("product.d.ts"), build.declaration()).unwrap();
        std::fs::write(
            dir.path().join("types.ts"),
            r#"
            import { Receipt, Pair, Batch } from "./product.d.ts";
            // @ts-expect-error Private declarations cannot be imported.
            import type { Tag } from "./product.d.ts";
            const number: Receipt<number> = Receipt.Issued(1);
            const string: Receipt<string> = Receipt.Pending;
            const pair: Pair<string, Receipt<number>> = Pair.Both("x", number);
            const batch: Batch<number> = Batch.Pack(pair, 1);
            number.value = 2;
            // @ts-expect-error The payload is a number.
            number.value = "x";
            // @ts-expect-error Frozen outer fields are readonly.
            batch.count = 2;
            // @ts-expect-error Different ordered arguments are incompatible.
            const wrong: Pair<number, string> = pair;
            if (batch.tag === "Pack") {
              const count: number = batch.count;
              const receipt: Receipt<number> = batch.data.right;
            }
            void string;
        "#,
        )
        .unwrap();
        let check = std::process::Command::new("deno")
            .args([
                "check",
                "--no-config",
                "--cached-only",
                "--no-remote",
                "--no-npm",
                "types.ts",
            ])
            .current_dir(dir.path())
            .output()
            .expect("Deno must be available for declaration verification");
        assert!(
            check.status.success(),
            "{}",
            String::from_utf8_lossy(&check.stderr)
        );
        // Execution is an independent test after verification, never part
        // of issuing or checking a receipt.
        std::fs::write(
            dir.path().join("runtime.ts"),
            r#"
            import { Receipt, Pair, Batch } from "./product.js";
            function assert(ok: boolean) { if (!ok) throw new Error("assertion failed"); }
            const payload = Receipt.Issued(1);
            const pair = Pair.Both("x", payload);
            const batch = Batch.Pack(pair, 1);
            assert(Receipt.Pending === Receipt.Pending);
            assert(Object.isFrozen(batch));
            assert(!Reflect.set(batch, "count", 2));
            assert(Reflect.set(payload, "value", 2));
            assert(batch.data.right.value === 2);
            let rejected = false;
            try { Batch.Pack({}, 1); } catch { rejected = true; }
            assert(rejected);
            rejected = false;
            try { Batch.Pack(pair, "bad"); } catch { rejected = true; }
            assert(rejected);
        "#,
        )
        .unwrap();
        let run = std::process::Command::new("deno")
            .args([
                "run",
                "--no-config",
                "--cached-only",
                "--no-remote",
                "--no-npm",
                "runtime.ts",
            ])
            .current_dir(dir.path())
            .output()
            .expect("Deno must be available for runtime verification");
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
    }

    #[test]
    fn producer_rejects_builtin_owner_names() {
        let compiler = ProducerCompiler::new();
        let opts = options(Profile::Mutable, Assertions::Checked);
        for builtin in ["number", "string", "boolean", "object", "void", "any"] {
            for source in [
                format!(
                    "(type {builtin} :constructors ((Value))) (type Reading :constructors (Empty)) (exports (type Reading))"
                ),
                format!("(type {builtin} :constructors ((Value))) (exports (type {builtin}))"),
                format!(
                    "(type {builtin} :constructors ((Value))) (exports (type {builtin}) (type {builtin}))"
                ),
            ] {
                assert!(compiler.build(&source, &opts).is_err(), "{source}");
            }
        }
        assert!(
            compiler
                .build(
                    "(type numbered :constructors ((Value))) (exports (type numbered))",
                    &opts,
                )
                .is_ok()
        );
        assert!(
            compiler
                .build(
                    "(type numbered :constructors ((Value))) (exports (type numbered) (type numbered))",
                    &opts,
                )
                .is_err()
        );
        // This restriction belongs only to the producer route.
        let parsed = reader::read("(type number :constructors ((Value)))").unwrap();
        let resolved = resolver::resolve(&parsed);
        let forms = classifier::classify_with_options(
            &resolved,
            ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .unwrap();
        assert!(super::super::analyze_strict_source(forms).is_ok());
    }

    #[test]
    fn rejects_each_changed_input_or_product_and_foreign_issuer() {
        let compiler = ProducerCompiler::new();
        let options = options(Profile::Mutable, Assertions::Checked);
        let build = compiler.build(SOURCE, &options).unwrap();
        let verify = |source: &str, options: &Options, wire: &str, js: &str, dts: &str| {
            compiler.verify(&build, source, options, wire, js, dts)
        };
        assert!(
            verify(
                &format!("{SOURCE}\n"),
                &options,
                build.wire(),
                build.javascript(),
                build.declaration()
            )
            .is_err()
        );
        let mut changed = options.clone();
        changed.module_id = "pkg/reading?two#part".into();
        assert!(
            verify(
                SOURCE,
                &changed,
                build.wire(),
                build.javascript(),
                build.declaration()
            )
            .is_err()
        );
        changed = options.clone();
        changed.assertions = Assertions::Stripped;
        assert!(
            verify(
                SOURCE,
                &changed,
                build.wire(),
                build.javascript(),
                build.declaration()
            )
            .is_err()
        );
        changed = options.clone();
        changed.profile = Profile::FrozenOuter {
            owner: "Reading".into(),
        };
        assert!(
            verify(
                SOURCE,
                &changed,
                build.wire(),
                build.javascript(),
                build.declaration()
            )
            .is_err()
        );
        assert!(
            verify(
                SOURCE,
                &options,
                &format!("{} ", build.wire()),
                build.javascript(),
                build.declaration()
            )
            .is_err()
        );
        assert!(
            verify(
                SOURCE,
                &options,
                build.wire(),
                &format!("{}/* effect */", build.javascript()),
                build.declaration()
            )
            .is_err()
        );
        assert!(
            verify(
                SOURCE,
                &options,
                build.wire(),
                build.javascript(),
                &format!("{} ", build.declaration())
            )
            .is_err()
        );
        assert!(
            ProducerCompiler::new()
                .verify(
                    &build,
                    SOURCE,
                    &options,
                    build.wire(),
                    build.javascript(),
                    build.declaration()
                )
                .is_err()
        );
        let rebuilt = compiler.build(SOURCE, &options).unwrap();
        assert_eq!(build.wire(), rebuilt.wire());
        assert_eq!(build.javascript(), rebuilt.javascript());
        assert_eq!(build.declaration(), rebuilt.declaration());
    }

    #[test]
    fn rejects_unrepresented_source_before_expansion() {
        let compiler = ProducerCompiler::new();
        let opts = options(Profile::Mutable, Assertions::Checked);
        for extra in [
            "(import \"./effect.js\")",
            "(import-macros \"./effect.js\")",
            "(macro evil (x) x)",
            "(js:console:log \"effect\")",
            "(bind x (effect))",
            "(type (Box T) :constructors ((Wrap :Missing value)))",
            "(exports Reading)",
        ] {
            assert!(
                compiler
                    .build(&format!("{SOURCE}\n{extra}"), &opts)
                    .is_err(),
                "{extra}"
            );
        }
        let missing = options(
            Profile::FrozenOuter {
                owner: "Missing".into(),
            },
            Assertions::Checked,
        );
        assert!(compiler.build(SOURCE, &missing).is_err());
        let private = options(
            Profile::FrozenOuter {
                owner: "Metadata".into(),
            },
            Assertions::Checked,
        );
        assert!(compiler.build(SOURCE, &private).is_err());
    }
}
