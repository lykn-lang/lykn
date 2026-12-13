//! Local plugin installation from statically admitted Lykn workspaces.

use super::{CommandName, Discovery};
use indexmap::IndexMap;
use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeSet;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub(super) enum OrderedJson {
    Null,
    Bool(bool),
    String(String),
    Signed(i64),
    Unsigned(u64),
    Array(Vec<OrderedJson>),
    Object(IndexMap<String, OrderedJson>),
}

impl<'de> Deserialize<'de> for OrderedJson {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OrderedVisitor;

        impl<'de> Visitor<'de> for OrderedVisitor {
            type Value = OrderedJson;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON value containing only exact 64-bit integers")
            }

            fn visit_unit<E>(self) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(OrderedJson::Null)
            }

            fn visit_none<E>(self) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(OrderedJson::Null)
            }

            fn visit_bool<E>(self, value: bool) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(OrderedJson::Bool(value))
            }

            fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(OrderedJson::Signed(value))
            }

            fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(OrderedJson::Unsigned(value))
            }

            fn visit_f64<E>(self, _value: f64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Err(E::custom(
                    "unsupported numeric value for safe plugin installation; only exact signed/unsigned 64-bit integers are supported",
                ))
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(OrderedJson::String(value.to_owned()))
            }

            fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(OrderedJson::String(value))
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let mut values = Vec::new();
                while let Some(value) = seq.next_element()? {
                    values.push(value);
                }
                Ok(OrderedJson::Array(values))
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut values = IndexMap::new();
                while let Some((key, value)) = map.next_entry::<String, OrderedJson>()? {
                    if values.insert(key.clone(), value).is_some() {
                        return Err(serde::de::Error::custom(format!(
                            "duplicate JSON object key {key:?}"
                        )));
                    }
                }
                Ok(OrderedJson::Object(values))
            }
        }

        deserializer.deserialize_any(OrderedVisitor)
    }
}

impl OrderedJson {
    pub(super) fn as_object(&self) -> Option<&IndexMap<String, OrderedJson>> {
        match self {
            Self::Object(object) => Some(object),
            _ => None,
        }
    }

    pub(super) fn as_object_mut(&mut self) -> Option<&mut IndexMap<String, OrderedJson>> {
        match self {
            Self::Object(object) => Some(object),
            _ => None,
        }
    }

    pub(super) fn as_array(&self) -> Option<&[OrderedJson]> {
        match self {
            Self::Array(values) => Some(values),
            _ => None,
        }
    }

    pub(super) fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub(super) fn get(&self, key: &str) -> Option<&OrderedJson> {
        self.as_object()?.get(key)
    }

    pub(super) fn parse(bytes: &[u8]) -> Result<Self, String> {
        let mut deserializer = serde_json::Deserializer::from_slice(bytes);
        let value = Self::deserialize(&mut deserializer).map_err(|error| error.to_string())?;
        deserializer.end().map_err(|error| error.to_string())?;
        Ok(value)
    }

    pub(super) fn pretty_bytes(&self) -> Result<Vec<u8>, String> {
        let mut bytes = serde_json::to_vec_pretty(self).map_err(|error| error.to_string())?;
        bytes.push(b'\n');
        Ok(bytes)
    }
}

#[derive(Debug)]
pub(super) struct ManifestSnapshot {
    pub(super) path: PathBuf,
    pub(super) original: Vec<u8>,
    pub(super) parsed: OrderedJson,
}

struct AddFailure {
    exit_code: i32,
    message: String,
}

impl AddFailure {
    fn usage(message: impl Into<String>) -> Self {
        Self {
            exit_code: 2,
            message: message.into(),
        }
    }

    fn io(message: impl Into<String>) -> Self {
        Self {
            exit_code: 1,
            message: message.into(),
        }
    }
}

#[derive(Debug)]
pub(super) struct InstallationPlan {
    pub(super) entrypoint: String,
    pub(super) name: CommandName,
    pub(super) summary: String,
    pub(super) declaration_name: Option<String>,
    pub(super) requested_capabilities: Vec<(String, String)>,
    pub(super) provided_grants: Vec<(String, String)>,
    pub(super) missing_grants: Vec<(String, String)>,
    pub(super) capability_runtime_args: Vec<String>,
}

