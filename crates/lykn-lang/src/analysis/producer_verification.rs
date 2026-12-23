//! In-process producer builds for a closed, self-contained source subset.
//! A wire description is useful for inspection, but cannot issue authority.

use std::{collections::BTreeSet, sync::Arc};

use serde_json::{Value, json};

use super::{AnalyzedUnit, BuiltinDtsType, FieldLocator, InterfaceMode, analyze_inner};
use crate::ast::surface::SurfaceForm;
use crate::classifier::{self, ClassifierOptions};
use crate::codegen::names::{
    emitted_identifier_key, emitted_text_identifier_key, to_js_identifier,
};
use crate::type_interfaces::versioned::InterfaceGraph;
use crate::{codegen, emitter, reader, resolver};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Assertions {
    Checked,
    Stripped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Profile {
    Mutable,
    FrozenOuter { owner: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Options {
    pub module_id: String,
    pub assertions: Assertions,
    pub profile: Profile,
}

/// Each compiler context has a distinct, non-serializable issuer identity.
pub(crate) struct ProducerCompiler {
    issuer: Arc<()>,
}

/// Only a successful build can construct this result. Its contents are
/// inspectable through borrowed accessors and cannot be replaced by callers.
pub(crate) struct ProducerBuild {
    issuer: Arc<()>,
    source: String,
    options: Options,
    wire: String,
    javascript: String,
    declaration: String,
}

impl ProducerBuild {
    pub(crate) fn wire(&self) -> &str {
        &self.wire
    }
    pub(crate) fn javascript(&self) -> &str {
        &self.javascript
    }
    pub(crate) fn declaration(&self) -> &str {
        &self.declaration
    }
}

impl ProducerCompiler {
    pub(crate) fn new() -> Self {
        Self {
            issuer: Arc::new(()),
        }
    }

    pub(crate) fn build(&self, source: &str, options: &Options) -> Result<ProducerBuild, String> {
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
        let forms = classifier::classify_with_options(
            &resolved,
            ClassifierOptions {
                strict: true,
                kernel_only: false,
            },
        )
        .map_err(|e| format!("{e:?}"))?;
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
                } if parameters.is_empty()
                    && source_name(name)
                    && constructors.iter().all(|case| {
                        source_name(&case.name)
                            && case.fields.iter().all(|field| source_name(&field.name))
                            && case
                                .field_types
                                .iter()
                                .all(|ty| !ty.is_application && ty.arguments.is_empty())
                    }) => {}
                SurfaceForm::Exports {
                    names, type_names, ..
                } if names.is_empty() && !type_names.is_empty() => {}
                _ => {
                    return Err(
                        "producer requires monomorphic direct types and explicit type exports"
                            .into(),
                    );
                }
            }
        }
        let frozen = match &options.profile {
            Profile::Mutable => None,
            Profile::FrozenOuter { owner } => Some(owner.as_str()),
        };
        let unit = analyze_inner(
            forms,
            true,
            frozen,
            frozen.is_some(),
            InterfaceMode::Producer,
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
    let mut owners = Vec::new();
    for ordinal in 0..unit.forms.len() {
        if let Some(decl) = unit.declared_type_at(ordinal) {
            let owner = unit
                .local_types
                .owner_at(ordinal)
                .ok_or("missing local owner")?;
            owners.push((owner, decl.name.to_owned()));
        }
    }
    for ordinal in 0..unit.forms.len() {
        let Some(decl) = unit.declared_type_at(ordinal) else {
            continue;
        };
        let frozen = unit.frozen_outer_type_at(ordinal);
        let version = if frozen { 2 } else { 1 };
        let public = unit.public_local_type_at(ordinal);
        let reference = json!({"moduleId":options.module_id,"declarationId":decl.name});
        let mut cases = Vec::new();
        let mut case_exports = serde_json::Map::new();
        for (case_index, case) in decl.constructors.iter().enumerate() {
            let mut fields = Vec::new();
            for (field_index, field) in case.fields.iter().enumerate() {
                let keyword = &field.type_ann.name;
                let ty = if BuiltinDtsType::parse(keyword).is_some() {
                    json!({"kind":"builtin","keyword":keyword})
                } else {
                    let owner = unit
                        .lexical_owners
                        .field_owner(FieldLocator {
                            source_ordinal: ordinal,
                            constructor_index: case_index,
                            field_index,
                        })
                        .ok_or_else(|| format!("unresolved source field type {keyword:?}"))?;
                    let (_, name) = owners
                        .iter()
                        .find(|(candidate, _)| candidate == owner)
                        .ok_or("field owner is outside this producer")?;
                    json!({"kind":"owner","ownerRef":{"moduleId":options.module_id,"declarationId":name},"arguments":[]})
                };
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
            "runtimeAbi":format!("lykn.adt.v{version}"),"parameters":[],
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::type_interfaces::OwnerRef;

    const SOURCE: &str = "
        (type Metadata (Info :object data))
        (type Reading (Stamped :Metadata meta) Missing)
        (type Partner (Made :number count))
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
        let source =
            "(type Δ-reading (nice-case :string nice-field) (Empty)) (exports (type Δ-reading))";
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
    fn producer_rejects_builtin_owner_names() {
        let compiler = ProducerCompiler::new();
        let opts = options(Profile::Mutable, Assertions::Checked);
        for builtin in ["number", "string", "boolean", "object", "void", "any"] {
            for source in [
                format!("(type {builtin} (Value)) (type Reading Empty) (exports (type Reading))"),
                format!("(type {builtin} (Value)) (exports (type {builtin}))"),
                format!("(type {builtin} (Value)) (exports (type {builtin}) (type {builtin}))"),
            ] {
                assert!(compiler.build(&source, &opts).is_err(), "{source}");
            }
        }
        assert!(
            compiler
                .build("(type numbered (Value)) (exports (type numbered))", &opts,)
                .is_ok()
        );
        assert!(
            compiler
                .build(
                    "(type numbered (Value)) (exports (type numbered) (type numbered))",
                    &opts,
                )
                .is_err()
        );
        // This restriction belongs only to the producer route.
        let parsed = reader::read("(type number (Value))").unwrap();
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
            "(type (Box T) (Wrap :T value))",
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