/// Resolve one static profile and exact consent tokens before any package
/// preparation or manifest activation.
pub(super) fn plan_installation(
    package_basename: &str,
    entrypoints: &BTreeSet<String>,
    commands: Option<&[lykn_cli::config::PluginCommandMetadata]>,
    command_selector: Option<&str>,
    entrypoint_selector: Option<&str>,
    name_selector: Option<&str>,
    grants: &[String],
) -> Result<InstallationPlan, String> {
    let declared = commands.unwrap_or_default();
    let selected = if let Some(selector) = command_selector {
        let command = declared
            .iter()
            .find(|command| command.name == selector)
            .ok_or_else(|| {
                if declared.is_empty() {
                    format!("--command {selector:?} is unavailable because the provider advertises no command declarations")
                } else {
                    let available = declared
                        .iter()
                        .map(|command| command.name.as_str())
                        .collect::<BTreeSet<_>>()
                        .into_iter()
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("provider has no command declaration {selector:?}; available commands: {available}")
                }
            })?;
        if entrypoint_selector.is_some_and(|entrypoint| entrypoint != command.entrypoint) {
            return Err(format!(
                "--entrypoint {:?} conflicts with command {:?} entrypoint {:?}",
                entrypoint_selector.unwrap_or_default(),
                selector,
                command.entrypoint
            ));
        }
        Some(command)
    } else if let Some(entrypoint) = entrypoint_selector {
        let matches = declared
            .iter()
            .filter(|command| command.entrypoint == entrypoint)
            .collect::<Vec<_>>();
        match matches.as_slice() {
            [command] => Some(*command),
            [] => None,
            _ => {
                let names = matches
                    .iter()
                    .map(|command| command.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                return Err(format!(
                    "entrypoint {entrypoint:?} matches multiple command declarations; select one with --command: {names}"
                ));
            }
        }
    } else {
        match declared {
            [command] => Some(command),
            [] => None,
            _ => {
                let names = declared
                    .iter()
                    .map(|command| command.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                return Err(format!(
                    "provider advertises multiple command declarations; select one with --command: {names}"
                ));
            }
        }
    };

    let entrypoint = selected
        .map(|command| command.entrypoint.clone())
        .or_else(|| entrypoint_selector.map(str::to_owned))
        .or_else(|| {
            (entrypoints.len() == 1)
                .then(|| entrypoints.iter().next().cloned())
                .flatten()
        })
        .ok_or_else(|| {
            let available = entrypoints.iter().cloned().collect::<Vec<_>>().join(", ");
            format!(
                "package advertises multiple plugin entrypoints; select one with --entrypoint: {available}"
            )
        })?;
    if !entrypoints.contains(&entrypoint) {
        return Err(format!(
            "package does not advertise executable entrypoint {entrypoint:?}"
        ));
    }

    let suggested_name = selected
        .map(|command| command.name.as_str())
        .unwrap_or(package_basename);
    let installed_name = name_selector.unwrap_or(suggested_name);
    let name = CommandName::parse(installed_name)
        .map_err(|why| format!("invalid command name {installed_name:?}: {why}"))?;
    let summary = selected
        .and_then(|command| command.summary.clone())
        .unwrap_or_else(|| format!("Run {} plugin", name.0));

    let requested_capabilities = selected
        .map(|command| {
            command
                .capabilities
                .iter()
                .map(|capability| capability.normalized_key())
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    let requested_set = requested_capabilities
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let mut provided = BTreeSet::new();
    for grant in grants {
        let (category, resource) = grant
            .split_once('=')
            .ok_or_else(|| format!("grant {grant:?} must use CATEGORY=RESOURCE syntax"))?;
        let key = lykn_cli::config::normalize_plugin_grant(category, resource)?;
        if !requested_set.contains(&key) {
            return Err(format!(
                "grant {grant:?} is not requested by the selected command declaration"
            ));
        }
        if !provided.insert(key.clone()) {
            return Err(format!("duplicate grant token {grant:?}"));
        }
    }
    let provided_grants = provided.iter().cloned().collect::<Vec<_>>();
    let missing_grants = requested_set
        .difference(&provided)
        .cloned()
        .collect::<Vec<_>>();
    let capability_runtime_args = provided_grants
        .iter()
        .map(|(category, resource)| {
            let flag = match category.as_str() {
                "read" => "--allow-read",
                "write" => "--allow-write",
                "env" => "--allow-env",
                "net" => "--allow-net",
                _ => unreachable!(),
            };
            format!("{flag}={resource}")
        })
        .collect();

    Ok(InstallationPlan {
        entrypoint,
        name,
        summary,
        declaration_name: selected.map(|command| command.name.clone()),
        requested_capabilities,
        provided_grants,
        missing_grants,
        capability_runtime_args,
    })
}

pub(crate) struct AddOptions<'a> {
    pub(crate) source: &'a Path,
    pub(crate) package_selector: Option<&'a str>,
    pub(crate) entrypoint_selector: Option<&'a str>,
    pub(crate) command_selector: Option<&'a str>,
    pub(crate) name_selector: Option<&'a str>,
    pub(crate) dry_run: bool,
    pub(crate) explicit_runtime_args: &'a [String],
    pub(crate) grants: &'a [String],
    pub(crate) dependency_selector: Option<&'a str>,
    pub(crate) offline: bool,
}

pub(crate) fn add(
    discovery: &Discovery,
    caller_cwd: &Path,
    reserved: &BTreeSet<String>,
    options: AddOptions<'_>,
) -> i32 {
    match add_inner(discovery, caller_cwd, reserved, options) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("error: {}", error.message);
            error.exit_code
        }
    }
}

fn add_inner(
    discovery: &Discovery,
    caller_cwd: &Path,
    reserved: &BTreeSet<String>,
    options: AddOptions<'_>,
) -> Result<(), AddFailure> {
    let AddOptions {
        source,
        package_selector,
        entrypoint_selector,
        command_selector,
        name_selector,
        dry_run,
        explicit_runtime_args,
        grants,
        dependency_selector,
        offline,
    } = options;
    let consumer_root = discovery
        .root
        .as_deref()
        .ok_or_else(|| {
            AddFailure::usage(
                "plugin add must run inside a consumer project containing project.json",
            )
        })?
        .canonicalize()
        .map_err(|error| {
            AddFailure::io(format!("cannot resolve consumer project root: {error}"))
        })?;
    let source_text = source.to_str().ok_or_else(|| {
        AddFailure::usage("provider project path must be valid UTF-8 to store in project.json")
    })?;
    if source_text.starts_with("jsr:") || source_text.starts_with("npm:") {
        if !source_text.starts_with("jsr:") {
            return Err(AddFailure::usage(
                "registry plugin add accepts exact jsr: package pins; npm: is unsupported",
            ));
        }
        if package_selector.is_some() {
            return Err(AddFailure::usage(
                "--package is local-source-only; use --dependency to select a JSR imports key",
            ));
        }
        return super::package::add_registry(
            discovery,
            reserved,
            super::package::RegistryAddRequest {
                specifier: source_text,
                entrypoint_selector,
                command_selector,
                name_selector,
                dependency_selector,
                dry_run,
                explicit_runtime_args,
                grants,
                offline,
            },
        )
        .map_err(|message| {
            if super::package::is_registry_infrastructure_error(&message) {
                AddFailure::io(message)
            } else {
                AddFailure::usage(message)
            }
        });
    }
    if dependency_selector.is_some() || offline {
        return Err(AddFailure::usage(
            "--dependency and --offline are available only when adding a JSR package plugin",
        ));
    }
    if source_text.starts_with("npm:") {
        return Err(AddFailure::usage(
            "registry plugin sources are not supported by this local onboarding command",
        ));
    }
    let source_path = if source.is_absolute() {
        source.to_path_buf()
    } else {
        caller_cwd.join(source)
    };
    let provider_root = source_path.canonicalize().map_err(|error| {
        AddFailure::usage(format!(
            "cannot resolve provider project {}: {error}",
            source.display()
        ))
    })?;
    if !provider_root.is_dir() {
        return Err(AddFailure::usage(format!(
            "provider source {} is not a project directory",
            provider_root.display()
        )));
    }
    if provider_root == consumer_root {
        return Err(AddFailure::usage(
            "provider project must be separate from the consumer",
        ));
    }
    let provider_manifest = provider_root.join("project.json");
    read_regular_source(&provider_manifest, "provider project.json").map_err(AddFailure::usage)?;
    let provider_config = lykn_cli::config::read_project_config(&provider_manifest)
        .map_err(|error| AddFailure::usage(format!("invalid provider project.json: {error}")))?;
    let candidates = lykn_cli::dist::plugin_source_candidates(&provider_root, &provider_config)
        .map_err(|error| {
            AddFailure::usage(format!("provider is not statically admissible: {error}"))
        })?;
    if candidates.is_empty() {
        return Err(AddFailure::usage(
            "provider workspace has no eligible v1 Lykn plugin package",
        ));
    }
    let candidate = select_package(&candidates, package_selector)?;
    let advertised_entrypoints = candidate
        .entrypoints
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let installation_plan = plan_installation(
        candidate.package.rsplit('/').next().unwrap_or(""),
        &advertised_entrypoints,
        candidate.plugin.commands.as_deref(),
        command_selector,
        entrypoint_selector,
        name_selector,
        grants,
    )
    .map_err(AddFailure::usage)?;
    let entrypoint = installation_plan.entrypoint.as_str();
    let installation = lykn_cli::dist::plugin_source_installation(
        &provider_root,
        &provider_config,
        &candidate.package,
        entrypoint,
    )
    .map_err(|error| {
        AddFailure::usage(format!(
            "provider export is not statically admissible: {error}"
        ))
    })?;
    let name_text = installation_plan.name.0.as_str();
    if reserved.contains(name_text) {
        return Err(AddFailure::usage(format!(
            "command name {name_text:?} is reserved by a core command or alias"
        )));
    }

    let snapshot = read_manifest_snapshot(&consumer_root.join("project.json"))?;
    if discovery.project_source.as_deref() != Some(snapshot.original.as_slice()) {
        return Err(AddFailure::usage(
            "consumer project.json changed after plugin discovery; retry plugin add",
        ));
    }
    if discovery.has_diagnostics() {
        discovery.print_diagnostics();
        return Err(AddFailure::usage(
            "consumer has invalid plugin registrations; resolve the diagnostics above before adding a command",
        ));
    }
    validate_manifest_schema(&snapshot.parsed)?;
    if discovery.is_disabled(name_text) {
        return Err(AddFailure::usage(format!(
            "command name {name_text:?} is already claimed by a disabled registration"
        )));
    }
    let provider_registration_path =
        relative_path(&consumer_root, &provider_root).ok_or_else(|| {
            AddFailure::usage("provider path cannot be represented relative to this consumer")
        })?;
    let provider_registration_path = provider_registration_path.to_str().ok_or_else(|| {
        AddFailure::usage("provider path is not valid UTF-8 and cannot be stored in project.json")
    })?;
    let grants = default_runtime_args(
        &consumer_root,
        &provider_root,
        &candidate.short_name,
        &installation.assets,
    )?;
    let consented =
        validate_explicit_runtime_args(&installation_plan.capability_runtime_args, &consumer_root)?;
    let explicit = validate_explicit_runtime_args(explicit_runtime_args, &consumer_root)?;
    let runtime_args = merge_runtime_args(merge_runtime_args(grants.clone(), consented), explicit);
    if !installation_plan.missing_grants.is_empty() {
        print_registry_missing_consent(&installation_plan, &grants, explicit_runtime_args);
        return Err(AddFailure::usage(format!(
            "missing explicit declaration consent: {}",
            format_registry_grants(&installation_plan.missing_grants)
        )));
    }
    let registration = registration_node(
        &installation_plan.name,
        provider_registration_path,
        &candidate.package,
        entrypoint,
        &installation_plan.summary,
        &runtime_args,
    );
    let mut proposed = snapshot.parsed.clone();
    let existing = install_registration(&mut proposed, &registration)?;
    if existing {
        print_plan(
            &snapshot,
            &proposed,
            candidate,
            &installation_plan,
            &runtime_args,
            dry_run,
        )?;
        println!(
            "plugin command {name_text:?} is already configured identically; project.json is unchanged"
        );
        return Ok(());
    }
    let proposed_bytes = proposed.pretty_bytes().map_err(|error| {
        AddFailure::usage(format!("cannot serialize planned project.json: {error}"))
    })?;
    print_plan(
        &snapshot,
        &proposed,
        candidate,
        &installation_plan,
        &runtime_args,
        dry_run,
    )?;
    if dry_run {
        return Ok(());
    }
    commit_manifest(&snapshot, &proposed_bytes).map_err(AddFailure::io)?;
    println!(
        "Added local plugin command {name_text:?}. Build the provider with `lykn build` before invoking it."
    );
    Ok(())
}

fn select_package<'a>(
    candidates: &'a [lykn_cli::dist::PluginSourceCandidate],
    selector: Option<&str>,
) -> Result<&'a lykn_cli::dist::PluginSourceCandidate, AddFailure> {
    if let Some(selector) = selector {
        return candidates
            .iter()
            .find(|candidate| candidate.package == selector)
            .ok_or_else(|| {
                let available = candidates
                    .iter()
                    .map(|item| item.package.as_str())
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect::<Vec<_>>()
                    .join(", ");
                AddFailure::usage(format!(
                    "provider has no eligible package {selector:?}; available packages: {available}"
                ))
            });
    }
    if candidates.len() == 1 {
        return Ok(&candidates[0]);
    }
    let available = candidates
        .iter()
        .map(|item| item.package.as_str())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>()
        .join(", ");
    Err(AddFailure::usage(format!(
        "provider has multiple eligible packages; select one with --package: {available}"
    )))
}

fn read_manifest_snapshot(path: &Path) -> Result<ManifestSnapshot, AddFailure> {
    let original = regular_file_bytes(path, "consumer project.json").map_err(AddFailure::usage)?;
    let parsed = OrderedJson::parse(&original).map_err(|error| {
        AddFailure::usage(format!("cannot safely edit {}: {error}", path.display()))
    })?;
    Ok(ManifestSnapshot {
        path: path.to_path_buf(),
        original,
        parsed,
    })
}

pub(super) fn registry_manifest_snapshot(
    discovery: &Discovery,
    root: &Path,
) -> Result<ManifestSnapshot, String> {
    let snapshot =
        read_manifest_snapshot(&root.join("project.json")).map_err(|failure| failure.message)?;
    if discovery.project_source.as_deref() != Some(snapshot.original.as_slice()) {
        return Err(
            "consumer project.json changed after plugin discovery; retry plugin add".into(),
        );
    }
    if discovery.has_diagnostics() {
        return Err("consumer has invalid plugin registrations; resolve the diagnostics above before adding a command".into());
    }
    validate_manifest_schema(&snapshot.parsed).map_err(|failure| failure.message)?;
    Ok(snapshot)
}

pub(super) fn package_registration_node(
    name: &CommandName,
    dependency: &str,
    entrypoint: &str,
    summary: &str,
    runtime_args: &[String],
) -> OrderedJson {
    let mut provider = IndexMap::new();
    provider.insert("kind".to_owned(), OrderedJson::String("package".to_owned()));
    provider.insert(
        "dependency".to_owned(),
        OrderedJson::String(dependency.to_owned()),
    );
    provider.insert(
        "entrypoint".to_owned(),
        OrderedJson::String(entrypoint.to_owned()),
    );
    provider.insert(
        "runtimeArgs".to_owned(),
        OrderedJson::Array(
            runtime_args
                .iter()
                .cloned()
                .map(OrderedJson::String)
                .collect(),
        ),
    );
    let mut registration = IndexMap::new();
    registration.insert("name".to_owned(), OrderedJson::String(name.0.clone()));
    registration.insert(
        "summary".to_owned(),
        OrderedJson::String(summary.to_owned()),
    );
    registration.insert("provider".to_owned(), OrderedJson::Object(provider));
    OrderedJson::Object(registration)
}

pub(super) fn install_registry_import(
    manifest: &mut OrderedJson,
    dependency: &str,
    specifier: &str,
) -> Result<(), String> {
    let root = manifest
        .as_object_mut()
        .ok_or_else(|| "consumer project.json root must be an object".to_owned())?;
    if !root.contains_key("imports") {
        root.insert("imports".to_owned(), OrderedJson::Object(IndexMap::new()));
    }
    let imports = root
        .get_mut("imports")
        .and_then(OrderedJson::as_object_mut)
        .ok_or_else(|| "consumer project.json imports must be an object".to_owned())?;
    match imports.get(dependency) {
        Some(OrderedJson::String(existing)) if existing == specifier => Ok(()),
        Some(_) => Err(format!(
            "consumer import key {dependency:?} already selects another value"
        )),
        None => {
            imports.insert(
                dependency.to_owned(),
                OrderedJson::String(specifier.to_owned()),
            );
            Ok(())
        }
    }
}

pub(super) fn install_registry_registration(
    manifest: &mut OrderedJson,
    registration: &OrderedJson,
) -> Result<bool, String> {
    install_registration(manifest, registration).map_err(|failure| failure.message)
}

pub(super) fn validate_explicit_runtime_args_for_registry(
    args: &[String],
    consumer_root: &Path,
) -> Result<Vec<String>, String> {
    validate_explicit_runtime_args(args, consumer_root).map_err(|failure| failure.message)
}

fn regular_file_bytes(path: &Path, label: &str) -> Result<Vec<u8>, String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("cannot inspect {label} {}: {error}", path.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!(
            "{label} {} must be a regular non-symlink file",
            path.display()
        ));
    }
    if metadata.permissions().readonly() {
        return Err(format!("{label} {} is read-only", path.display()));
    }
    fs::read(path).map_err(|error| format!("cannot read {label} {}: {error}", path.display()))
}

fn read_regular_source(path: &Path, label: &str) -> Result<Vec<u8>, String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("cannot inspect {label} {}: {error}", path.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!(
            "{label} {} must be a regular non-symlink file",
            path.display()
        ));
    }
    fs::read(path).map_err(|error| format!("cannot read {label} {}: {error}", path.display()))
}

fn validate_manifest_schema(manifest: &OrderedJson) -> Result<(), AddFailure> {
    let root = manifest
        .as_object()
        .ok_or_else(|| AddFailure::usage("consumer project.json root must be an object"))?;
    if let Some(imports) = root.get("imports")
        && imports.as_object().is_none()
    {
        return Err(AddFailure::usage(
            "consumer project.json imports must be an object",
        ));
    }
    if let Some(lykn) = root.get("lykn") {
        let lykn = lykn
            .as_object()
            .ok_or_else(|| AddFailure::usage("consumer project.json lykn must be an object"))?;
        if let Some(plugins) = lykn.get("plugins") {
            let plugins = plugins.as_object().ok_or_else(|| {
                AddFailure::usage("consumer project.json lykn.plugins must be an object")
            })?;
            if let Some(version) = plugins.get("version")
                && !matches!(version, OrderedJson::Signed(1) | OrderedJson::Unsigned(1))
            {
                return Err(AddFailure::usage(
                    "consumer plugin catalogue version must be integer 1",
                ));
            }
            if let Some(key) = plugins
                .keys()
                .find(|key| !matches!(key.as_str(), "version" | "commands"))
            {
                return Err(AddFailure::usage(format!(
                    "consumer project.json has unknown lykn.plugins field {key:?}"
                )));
            }
            if let Some(commands) = plugins.get("commands")
                && commands.as_array().is_none()
            {
                return Err(AddFailure::usage(
                    "consumer plugin commands must be an array",
                ));
            }
        }
    }
    Ok(())
}

fn registration_node(
    name: &CommandName,
    project: &str,
    package: &str,
    entrypoint: &str,
    summary: &str,
    runtime_args: &[String],
) -> OrderedJson {
    let mut provider = IndexMap::new();
    provider.insert(
        "kind".to_owned(),
        OrderedJson::String("lykn-project".to_owned()),
    );
    provider.insert(
        "project".to_owned(),
        OrderedJson::String(project.to_owned()),
    );
    provider.insert(
        "package".to_owned(),
        OrderedJson::String(package.to_owned()),
    );
    provider.insert(
        "entrypoint".to_owned(),
        OrderedJson::String(entrypoint.to_owned()),
    );
    provider.insert(
        "runtimeArgs".to_owned(),
        OrderedJson::Array(
            runtime_args
                .iter()
                .cloned()
                .map(OrderedJson::String)
                .collect(),
        ),
    );
    provider.insert(
        "buildPolicy".to_owned(),
        OrderedJson::String("existing".to_owned()),
    );
    let mut registration = IndexMap::new();
    registration.insert("name".to_owned(), OrderedJson::String(name.0.clone()));
    registration.insert(
        "summary".to_owned(),
        OrderedJson::String(summary.to_owned()),
    );
    registration.insert("provider".to_owned(), OrderedJson::Object(provider));
    OrderedJson::Object(registration)
}

fn install_registration(
    manifest: &mut OrderedJson,
    registration: &OrderedJson,
) -> Result<bool, AddFailure> {
    let root = manifest
        .as_object_mut()
        .ok_or_else(|| AddFailure::usage("consumer project.json root must be an object"))?;
    if !root.contains_key("lykn") {
        root.insert("lykn".to_owned(), OrderedJson::Object(IndexMap::new()));
    }
    let lykn = root
        .get_mut("lykn")
        .and_then(OrderedJson::as_object_mut)
        .ok_or_else(|| AddFailure::usage("consumer project.json lykn must be an object"))?;
    if !lykn.contains_key("plugins") {
        let mut plugins = IndexMap::new();
        plugins.insert("version".to_owned(), OrderedJson::Unsigned(1));
        plugins.insert("commands".to_owned(), OrderedJson::Array(Vec::new()));
        lykn.insert("plugins".to_owned(), OrderedJson::Object(plugins));
    }
    let plugins = lykn
        .get_mut("plugins")
        .and_then(OrderedJson::as_object_mut)
        .ok_or_else(|| AddFailure::usage("consumer project.json lykn.plugins must be an object"))?;
    if !plugins.contains_key("version") {
        plugins.insert("version".to_owned(), OrderedJson::Unsigned(1));
    }
    if !plugins.contains_key("commands") {
        plugins.insert("commands".to_owned(), OrderedJson::Array(Vec::new()));
    }
    let commands = plugins
        .get_mut("commands")
        .and_then(|value| match value {
            OrderedJson::Array(values) => Some(values),
            _ => None,
        })
        .ok_or_else(|| AddFailure::usage("consumer plugin commands must be an array"))?;
    let desired_name = registration
        .get("name")
        .and_then(OrderedJson::as_str)
        .unwrap_or_default();
    for command in commands.iter() {
        if command.get("name").and_then(OrderedJson::as_str) == Some(desired_name) {
            if command == registration {
                return Ok(true);
            }
            return Err(AddFailure::usage(format!(
                "plugin command {desired_name:?} is already registered with different configuration"
            )));
        }
    }
    commands.push(registration.clone());
    Ok(false)
}

fn default_runtime_args(
    consumer_root: &Path,
    provider_root: &Path,
    short_name: &str,
    assets: &[PathBuf],
) -> Result<Vec<String>, AddFailure> {
    let mut args = vec![
        "--no-prompt".to_owned(),
        "--allow-env=LYKN,LYKN_PLUGIN_CONTEXT".to_owned(),
    ];
    let mut paths = Vec::new();
    for asset in assets {
        let built = provider_root
            .join("target/lykn/build")
            .join(short_name)
            .join(asset);
        let relative = relative_path(consumer_root, &built).ok_or_else(|| {
            AddFailure::usage(format!(
                "cannot express plugin asset {} relative to consumer root",
                asset.display()
            ))
        })?;
        let value = relative.to_str().ok_or_else(|| {
            AddFailure::usage("plugin asset path is not valid UTF-8 and cannot be granted narrowly")
        })?;
        if value.contains(',') {
            return Err(AddFailure::usage(format!(
                "plugin asset path {value:?} contains a comma and cannot be represented as a narrow Deno read grant"
            )));
        }
        if !paths.iter().any(|known: &String| known == value) {
            paths.push(value.to_owned());
        }
    }
    if !paths.is_empty() {
        args.push(format!("--allow-read={}", paths.join(",")));
    }
    Ok(args)
}

fn validate_explicit_runtime_args(
    args: &[String],
    consumer_root: &Path,
) -> Result<Vec<String>, AddFailure> {
    let normalized = super::normalized_runtime_args(args)
        .map_err(|error| AddFailure::usage(format!("invalid --runtime-arg: {error}")))?;
    let mut accepted = Vec::new();
    for argument in normalized {
        let text = argument
            .to_str()
            .ok_or_else(|| AddFailure::usage("runtime permission must be valid UTF-8"))?;
        let Some((kind, resources)) = [
            "--allow-read=",
            "--allow-write=",
            "--allow-env=",
            "--allow-net=",
        ]
        .iter()
        .find_map(|prefix| text.strip_prefix(prefix).map(|value| (*prefix, value))) else {
            return Err(AddFailure::usage(format!(
                "runtime argument {text:?} is not an accepted bounded permission; use scoped --allow-read=PATH, --allow-write=PATH, --allow-env=NAME, or --allow-net=HOST[:PORT]"
            )));
        };
        if resources.is_empty() || resources.split(',').any(str::is_empty) {
            return Err(AddFailure::usage(format!(
                "runtime permission {text:?} must name non-empty explicit scopes"
            )));
        }
        for resource in resources.split(',') {
            if resource == "*" || resource.contains('*') || resource.contains('?') {
                return Err(AddFailure::usage(format!(
                    "wildcard runtime permission {resource:?} is not allowed"
                )));
            }
            match kind {
                "--allow-read=" | "--allow-write=" => {
                    let path = Path::new(resource);
                    let interpreted = if path.is_absolute() {
                        path.to_path_buf()
                    } else {
                        consumer_root.join(path)
                    };
                    let canonical_root = interpreted
                        .canonicalize()
                        .is_ok_and(|resolved| resolved == Path::new("/"));
                    let lexical_root = lexical_absolute_path(&interpreted) == Path::new("/");
                    let explicitly_project_root = path == Path::new(".")
                        && consumer_root
                            .canonicalize()
                            .is_ok_and(|root| root != Path::new("/"));
                    if path.as_os_str().is_empty()
                        || (path == Path::new(".") && !explicitly_project_root)
                        || path == Path::new("/")
                        || canonical_root
                        || lexical_root && !explicitly_project_root
                    {
                        return Err(AddFailure::usage(format!(
                            "runtime path scope {resource:?} resolves to the filesystem root or is empty"
                        )));
                    }
                }
                "--allow-env=" => {
                    if !lykn_cli::config::valid_plugin_environment_name(resource) {
                        return Err(AddFailure::usage(format!(
                            "environment scope {resource:?} must be one explicit environment name"
                        )));
                    }
                }
                "--allow-net=" => {
                    if !lykn_cli::config::valid_plugin_network_host(resource) {
                        return Err(AddFailure::usage(format!(
                            "network scope {resource:?} must be an explicit host or host:port"
                        )));
                    }
                }
                _ => unreachable!(),
            }
        }
        accepted.push(text.to_owned());
    }
    Ok(accepted)
}

fn lexical_absolute_path(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            Component::RootDir => normalized.push(component.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                if normalized.file_name().is_some() {
                    normalized.pop();
                }
            }
            Component::Normal(part) => normalized.push(part),
        }
    }
    normalized
}

fn merge_runtime_args(mut defaults: Vec<String>, explicit: Vec<String>) -> Vec<String> {
    for item in explicit {
        if !defaults.contains(&item) {
            defaults.push(item);
        }
    }
    defaults
}

fn relative_path(from: &Path, to: &Path) -> Option<PathBuf> {
    let from_components: Vec<_> = from.components().collect();
    let to_components: Vec<_> = to.components().collect();
    let mut common = 0;
    while common < from_components.len()
        && common < to_components.len()
        && from_components[common] == to_components[common]
    {
        common += 1;
    }
    if from_components.first().map(|item| item.as_os_str())
        != to_components.first().map(|item| item.as_os_str())
    {
        return None;
    }
    let mut relative = PathBuf::new();
    for component in &from_components[common..] {
        match component {
            Component::Normal(_) => relative.push(".."),
            Component::CurDir => {}
            Component::ParentDir => relative.push(".."),
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    for component in &to_components[common..] {
        relative.push(component.as_os_str());
    }
    Some(relative)
}

fn print_plan(
    snapshot: &ManifestSnapshot,
    proposed: &OrderedJson,
    candidate: &lykn_cli::dist::PluginSourceCandidate,
    selection: &InstallationPlan,
    runtime_args: &[String],
    dry_run: bool,
) -> Result<(), AddFailure> {
    let before = command_array(&snapshot.parsed)
        .map(serde_json::to_string_pretty)
        .transpose()
        .map_err(|error| AddFailure::usage(error.to_string()))?
        .unwrap_or_else(|| "[]".to_owned());
    let after = command_array(proposed)
        .ok_or_else(|| AddFailure::usage("planned plugin commands are missing"))?;
    let after = serde_json::to_string_pretty(after)
        .map_err(|error| AddFailure::usage(error.to_string()))?;
    println!(
        "{} local plugin registration:",
        if dry_run { "Would add" } else { "Adding" }
    );
    println!("  provider package: {}", candidate.package);
    println!("  entrypoint: {}", selection.entrypoint);
    println!("  command: {}", selection.name.0);
    if let Some(declaration) = &selection.declaration_name {
        println!("  selected provider declaration: {declaration:?}");
    }
    println!("  summary: {:?}", selection.summary);
    if !selection.requested_capabilities.is_empty() {
        println!(
            "  requested extra capabilities: {}",
            format_registry_grants(&selection.requested_capabilities)
        );
        println!(
            "  explicitly acknowledged capabilities: {}",
            format_registry_grants(&selection.provided_grants)
        );
    }
    println!("  runtime grants: {}", format_shell_arguments(runtime_args));
    if let Some(consumer_root) = snapshot.path.parent() {
        for argument in runtime_args {
            if let Some((kind, paths)) = ["--allow-read=", "--allow-write="]
                .iter()
                .find_map(|prefix| argument.strip_prefix(prefix).map(|paths| (*prefix, paths)))
            {
                for path in paths.split(',') {
                    let path = Path::new(path);
                    let interpreted = if path.is_absolute() {
                        path.to_path_buf()
                    } else {
                        consumer_root.join(path)
                    };
                    println!(
                        "  {kind} consumer-root interpretation: {} => {}",
                        path.display(),
                        interpreted.display()
                    );
                }
            }
        }
    }
    println!("  manifest: {}", snapshot.path.display());
    println!("  before lykn.plugins.commands: {before}");
    println!("  after lykn.plugins.commands: {after}");
    println!(
        "  formatting: commit normalizes the complete JSON document to two-space indentation; object key order and supported integer values are preserved"
    );
    println!(
        "  safe-editing numeric support: exact i64/u64 only; decimal, exponent, negative-zero and out-of-range numbers are refused unchanged"
    );
    Ok(())
}

pub(super) fn print_registry_missing_consent(
    selection: &InstallationPlan,
    automatic_runtime_args: &[String],
    additional_runtime_args: &[String],
) {
    println!(
        "  selected provider declaration: {:?}",
        selection.declaration_name
    );
    println!("  selected command: {}", selection.name.0);
    println!("  summary: {:?}", selection.summary);
    println!(
        "  automatic resources (assets and Lykn context): {}",
        format_shell_arguments(automatic_runtime_args)
    );
    println!(
        "  additional consumer runtime policy: {}",
        format_shell_arguments(additional_runtime_args)
    );
    println!(
        "  requested extra capabilities: {}",
        format_registry_grants(&selection.requested_capabilities)
    );
    println!(
        "  missing explicit declaration consent: {}",
        format_registry_grants(&selection.missing_grants)
    );
}

pub(super) fn format_registry_grants(grants: &[(String, String)]) -> String {
    grants
        .iter()
        .map(|(category, resource)| quote_shell_argument(&format!("--grant={category}={resource}")))
        .collect::<Vec<_>>()
        .join(", ")
}

pub(super) fn format_shell_arguments(arguments: &[String]) -> String {
    arguments
        .iter()
        .map(|argument| quote_shell_argument(argument))
        .collect::<Vec<_>>()
        .join(" ")
}

fn quote_shell_argument(argument: &str) -> String {
    format!("'{}'", argument.replace('\'', "'\"'\"'"))
}

fn command_array(manifest: &OrderedJson) -> Option<&OrderedJson> {
    manifest.get("lykn")?.get("plugins")?.get("commands")
}

#[derive(Debug)]
pub(super) enum ManifestCommitError {
    BeforeCommit(String),
    CommittedDurability(String),
}

impl ManifestCommitError {
    pub(super) fn diagnostic(&self) -> &str {
        match self {
            Self::BeforeCommit(message) | Self::CommittedDurability(message) => message,
        }
    }
}

pub(super) fn commit_manifest_typed(
    snapshot: &ManifestSnapshot,
    proposed: &[u8],
) -> Result<(), ManifestCommitError> {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let current = regular_file_bytes(&snapshot.path, "consumer project.json")
        .map_err(ManifestCommitError::BeforeCommit)?;
    if current != snapshot.original {
        return Err(ManifestCommitError::BeforeCommit(format!(
            "{} changed after inspection; no plugin registration was written",
            snapshot.path.display()
        )));
    }
    let parent = snapshot.path.parent().ok_or_else(|| {
        ManifestCommitError::BeforeCommit(format!(
            "manifest path {} has no parent",
            snapshot.path.display()
        ))
    })?;
    let name = snapshot
        .path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| {
            ManifestCommitError::BeforeCommit("manifest filename is not valid UTF-8".to_owned())
        })?;
    let temporary = parent.join(format!(
        ".{name}.{}.{}.tmp",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    commit_manifest_at_typed(
        snapshot,
        proposed,
        &temporary,
        || Ok(()),
        || Ok(()),
        |directory| directory.sync_all(),
    )
}

fn commit_manifest(snapshot: &ManifestSnapshot, proposed: &[u8]) -> Result<(), String> {
    commit_manifest_typed(snapshot, proposed).map_err(|error| error.diagnostic().to_owned())
}

#[cfg(test)]
fn commit_manifest_at(
    snapshot: &ManifestSnapshot,
    proposed: &[u8],
    temporary: &Path,
    after_write: impl FnOnce() -> io::Result<()>,
    before_rename: impl FnOnce() -> io::Result<()>,
    sync_directory: impl FnOnce(&File) -> io::Result<()>,
) -> Result<(), String> {
    commit_manifest_at_typed(
        snapshot,
        proposed,
        temporary,
        after_write,
        before_rename,
        sync_directory,
    )
    .map_err(|error| error.diagnostic().to_owned())
}

pub(super) fn commit_manifest_at_typed(
    snapshot: &ManifestSnapshot,
    proposed: &[u8],
    temporary: &Path,
    after_write: impl FnOnce() -> io::Result<()>,
    before_rename: impl FnOnce() -> io::Result<()>,
    sync_directory: impl FnOnce(&File) -> io::Result<()>,
) -> Result<(), ManifestCommitError> {
    let parent = snapshot.path.parent().ok_or_else(|| {
        ManifestCommitError::BeforeCommit(format!(
            "manifest path {} has no parent",
            snapshot.path.display()
        ))
    })?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)
        .map_err(|error| {
            ManifestCommitError::BeforeCommit(format!(
                "cannot create owned temporary {}: {error}",
                temporary.display()
            ))
        })?;
    let mut cleanup = OwnedTemporary(Some(temporary.to_path_buf()));
    if let Ok(metadata) = fs::metadata(&snapshot.path) {
        file.set_permissions(metadata.permissions())
            .map_err(|error| {
                ManifestCommitError::BeforeCommit(format!(
                    "cannot preserve manifest permissions on {}: {error}",
                    temporary.display()
                ))
            })?;
    }
    file.write_all(proposed)
        .and_then(|_| file.sync_all())
        .map_err(|error| {
            ManifestCommitError::BeforeCommit(format!(
                "cannot write manifest temporary {}: {error}",
                temporary.display()
            ))
        })?;
    after_write().map_err(|error| {
        ManifestCommitError::BeforeCommit(format!(
            "cannot complete manifest temporary {}: {error}",
            temporary.display()
        ))
    })?;
    let current = regular_file_bytes(&snapshot.path, "consumer project.json")
        .map_err(ManifestCommitError::BeforeCommit)?;
    if current != snapshot.original {
        return Err(ManifestCommitError::BeforeCommit(format!(
            "{} changed while the proposed manifest was prepared; no plugin registration was written",
            snapshot.path.display()
        )));
    }
    before_rename().map_err(|error| {
        ManifestCommitError::BeforeCommit(format!(
            "cannot activate proposed manifest for {}: {error}",
            snapshot.path.display()
        ))
    })?;
    fs::rename(temporary, &snapshot.path).map_err(|error| {
        ManifestCommitError::BeforeCommit(format!(
            "cannot atomically replace {}: {error}",
            snapshot.path.display()
        ))
    })?;
    cleanup.0 = None;
    let parent_dir = File::open(parent).map_err(|error| {
        ManifestCommitError::CommittedDurability(format!(
            "COMMITTED {} but cannot open its parent for durability sync: {error}",
            snapshot.path.display()
        ))
    })?;
    sync_directory(&parent_dir).map_err(|error| {
        ManifestCommitError::CommittedDurability(format!(
            "COMMITTED {} but parent-directory durability is unconfirmed: {error}",
            snapshot.path.display()
        ))
    })?;
    Ok(())
}

#[cfg(test)]
fn manifest_snapshot_for_test(path: &Path) -> ManifestSnapshot {
    let original = fs::read(path).unwrap();
    ManifestSnapshot {
        path: path.to_path_buf(),
        parsed: OrderedJson::parse(&original).unwrap(),
        original,
    }
}

struct OwnedTemporary(Option<PathBuf>);

impl Drop for OwnedTemporary {
    fn drop(&mut self) {
        if let Some(path) = self.0.take() {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(
        name: &str,
        entrypoint: &str,
        summary: Option<&str>,
    ) -> lykn_cli::config::PluginCommandMetadata {
        lykn_cli::config::PluginCommandMetadata {
            name: name.to_owned(),
            entrypoint: entrypoint.to_owned(),
            summary: summary.map(str::to_owned),
            capabilities: Vec::new(),
        }
    }

    #[test]
    fn installation_selection_keeps_static_profile_identity_and_bare_export_fallback() {
        let entrypoints = BTreeSet::from(["./cli".to_owned(), "./bare".to_owned()]);
        let declarations = [
            command("hello", "./cli", Some("Greet a person")),
            command("salute", "./cli", Some("Offer a salutation")),
        ];

        let selected = plan_installation(
            "provider",
            &entrypoints,
            Some(&declarations),
            Some("hello"),
            None,
            Some("personal-greeting"),
            &[],
        )
        .unwrap();
        assert_eq!(selected.entrypoint, "./cli");
        assert_eq!(selected.name.0, "personal-greeting");
        assert_eq!(selected.summary, "Greet a person");
        assert_eq!(selected.declaration_name.as_deref(), Some("hello"));

        let agreed = plan_installation(
            "provider",
            &entrypoints,
            Some(&declarations),
            Some("hello"),
            Some("./cli"),
            None,
            &[],
        )
        .unwrap();
        assert_eq!(agreed.entrypoint, "./cli");
        assert!(
            plan_installation(
                "provider",
                &entrypoints,
                Some(&declarations),
                Some("hello"),
                Some("./bare"),
                None,
                &[],
            )
            .unwrap_err()
            .contains("conflicts with command")
        );

        let error = plan_installation(
            "provider",
            &entrypoints,
            Some(&declarations),
            None,
            Some("./cli"),
            Some("renamed"),
            &[],
        )
        .unwrap_err();
        assert!(error.contains("matches multiple command declarations"));

        let fallback = plan_installation(
            "provider",
            &entrypoints,
            Some(&declarations),
            None,
            Some("./bare"),
            None,
            &[],
        )
        .unwrap();
        assert_eq!(fallback.entrypoint, "./bare");
        assert_eq!(fallback.name.0, "provider");
        assert_eq!(fallback.summary, "Run provider plugin");
        assert_eq!(fallback.declaration_name, None);
    }

    #[test]
    fn installation_selection_requires_exact_capability_consent_and_rejects_bypasses() {
        let entrypoints = BTreeSet::from(["./cli".to_owned()]);
        let declaration = lykn_cli::config::PluginCommandMetadata {
            name: "reader".to_owned(),
            entrypoint: "./cli".to_owned(),
            summary: None,
            capabilities: vec![
                lykn_cli::config::PluginCapability::Read {
                    base: lykn_cli::config::CapabilityBase::Consumer,
                    path: "data/input.txt".to_owned(),
                },
                lykn_cli::config::PluginCapability::Env {
                    name: "FIXTURE_TOKEN".to_owned(),
                },
            ],
        };
        let plan = plan_installation(
            "provider",
            &entrypoints,
            Some(std::slice::from_ref(&declaration)),
            Some("reader"),
            None,
            Some("reader-copy"),
            &[],
        )
        .unwrap();
        assert_eq!(plan.summary, "Run reader-copy plugin");
        assert_eq!(plan.missing_grants.len(), 2);
        assert!(plan.capability_runtime_args.is_empty());

        let grants = vec![
            "read=./data/input.txt".to_owned(),
            "env=FIXTURE_TOKEN".to_owned(),
        ];
        let accepted = plan_installation(
            "provider",
            &entrypoints,
            Some(std::slice::from_ref(&declaration)),
            None,
            Some("./cli"),
            Some("reader-copy"),
            &grants,
        )
        .unwrap();
        assert_eq!(accepted.missing_grants, Vec::<(String, String)>::new());
        assert!(
            accepted
                .capability_runtime_args
                .contains(&"--allow-read=data/input.txt".to_owned())
        );
        assert!(
            accepted
                .capability_runtime_args
                .contains(&"--allow-env=FIXTURE_TOKEN".to_owned())
        );

        let error = plan_installation(
            "provider",
            &entrypoints,
            Some(std::slice::from_ref(&declaration)),
            Some("absent"),
            None,
            Some("reader"),
            &grants,
        )
        .unwrap_err();
        assert!(error.contains("no command declaration"));

        let error = plan_installation(
            "provider",
            &entrypoints,
            Some(std::slice::from_ref(&declaration)),
            Some("reader"),
            None,
            Some("reader-copy"),
            &["read=data".to_owned()],
        )
        .unwrap_err();
        assert!(error.contains("not requested"));

        let duplicate = plan_installation(
            "provider",
            &entrypoints,
            Some(std::slice::from_ref(&declaration)),
            Some("reader"),
            None,
            None,
            &[
                "read=./data/input.txt".to_owned(),
                "read=data/input.txt".to_owned(),
            ],
        )
        .unwrap_err();
        assert!(duplicate.contains("duplicate grant token"));

        let dot_declaration = lykn_cli::config::PluginCommandMetadata {
            name: "root-reader".to_owned(),
            entrypoint: "./cli".to_owned(),
            summary: None,
            capabilities: vec![lykn_cli::config::PluginCapability::Read {
                base: lykn_cli::config::CapabilityBase::Consumer,
                path: ".".to_owned(),
            }],
        };
        let dot = plan_installation(
            "provider",
            &entrypoints,
            Some(std::slice::from_ref(&dot_declaration)),
            Some("root-reader"),
            None,
            None,
            &["read=.".to_owned()],
        )
        .unwrap();
        assert_eq!(dot.capability_runtime_args, ["--allow-read=."]);
        let consumer = tempfile::tempdir().unwrap();
        assert!(
            validate_explicit_runtime_args(&dot.capability_runtime_args, consumer.path()).is_ok()
        );
        assert!(
            validate_explicit_runtime_args(&dot.capability_runtime_args, Path::new("/"))
                .unwrap_err()
                .message
                .contains("filesystem root")
        );
    }

    #[test]
    fn grant_preview_quotes_complete_arguments_as_literal_shell_tokens() {
        let grants = vec![
            ("read".to_owned(), "config/with spaces/$(probe)".to_owned()),
            ("write".to_owned(), "output/$HOME/quote'`λ".to_owned()),
        ];
        assert_eq!(
            format_registry_grants(&grants),
            r#"'--grant=read=config/with spaces/$(probe)', '--grant=write=output/$HOME/quote'"'"'`λ'"#
        );
    }

    #[test]
    fn legacy_runtime_net_scope_keeps_its_unbounded_numeric_port_behavior() {
        let temp = tempfile::tempdir().unwrap();
        let args = vec!["--allow-net=example.org:65536".to_owned()];
        assert!(validate_explicit_runtime_args(&args, temp.path()).is_ok());
    }

    #[test]
    fn ordered_node_preserves_exact_integer_limits_and_marker_keys() {
        let source = br#"{"min":-9223372036854775808,"max":9223372036854775807,"unsigned":18446744073709551615,"$serde_json::private::Number":{"n":"1.25"},"$serde_json::private::RawValue":"ordinary","nested":[true,null,"1e1000"]}"#;
        let value = OrderedJson::parse(source).unwrap();
        let encoded = value.pretty_bytes().unwrap();
        let roundtrip = OrderedJson::parse(&encoded).unwrap();
        assert_eq!(value, roundtrip);
        let text = String::from_utf8(encoded).unwrap();
        assert!(text.find("\"min\"").unwrap() < text.find("\"max\"").unwrap());
        assert!(text.contains("18446744073709551615"));
        assert!(text.contains("$serde_json::private::Number"));
        assert!(text.contains("$serde_json::private::RawValue"));
    }

    #[test]
    fn ordered_node_rejects_duplicates_and_unsupported_numbers() {
        for source in [
            br#"{"nested":{"x":1,"x":2}}"#.as_slice(),
            br#"{"n":18446744073709551617}"#.as_slice(),
            br#"{"n":-9223372036854775809}"#.as_slice(),
            br#"{"n":0.12345678901234567890123456789}"#.as_slice(),
            br#"{"n":1.234567890123456789e-100}"#.as_slice(),
            br#"{"n":1e1000}"#.as_slice(),
            br#"{"n":-0}"#.as_slice(),
        ] {
            assert!(
                OrderedJson::parse(source).is_err(),
                "accepted {}",
                String::from_utf8_lossy(source)
            );
        }
        assert!(OrderedJson::parse(br#"{"text":"-0 1e1000 18446744073709551617"}"#).is_ok());
    }

    #[test]
    fn precommit_failures_and_competing_edits_preserve_bytes_and_owned_files() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("project.json");
        let original = b"{\"keep\":1}\n";
        let proposed = b"{\"keep\":1,\"added\":true}\n";
        fs::write(&path, original).unwrap();
        let snapshot = manifest_snapshot_for_test(&path);

        let collision = temp.path().join("owned-collision.tmp");
        fs::write(&collision, b"another owner's file").unwrap();
        assert!(
            commit_manifest_at(
                &snapshot,
                proposed,
                &collision,
                || Ok(()),
                || Ok(()),
                |directory| directory.sync_all(),
            )
            .unwrap_err()
            .contains("cannot create owned temporary")
        );
        assert_eq!(fs::read(&collision).unwrap(), b"another owner's file");
        assert_eq!(fs::read(&path).unwrap(), original);

        let write_failure = temp.path().join("write-failure.tmp");
        assert!(
            commit_manifest_at(
                &snapshot,
                proposed,
                &write_failure,
                || Err(io::Error::other(
                    "injected temporary-write boundary failure"
                )),
                || Ok(()),
                |directory| directory.sync_all(),
            )
            .unwrap_err()
            .contains("injected temporary-write boundary failure")
        );
        assert!(!write_failure.exists());
        assert_eq!(fs::read(&path).unwrap(), original);

        let concurrent = temp.path().join("concurrent.tmp");
        let competing = b"{\"keep\":2}\n";
        assert!(
            commit_manifest_at(
                &snapshot,
                proposed,
                &concurrent,
                || fs::write(&path, competing),
                || Ok(()),
                |directory| directory.sync_all(),
            )
            .unwrap_err()
            .contains("changed while the proposed manifest was prepared")
        );
        assert!(!concurrent.exists());
        assert_eq!(fs::read(&path).unwrap(), competing);

        fs::write(&path, original).unwrap();
        let rename_failure = temp.path().join("rename-failure.tmp");
        assert!(
            commit_manifest_at(
                &snapshot,
                proposed,
                &rename_failure,
                || Ok(()),
                || Err(io::Error::other("injected activation failure")),
                |directory| directory.sync_all(),
            )
            .unwrap_err()
            .contains("injected activation failure")
        );
        assert!(!rename_failure.exists());
        assert_eq!(fs::read(&path).unwrap(), original);
    }

    #[test]
    fn postrename_sync_failure_reports_committed_bytes() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("project.json");
        let original = b"{}\n";
        let proposed = b"{\"lykn\":{}}\n";
        fs::write(&path, original).unwrap();
        let snapshot = manifest_snapshot_for_test(&path);
        let temporary = temp.path().join("sync-failure.tmp");
        let error = commit_manifest_at(
            &snapshot,
            proposed,
            &temporary,
            || Ok(()),
            || Ok(()),
            |_| Err(io::Error::other("injected parent sync failure")),
        )
        .unwrap_err();
        assert!(error.starts_with("COMMITTED "), "{error}");
        assert!(
            error.contains("parent-directory durability is unconfirmed"),
            "{error}"
        );
        assert_eq!(fs::read(&path).unwrap(), proposed);
        assert!(!temporary.exists());
    }

    #[cfg(unix)]
    #[test]
    fn symlink_and_readonly_manifests_are_rejected_without_following_or_replacing() {
        use std::os::unix::fs::symlink;

        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join("target.json");
        let link = temp.path().join("project.json");
        fs::write(&target, b"{}\n").unwrap();
        symlink(&target, &link).unwrap();
        assert!(
            read_manifest_snapshot(&link)
                .unwrap_err()
                .message
                .contains("non-symlink")
        );
        assert_eq!(fs::read(&target).unwrap(), b"{}\n");

        fs::remove_file(&link).unwrap();
        fs::write(&link, b"{}\n").unwrap();
        let mut permissions = fs::metadata(&link).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&link, permissions).unwrap();
        assert!(
            read_manifest_snapshot(&link)
                .unwrap_err()
                .message
                .contains("read-only")
        );
        assert_eq!(fs::read(&link).unwrap(), b"{}\n");
    }
}
