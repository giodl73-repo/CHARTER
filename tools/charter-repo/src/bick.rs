use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::error::Error;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(rename_all = "lowercase")]
enum Role {
    Binary,
    #[serde(alias = "impl")]
    Implementation,
    Contract,
    Kit,
}

impl Role {
    fn allows(self, dependency: Self) -> bool {
        match self {
            Self::Binary => dependency != Self::Binary,
            Self::Implementation => matches!(dependency, Self::Contract | Self::Kit),
            Self::Contract => dependency == Self::Kit,
            Self::Kit => false,
        }
    }
}

#[derive(Deserialize)]
struct Workspace {
    workspace_root: PathBuf,
    packages: Vec<Package>,
    #[serde(default)]
    metadata: serde_json::Value,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    manifest_path: PathBuf,
    metadata: serde_json::Value,
    targets: Vec<Target>,
    dependencies: Vec<Dependency>,
    #[serde(default)]
    features: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize)]
struct Target {
    name: String,
    kind: Vec<String>,
    crate_types: Vec<String>,
    #[serde(default, rename = "required-features")]
    required_features: Vec<String>,
    src_path: PathBuf,
}

#[derive(Deserialize)]
struct Dependency {
    name: String,
    kind: Option<String>,
    path: Option<PathBuf>,
    source: Option<String>,
    rename: Option<String>,
    target: Option<String>,
    #[serde(default)]
    optional: bool,
    uses_default_features: Option<bool>,
    #[serde(default)]
    features: BTreeSet<String>,
}

#[derive(Serialize)]
struct Assignment {
    package: String,
    role: Role,
    declared: bool,
    role_basis: &'static str,
    internal_normal_dependencies: usize,
    internal_dev_dependencies: BTreeSet<String>,
    internal_build_dependencies: BTreeSet<String>,
}

#[derive(Serialize)]
struct Finding {
    code: &'static str,
    package: String,
    subject: String,
    recommendation: &'static str,
    blocking: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    dependency: Option<DependencyEvidence>,
}

#[derive(Serialize)]
struct DependencyEvidence {
    source_manifest: String,
    source_role: Role,
    source_role_declared: bool,
    target_package: String,
    target_role: Role,
    target_role_declared: bool,
    declarations: BTreeSet<DependencyDeclaration>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    source_consumer_feature_requests: BTreeSet<ConsumerFeatureRequest>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    target_internal_normal_dependencies: Vec<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    possible_public_reexports: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    possible_source_references: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    possible_binary_root_references: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    possible_binary_module_references: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    possible_library_references: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    possible_test_only_references: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    possible_reexport_only_references: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    possible_other_production_references: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    possible_other_production_locations: BTreeMap<String, BTreeSet<SourceLocation>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    composition_boundary_hint: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
struct SourceLocation {
    line: usize,
    column: usize,
}

impl From<&syn::Ident> for SourceLocation {
    fn from(ident: &syn::Ident) -> Self {
        let start = ident.span().start();
        Self {
            line: start.line,
            column: start.column + 1,
        }
    }
}

#[derive(Serialize, PartialEq, Eq, PartialOrd, Ord)]
struct DependencyDeclaration {
    manifest_key: String,
    target: Option<String>,
    optional: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    activated_by_local_default: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    local_default_activation_path: Option<Vec<String>>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    direct_activation_features: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    indirect_activation_features: BTreeSet<String>,
}

#[derive(Clone, Serialize, PartialEq, Eq, PartialOrd, Ord)]
struct ConsumerFeatureRequest {
    package: String,
    manifest_key: String,
    target: Option<String>,
    optional: bool,
    uses_default_features: bool,
    features: BTreeSet<String>,
}

fn activates_dependency(entry: &str, key: &str) -> bool {
    entry.strip_prefix("dep:") == Some(key)
        || entry.split_once('/').is_some_and(|(name, _)| name == key)
}

fn direct_activation_features(package: &Package, key: &str) -> BTreeSet<String> {
    package
        .features
        .iter()
        .filter(|(_, values)| values.iter().any(|value| activates_dependency(value, key)))
        .map(|(name, _)| name.clone())
        .collect()
}

fn local_default_activation_path(package: &Package, key: &str) -> Option<Vec<String>> {
    let mut seen = BTreeSet::from(["default"]);
    let mut pending = VecDeque::from([vec!["default"]]);
    while let Some(path) = pending.pop_front() {
        let Some(entries) = package
            .features
            .get(*path.last().expect("path starts at default"))
        else {
            continue;
        };
        let ordered: BTreeSet<_> = entries.iter().map(String::as_str).collect();
        if let Some(entry) = ordered
            .iter()
            .find(|entry| activates_dependency(entry, key))
        {
            return Some(
                path.into_iter()
                    .chain([*entry])
                    .map(str::to_owned)
                    .collect(),
            );
        }
        for entry in ordered {
            if package.features.contains_key(entry) && seen.insert(entry) {
                let mut next = path.clone();
                next.push(entry);
                pending.push_back(next);
            }
        }
    }
    None
}

fn indirect_activation_features(package: &Package, direct: &BTreeSet<String>) -> BTreeSet<String> {
    if direct.is_empty() {
        return BTreeSet::new();
    }
    let mut dependents: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (feature, entries) in &package.features {
        for entry in entries
            .iter()
            .filter(|entry| package.features.contains_key(*entry))
        {
            dependents.entry(entry).or_default().push(feature);
        }
    }
    let mut seen: BTreeSet<&str> = direct.iter().map(String::as_str).collect();
    let mut pending: Vec<_> = seen.iter().copied().collect();
    let mut indirect = BTreeSet::new();
    while let Some(feature) = pending.pop() {
        if let Some(parents) = dependents.get(feature) {
            for &parent in parents {
                if seen.insert(parent) {
                    pending.push(parent);
                    indirect.insert(parent.to_owned());
                }
            }
        }
    }
    indirect
}

#[derive(Serialize)]
struct Report {
    workspace: PathBuf,
    #[serde(skip)]
    member_manifests: BTreeMap<PathBuf, usize>,
    #[serde(skip)]
    external_path_edges: Vec<ExternalPathEdge>,
    assigned: Vec<Assignment>,
    internal_normal_edges: usize,
    longest_internal_normal_chain: Option<usize>,
    longest_internal_normal_chain_packages: Option<Vec<String>>,
    rust_files_scanned: usize,
    findings: Vec<Finding>,
}

struct ExternalPathEdge {
    source_index: usize,
    target_manifest: PathBuf,
    target_package: String,
}

fn inferred_role(package: &Package) -> (Role, &'static str) {
    if package.name.ends_with("-contract") || package.name.ends_with("-contracts") {
        (Role::Contract, "inferred from contract name suffix")
    } else if package.name.ends_with("-kit") {
        (Role::Kit, "inferred from kit name suffix")
    } else if package
        .targets
        .iter()
        .any(|target| target.kind.iter().any(|kind| kind == "cdylib"))
        || (package
            .targets
            .iter()
            .any(|target| target.kind.iter().any(|kind| kind == "bin"))
            && !package.targets.iter().any(|target| {
                target
                    .kind
                    .iter()
                    .any(|kind| matches!(kind.as_str(), "lib" | "rlib"))
            }))
    {
        (Role::Binary, "inferred from Cargo target kinds")
    } else {
        (Role::Implementation, "fallback for an unclassified package")
    }
}

fn source_files(directory: &Path, paths: &mut BTreeSet<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let path = entry.path();
        if kind.is_dir() {
            if path
                .file_name()
                .is_some_and(|name| name != "tests" && name != "test")
            {
                source_files(&path, paths)?;
            }
        } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "rs") {
            paths.insert(path);
        }
    }
    Ok(())
}

fn is_reexport_only(items: &[syn::Item]) -> bool {
    !items.is_empty()
        && items.iter().all(|item| {
            matches!(item, syn::Item::Use(item) if matches!(item.vis, syn::Visibility::Public(_)))
        })
}

fn use_tree_roots<'a>(tree: &'a syn::UseTree, roots: &mut Vec<&'a syn::Ident>) {
    match tree {
        syn::UseTree::Path(path) => {
            roots.push(&path.ident);
        }
        syn::UseTree::Rename(rename) => {
            roots.push(&rename.ident);
        }
        syn::UseTree::Name(name) => {
            roots.push(&name.ident);
        }
        syn::UseTree::Group(group) => {
            for item in &group.items {
                use_tree_roots(item, roots);
            }
        }
        _ => {}
    }
}

fn public_use_bindings(
    tree: &syn::UseTree,
    root: Option<&str>,
    bindings: &mut BTreeMap<String, BTreeSet<String>>,
) {
    match tree {
        syn::UseTree::Path(path) => {
            let name = path.ident.to_string();
            public_use_bindings(&path.tree, root.or(Some(&name)), bindings);
        }
        syn::UseTree::Group(group) => {
            for item in &group.items {
                public_use_bindings(item, root, bindings);
            }
        }
        syn::UseTree::Name(name) if name.ident != "self" => {
            let name = name.ident.to_string();
            bindings
                .entry(name.clone())
                .or_default()
                .insert(root.unwrap_or(&name).to_owned());
        }
        syn::UseTree::Rename(rename) if rename.rename != "_" => {
            let root = root.map_or_else(|| rename.ident.to_string(), str::to_owned);
            bindings
                .entry(rename.rename.to_string())
                .or_default()
                .insert(root);
        }
        _ => {}
    }
}

// Only classify a predicate when every enabled configuration requires tests.
fn cfg_requires_test(meta: &syn::Meta) -> bool {
    match meta {
        syn::Meta::Path(path) => path.is_ident("test"),
        syn::Meta::List(list) if list.path.is_ident("all") || list.path.is_ident("any") => {
            let Ok(predicates) = list.parse_args_with(
                syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
            ) else {
                return false;
            };
            if list.path.is_ident("all") {
                predicates.iter().any(cfg_requires_test)
            } else {
                !predicates.is_empty() && predicates.iter().all(cfg_requires_test)
            }
        }
        _ => false,
    }
}

fn test_scope(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("test")
            || (attr.path().is_ident("cfg")
                && attr
                    .parse_args::<syn::Meta>()
                    .is_ok_and(|meta| cfg_requires_test(&meta)))
    })
}

#[derive(Default)]
struct ModuleSites {
    test: BTreeSet<PathBuf>,
    production: BTreeSet<PathBuf>,
    explicit: BTreeSet<PathBuf>,
}

impl ModuleSites {
    fn record(&mut self, path: PathBuf, in_test: bool) {
        if in_test {
            self.test.insert(path);
        } else {
            self.production.insert(path);
        }
    }

    fn test_only(&self, path: &Path) -> bool {
        self.test.contains(path) && !self.production.contains(path) && !self.explicit.contains(path)
    }

    fn scan(&mut self, path: &Path, file: &syn::File, target_root: bool) {
        let Some(directory) = path.parent() else {
            return;
        };
        let module_dir = if target_root || path.file_name().is_some_and(|name| name == "mod.rs") {
            directory.to_owned()
        } else {
            directory.join(path.file_stem().unwrap_or_default())
        };

        self.scan_items(&file.items, directory, &module_dir, test_scope(&file.attrs));
    }

    fn scan_items(
        &mut self,
        items: &[syn::Item],
        path_dir: &Path,
        module_dir: &Path,
        in_test: bool,
    ) {
        for item in items {
            let syn::Item::Mod(module) = item else {
                continue;
            };
            let in_test = in_test || test_scope(&module.attrs);
            let ident = module.ident.to_string();
            let name = ident.strip_prefix("r#").unwrap_or(&ident);
            let paths: Vec<_> = module.attrs.iter().flat_map(module_path_literals).collect();
            if let Some((_, items)) = &module.content {
                if paths.is_empty() {
                    let child_dir = module_dir.join(name);
                    self.scan_items(items, &child_dir, &child_dir, in_test);
                }
                continue;
            }

            for path in paths {
                let path = path_dir.join(path);
                if in_test {
                    self.test.insert(path);
                } else {
                    self.explicit.insert(path);
                }
            }
            if !module.attrs.iter().any(|attr| attr.path().is_ident("path")) {
                self.record(module_dir.join(format!("{name}.rs")), in_test);
                self.record(module_dir.join(name).join("mod.rs"), in_test);
            }
        }
    }
}

fn module_key(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut key = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir
                if matches!(key.components().next_back(), Some(Component::Normal(_))) =>
            {
                key.pop();
            }
            _ => key.push(part),
        }
    }
    key
}

struct ModuleFile {
    regular: ModuleSites,
    owned_directory: ModuleSites,
}

impl ModuleFile {
    fn scan(path: &Path, file: &syn::File) -> Self {
        let mut regular = ModuleSites::default();
        regular.scan(path, file, false);
        let mut owned_directory = ModuleSites::default();
        owned_directory.scan(path, file, true);
        Self {
            regular,
            owned_directory,
        }
    }
}

fn reachable_modules<'a>(
    roots: impl IntoIterator<Item = &'a Path>,
    modules: &BTreeMap<PathBuf, ModuleFile>,
) -> BTreeSet<PathBuf> {
    let mut seen = BTreeSet::new();
    // An explicit #[path] mount resolves nested modules from the file's directory.
    let mut pending: Vec<_> = roots
        .into_iter()
        .map(|path| (module_key(path), true))
        .collect();
    while let Some((path, owns_directory)) = pending.pop() {
        if !seen.insert((path.clone(), owns_directory)) {
            continue;
        }
        if let Some(module) = modules.get(&path) {
            let sites = if owns_directory {
                &module.owned_directory
            } else {
                &module.regular
            };
            pending.extend(
                sites
                    .production
                    .iter()
                    .map(|path| (module_key(path), false)),
            );
            pending.extend(sites.explicit.iter().map(|path| (module_key(path), true)));
        }
    }
    seen.into_iter().map(|(path, _)| path).collect()
}

fn is_library_target(target: &Target) -> bool {
    target.kind.iter().any(|kind| {
        matches!(
            kind.as_str(),
            "lib" | "rlib" | "dylib" | "staticlib" | "cdylib" | "proc-macro"
        )
    })
}

fn module_path_literals(attr: &syn::Attribute) -> Vec<String> {
    fn collect(meta: &syn::Meta, paths: &mut Vec<String>) {
        match meta {
            syn::Meta::NameValue(entry) if entry.path.is_ident("path") => {
                if let syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(path),
                    ..
                }) = &entry.value
                {
                    paths.push(path.value());
                }
            }
            syn::Meta::List(entry) if entry.path.is_ident("cfg_attr") => {
                if let Ok(parts) = entry.parse_args_with(
                    syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
                ) {
                    for attr in parts.iter().skip(1) {
                        collect(attr, paths);
                    }
                }
            }
            _ => {}
        }
    }

    let mut paths = Vec::new();
    collect(&attr.meta, &mut paths);
    paths
}

#[derive(Default)]
struct SourceReferences {
    all: BTreeSet<String>,
    production_candidates: BTreeSet<String>,
    other_production_candidates: BTreeMap<String, BTreeSet<SourceLocation>>,
    production_reexports: BTreeSet<String>,
    public_use_bindings: BTreeMap<String, BTreeSet<String>>,
    production_paths: BTreeMap<String, BTreeSet<SourceLocation>>,
    in_test: bool,
}

impl SourceReferences {
    fn with_test_scope(&mut self, attrs: &[syn::Attribute], visit: impl FnOnce(&mut Self)) {
        let previous = self.in_test;
        self.in_test |= test_scope(attrs);
        visit(self);
        self.in_test = previous;
    }

    fn record(&mut self, ident: &syn::Ident, public_reexport: bool) {
        let name = ident.to_string();
        if !self.in_test {
            if public_reexport {
                self.production_reexports.insert(name.clone());
            } else {
                self.other_production_candidates
                    .entry(name.clone())
                    .or_default()
                    .insert(ident.into());
            }
            self.production_candidates.insert(name.clone());
        }
        self.all.insert(name);
    }
}

impl<'ast> syn::visit::Visit<'ast> for SourceReferences {
    fn visit_file(&mut self, file: &'ast syn::File) {
        self.with_test_scope(&file.attrs, |references| {
            syn::visit::visit_file(references, file)
        });
        for (name, locations) in &self.production_paths {
            if let Some(roots) = self.public_use_bindings.get(name) {
                for root in roots {
                    self.other_production_candidates
                        .entry(root.clone())
                        .or_default()
                        .extend(locations);
                }
            }
        }
    }

    fn visit_item(&mut self, item: &'ast syn::Item) {
        let attrs = match item {
            syn::Item::Const(item) => &item.attrs,
            syn::Item::Enum(item) => &item.attrs,
            syn::Item::ExternCrate(item) => &item.attrs,
            syn::Item::Fn(item) => &item.attrs,
            syn::Item::ForeignMod(item) => &item.attrs,
            syn::Item::Impl(item) => &item.attrs,
            syn::Item::Macro(item) => &item.attrs,
            syn::Item::Mod(item) => &item.attrs,
            syn::Item::Static(item) => &item.attrs,
            syn::Item::Struct(item) => &item.attrs,
            syn::Item::Trait(item) => &item.attrs,
            syn::Item::TraitAlias(item) => &item.attrs,
            syn::Item::Type(item) => &item.attrs,
            syn::Item::Union(item) => &item.attrs,
            syn::Item::Use(item) => &item.attrs,
            _ => return syn::visit::visit_item(self, item),
        };
        self.with_test_scope(attrs, |references| syn::visit::visit_item(references, item));
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        let mut roots = Vec::new();
        use_tree_roots(&item.tree, &mut roots);
        let public = matches!(item.vis, syn::Visibility::Public(_));
        if public && !self.in_test {
            public_use_bindings(&item.tree, None, &mut self.public_use_bindings);
        }
        for root in roots {
            self.record(root, public);
        }
    }

    fn visit_item_extern_crate(&mut self, item: &'ast syn::ItemExternCrate) {
        self.record(&item.ident, matches!(item.vis, syn::Visibility::Public(_)));
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        if let Some(first) = path.segments.first() {
            if !self.in_test && path.leading_colon.is_none() {
                let binding = if first.ident == "self" {
                    path.segments.iter().nth(1)
                } else {
                    Some(first)
                };
                if let Some(binding) = binding {
                    self.production_paths
                        .entry(binding.ident.to_string())
                        .or_default()
                        .insert((&binding.ident).into());
                }
            }
            if path.segments.len() > 1 {
                self.record(&first.ident, false);
            }
        }
        syn::visit::visit_path(self, path);
    }
}

fn contract_candidate_name(name: &syn::Ident) -> bool {
    let name = name.to_string();
    ["Request", "Response", "Command", "Event"]
        .iter()
        .any(|suffix| name.ends_with(suffix))
}

fn candidates(items: &[syn::Item], names: &mut Vec<String>) {
    for item in items {
        match item {
            syn::Item::Trait(item) if matches!(item.vis, syn::Visibility::Public(_)) => {
                names.push(format!("trait {}", item.ident));
            }
            syn::Item::Struct(item)
                if matches!(item.vis, syn::Visibility::Public(_))
                    && contract_candidate_name(&item.ident) =>
            {
                names.push(format!("struct {}", item.ident));
            }
            syn::Item::Enum(item)
                if matches!(item.vis, syn::Visibility::Public(_))
                    && contract_candidate_name(&item.ident) =>
            {
                names.push(format!("enum {}", item.ident));
            }
            syn::Item::Mod(item) if matches!(item.vis, syn::Visibility::Public(_)) => {
                if let Some((_, items)) = &item.content {
                    candidates(items, names);
                }
            }
            _ => {}
        }
    }
}

const ROLE_FILE: &str = "bick-roles.json";
const DISCOVERY_ROLE_FILE: &str = "bick-discovery-roles.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RoleFile {
    schema: String,
    roles: BTreeMap<String, Role>,
}

fn read_role_file(root: &Path) -> io::Result<BTreeMap<String, Role>> {
    let path = root.join(ROLE_FILE);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => return Err(io::Error::other(format!("{}: {error}", path.display()))),
    };
    let file: RoleFile = serde_json::from_slice(&bytes)
        .map_err(|error| io::Error::other(format!("{}: {error}", path.display())))?;
    if file.schema != "charter.bick.roles.v1" {
        return Err(io::Error::other(format!(
            "{}: expected schema charter.bick.roles.v1",
            path.display()
        )));
    }
    Ok(file.roles)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DiscoveryRoleFile {
    schema: String,
    workspaces: BTreeMap<PathBuf, BTreeMap<String, Role>>,
}

fn read_discovery_roles(root: &Path) -> io::Result<BTreeMap<PathBuf, BTreeMap<String, Role>>> {
    let path = root.join(DISCOVERY_ROLE_FILE);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => return Err(error),
    };
    let file: DiscoveryRoleFile = serde_json::from_slice(&bytes)
        .map_err(|error| io::Error::other(format!("{}: {error}", path.display())))?;
    if file.schema != "charter.bick.discovery-roles.v1" {
        return Err(io::Error::other(format!(
            "{}: expected schema charter.bick.discovery-roles.v1",
            path.display()
        )));
    }
    for manifest in file.workspaces.keys() {
        if !manifest
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)))
            || manifest.file_name().and_then(|name| name.to_str()) != Some("Cargo.toml")
        {
            return Err(io::Error::other(format!(
                "{}: expected a relative workspace Cargo.toml path, got {}",
                path.display(),
                manifest.display()
            )));
        }
    }
    Ok(file.workspaces)
}

fn analyze(
    workspace: Workspace,
    discovery_roles: &BTreeMap<String, Role>,
) -> Result<Report, Box<dyn Error>> {
    if workspace.packages.is_empty() {
        return Err(io::Error::other("BICK found no Cargo workspace members").into());
    }
    let workspace_roles: BTreeMap<String, Role> = workspace
        .metadata
        .pointer("/bick/roles")
        .map(|value| serde_json::from_value(value.clone()))
        .transpose()
        .map_err(|error| io::Error::other(format!("workspace.metadata.bick.roles: {error}")))?
        .unwrap_or_default();
    let file_roles = read_role_file(&workspace.workspace_root)?;
    for (origin, roles) in [
        ("workspace.metadata.bick.roles", &workspace_roles),
        (ROLE_FILE, &file_roles),
        (DISCOVERY_ROLE_FILE, discovery_roles),
    ] {
        for name in roles.keys() {
            if !workspace
                .packages
                .iter()
                .any(|package| package.name == *name)
            {
                return Err(io::Error::other(format!(
                    "{origin} names a package outside the workspace: {name}"
                ))
                .into());
            }
        }
    }
    let mut report = Report {
        workspace: workspace.workspace_root,
        member_manifests: BTreeMap::new(),
        external_path_edges: Vec::new(),
        assigned: Vec::new(),
        internal_normal_edges: 0,
        longest_internal_normal_chain: None,
        longest_internal_normal_chain_packages: None,
        rust_files_scanned: 0,
        findings: Vec::new(),
    };
    for package in &workspace.packages {
        let package_role: Option<Role> = package
            .metadata
            .pointer("/bick/role")
            .map(|value| serde_json::from_value(value.clone()))
            .transpose()
            .map_err(|_| {
                io::Error::other(format!(
                "{}: package.metadata.bick.role must be binary, implementation, contract, or kit",
                package.name
            ))
            })?;
        let workspace_role = workspace_roles.get(&package.name).copied();
        if let (Some(package_role), Some(workspace_role)) = (package_role, workspace_role) {
            if package_role != workspace_role {
                return Err(io::Error::other(format!(
                    "{}: package and workspace BICK role declarations conflict",
                    package.name
                ))
                .into());
            }
        }
        let manifest_role = package_role.or(workspace_role);
        let file_role = file_roles.get(&package.name).copied();
        if let (Some(manifest_role), Some(file_role)) = (manifest_role, file_role) {
            if manifest_role != file_role {
                return Err(io::Error::other(format!(
                    "{}: Cargo BICK role declaration conflicts with {ROLE_FILE}",
                    package.name
                ))
                .into());
            }
        }
        let local_role = manifest_role.or(file_role);
        let discovery_role = discovery_roles.get(&package.name).copied();
        if let (Some(local_role), Some(discovery_role)) = (local_role, discovery_role) {
            if local_role != discovery_role {
                return Err(io::Error::other(format!(
                    "{}: local BICK role declaration conflicts with {DISCOVERY_ROLE_FILE}",
                    package.name
                ))
                .into());
            }
        }
        let configured = local_role.or(discovery_role);
        let (role, role_basis) = match (package_role, workspace_role, file_role, discovery_role) {
            (Some(role), _, _, _) => (role, "declared in package.metadata.bick.role"),
            (None, Some(role), _, _) => (role, "declared in workspace.metadata.bick.roles"),
            (None, None, Some(role), _) => (role, "declared in bick-roles.json"),
            (None, None, None, Some(role)) => (role, "declared in bick-discovery-roles.json"),
            (None, None, None, None) => {
                report.findings.push(Finding {
                    code: "undeclared-role",
                    package: package.name.clone(),
                    subject: package
                        .manifest_path
                        .strip_prefix(&report.workspace)
                        .unwrap_or(&package.manifest_path)
                        .to_string_lossy()
                        .into_owned(),
                    recommendation:
                        "Review the inferred role and declare package.metadata.bick.role. \
                        Use workspace metadata or bick-roles.json for frozen manifests.",
                    blocking: true,
                    dependency: None,
                });
                inferred_role(package)
            }
        };
        if role == Role::Binary
            && !package.targets.iter().any(|target| {
                target
                    .kind
                    .iter()
                    .any(|kind| matches!(kind.as_str(), "bin" | "cdylib"))
            })
        {
            report.findings.push(Finding {
                code: "binary-without-runtime-target",
                package: package.name.clone(),
                subject: package
                    .manifest_path
                    .strip_prefix(&report.workspace)
                    .unwrap_or(&package.manifest_path)
                    .display()
                    .to_string(),
                recommendation: "Confirm where this package is entered at runtime. If it only provides a Rust library API, review an implementation, contract, or kit role. If a host supplies the entry point, record which host composes it.",
                blocking: false,
                dependency: None,
            });
        }
        report.assigned.push(Assignment {
            package: package.name.clone(),
            role,
            declared: configured.is_some(),
            role_basis,
            internal_normal_dependencies: 0,
            internal_dev_dependencies: BTreeSet::new(),
            internal_build_dependencies: BTreeSet::new(),
        });
    }
    let by_dir: BTreeMap<_, _> = workspace
        .packages
        .iter()
        .zip(&report.assigned)
        .map(|(package, role)| {
            Ok((
                package.manifest_path.parent().unwrap().canonicalize()?,
                (package.name.as_str(), role.role, role.declared),
            ))
        })
        .collect::<io::Result<_>>()?;
    let mut graph = BTreeMap::<&str, Vec<&str>>::new();
    let mut consumer_requests = BTreeMap::<&str, BTreeSet<ConsumerFeatureRequest>>::new();
    for (source_index, (package, assignment)) in workspace
        .packages
        .iter()
        .zip(&mut report.assigned)
        .enumerate()
    {
        if let Ok(manifest) = package.manifest_path.canonicalize() {
            report.member_manifests.insert(manifest, source_index);
        }
        let mut internal = BTreeMap::<_, BTreeSet<_>>::new();
        let mut external_paths = BTreeSet::new();
        let mut external_git = BTreeSet::new();
        for dependency in &package.dependencies {
            let kind = dependency.kind.as_deref();
            let Some(path) = &dependency.path else {
                if kind.is_none()
                    && dependency
                        .source
                        .as_deref()
                        .is_some_and(|source| source.starts_with("git+"))
                {
                    external_git.insert(&dependency.name);
                }
                continue;
            };
            let canonical_path = path.canonicalize().unwrap_or_else(|_| path.clone());
            if let Some(member) = by_dir.get(&canonical_path) {
                match kind {
                    None => {
                        let key = dependency.rename.as_ref().unwrap_or(&dependency.name);
                        consumer_requests.entry(member.0).or_default().insert(
                            ConsumerFeatureRequest {
                                package: package.name.clone(),
                                manifest_key: key.clone(),
                                target: dependency.target.clone(),
                                optional: dependency.optional,
                                uses_default_features: dependency
                                    .uses_default_features
                                    .unwrap_or(true),
                                features: dependency.features.clone(),
                            },
                        );
                        let direct = if dependency.optional {
                            direct_activation_features(package, key)
                        } else {
                            BTreeSet::new()
                        };
                        let indirect = indirect_activation_features(package, &direct);
                        let local_default_activation_path = dependency
                            .optional
                            .then(|| local_default_activation_path(package, key))
                            .flatten();
                        let activated_by_local_default = dependency
                            .optional
                            .then_some(local_default_activation_path.is_some());
                        internal
                            .entry(*member)
                            .or_default()
                            .insert(DependencyDeclaration {
                                manifest_key: key.clone(),
                                target: dependency.target.clone(),
                                optional: dependency.optional,
                                activated_by_local_default,
                                local_default_activation_path,
                                indirect_activation_features: indirect,
                                direct_activation_features: direct,
                            });
                    }
                    Some("dev") => {
                        assignment
                            .internal_dev_dependencies
                            .insert(member.0.to_owned());
                    }
                    Some("build") => {
                        assignment
                            .internal_build_dependencies
                            .insert(member.0.to_owned());
                    }
                    _ => {}
                }
            } else if kind.is_none() {
                external_paths.insert((&dependency.name, path));
            }
        }
        for (name, path) in external_paths {
            let manifest = path.join("Cargo.toml");
            if let Ok(target_manifest) = manifest.canonicalize() {
                report.external_path_edges.push(ExternalPathEdge {
                    source_index,
                    target_manifest,
                    target_package: name.clone(),
                });
            }
            let manifest = manifest
                .strip_prefix(&report.workspace)
                .unwrap_or(&manifest);
            report.findings.push(Finding {
                code: "external-path-dependency",
                package: package.name.clone(),
                subject: format!("{name} at {}", manifest.display()),
                recommendation: "Review the dependency in its owning workspace. This production path edge is outside the current workspace's role checks and chain depth.",
                blocking: false,
                dependency: None,
            });
        }
        for name in external_git {
            report.findings.push(Finding {
                code: "external-git-dependency",
                package: package.name.clone(),
                subject: name.clone(),
                recommendation: "Review the revision selected by Cargo.lock in the dependency's owning workspace. Git dependencies are outside this workspace's role checks and chain depth.",
                blocking: false,
                dependency: None,
            });
        }
        graph.insert(
            package.name.as_str(),
            internal.keys().map(|edge| edge.0).collect(),
        );
        assignment.internal_normal_dependencies = internal.len();
        report.internal_normal_edges += internal.len();
        let source_manifest = package
            .manifest_path
            .strip_prefix(&report.workspace)
            .unwrap_or(&package.manifest_path)
            .to_string_lossy();
        let edge_findings_start = report.findings.len();
        for ((name, role, declared), declarations) in internal {
            if !assignment.role.allows(role) {
                let recommendation = match (assignment.role, role) {
                    (_, Role::Binary) => {
                        "Extract reusable behavior into an implementation and keep entry-point wiring in the binary."
                    }
                    (Role::Implementation, Role::Implementation) => {
                        "Check source, enabled features, and targets before refactoring. Remove an unused declaration or move test- and example-only use to dev-dependencies. If the caller only reads values already available at the entry point, pass those values directly. Check public signatures before narrowing the input. For shared data types, consider moving ownership to their shared crate and re-exporting them from the original API. For shared behavior, define a contract and wire both implementations in the binary."
                    }
                    (Role::Kit, Role::Kit) => {
                        "Check which kernel owns the behavior. If it directly uses the target kit's primitives and fits its scope, move it there and have callers use that kit directly. Keep the old public path through a re-export from its original implementation when needed. If the behavior combines distinct kits, compose them in an implementation."
                    }
                    (Role::Kit, _) => {
                        "Remove workspace dependencies from the kit, or classify it as an implementation if it owns behavior."
                    }
                    (Role::Contract, _) => {
                        "Move behavior to an implementation. Keep the contract focused on interfaces and shared types."
                    }
                    _ => {
                        "Review the role declarations and move cross-component wiring into the binary."
                    }
                };
                report.findings.push(Finding {
                    code: "disallowed-dependency",
                    package: package.name.clone(),
                    subject: format!(
                        "{}: {:?} ({}) -> {name} ({role:?}, {})",
                        source_manifest,
                        assignment.role,
                        if assignment.declared {
                            "declared"
                        } else {
                            "inferred"
                        },
                        if declared { "declared" } else { "inferred" },
                    ),
                    recommendation,
                    blocking: assignment.declared && declared,
                    dependency: Some(DependencyEvidence {
                        source_manifest: source_manifest.to_string(),
                        source_role: assignment.role,
                        source_role_declared: assignment.declared,
                        target_package: name.to_string(),
                        target_role: role,
                        target_role_declared: declared,
                        declarations,
                        source_consumer_feature_requests: BTreeSet::new(),
                        target_internal_normal_dependencies: Vec::new(),
                        possible_public_reexports: BTreeSet::new(),
                        possible_source_references: BTreeSet::new(),
                        possible_binary_root_references: BTreeSet::new(),
                        possible_binary_module_references: BTreeSet::new(),
                        possible_library_references: BTreeSet::new(),
                        possible_test_only_references: BTreeSet::new(),
                        possible_reexport_only_references: BTreeSet::new(),
                        possible_other_production_references: BTreeSet::new(),
                        possible_other_production_locations: BTreeMap::new(),
                        composition_boundary_hint: None,
                    }),
                });
            }
        }
        let edge_findings_end = report.findings.len();
        let mut paths = BTreeSet::new();
        let src = package.manifest_path.parent().unwrap().join("src");
        if src.is_dir() && !fs::symlink_metadata(&src)?.file_type().is_symlink() {
            source_files(&src, &mut paths)?;
        }
        paths.extend(
            package
                .targets
                .iter()
                .filter(|target| {
                    is_library_target(target) || target.kind.iter().any(|kind| kind == "bin")
                })
                .map(|target| target.src_path.clone()),
        );
        let target_roots: BTreeSet<_> = package
            .targets
            .iter()
            .map(|target| target.src_path.as_path())
            .collect();
        let mut module_sites = ModuleSites::default();
        let mut modules = BTreeMap::new();
        let sources = paths
            .into_iter()
            .map(|path| {
                let file = syn::parse_file(&fs::read_to_string(&path)?);
                if edge_findings_start != edge_findings_end {
                    if let Ok(file) = &file {
                        let module = ModuleFile::scan(&path, file);
                        let sites = if target_roots.contains(path.as_path()) {
                            &module.owned_directory
                        } else {
                            &module.regular
                        };
                        module_sites.test.extend(sites.test.iter().cloned());
                        module_sites
                            .production
                            .extend(sites.production.iter().cloned());
                        module_sites.explicit.extend(sites.explicit.iter().cloned());
                        modules.insert(module_key(&path), module);
                    }
                }
                Ok((path, file))
            })
            .collect::<io::Result<Vec<_>>>()?;
        let binary_roots = package
            .targets
            .iter()
            .filter(|target| target.kind.iter().any(|kind| kind == "bin"))
            .map(|target| target.src_path.as_path());
        let library_roots = package
            .targets
            .iter()
            .filter(|target| is_library_target(target))
            .map(|target| target.src_path.as_path());
        let binary_modules = reachable_modules(binary_roots, &modules);
        let library_modules = reachable_modules(library_roots, &modules);
        for (path, file) in sources {
            let relative = path
                .strip_prefix(&report.workspace)
                .unwrap_or(&path)
                .display();
            let Ok(file) = file else {
                report.findings.push(Finding {
                    code: "source-not-parsed",
                    package: package.name.clone(),
                    subject: relative.to_string(),
                    recommendation: "Review this source file manually for boundary declarations.",
                    blocking: false,
                    dependency: None,
                });
                continue;
            };
            report.rust_files_scanned += 1;
            if edge_findings_start != edge_findings_end {
                let mut references = SourceReferences {
                    in_test: !target_roots.contains(path.as_path())
                        && module_sites.test_only(&path),
                    ..Default::default()
                };
                syn::visit::Visit::visit_file(&mut references, &file);
                let is_binary_root = package.targets.iter().any(|target| {
                    target.src_path == path && target.kind.iter().any(|kind| kind == "bin")
                });
                let key = module_key(&path);
                let in_binary = binary_modules.contains(&key);
                let in_library = library_modules.contains(&key);
                for finding in &mut report.findings[edge_findings_start..edge_findings_end] {
                    let Some(edge) = &mut finding.dependency else {
                        continue;
                    };
                    let aliases = || {
                        edge.declarations
                            .iter()
                            .map(|declaration| declaration.manifest_key.replace('-', "_"))
                    };
                    if aliases().any(|name| references.production_reexports.contains(&name)) {
                        edge.possible_public_reexports.insert(relative.to_string());
                    }
                    if aliases().any(|name| references.all.contains(&name)) {
                        let locations = aliases()
                            .filter_map(|name| references.other_production_candidates.get(&name))
                            .flatten()
                            .copied()
                            .collect::<BTreeSet<_>>();
                        if !aliases().any(|name| references.production_candidates.contains(&name)) {
                            edge.possible_test_only_references
                                .insert(relative.to_string());
                        } else if !locations.is_empty() {
                            edge.possible_other_production_references
                                .insert(relative.to_string());
                            edge.possible_other_production_locations
                                .insert(relative.to_string(), locations);
                        } else {
                            edge.possible_reexport_only_references
                                .insert(relative.to_string());
                        }
                        if aliases().any(|name| references.production_candidates.contains(&name)) {
                            if is_binary_root {
                                edge.possible_binary_root_references
                                    .insert(relative.to_string());
                            } else if in_binary {
                                edge.possible_binary_module_references
                                    .insert(relative.to_string());
                            }
                            if in_library {
                                edge.possible_library_references
                                    .insert(relative.to_string());
                            }
                        }
                        edge.possible_source_references.insert(relative.to_string());
                    }
                }
            }
            if package.targets.iter().any(|target| {
                target.src_path == path
                    && target
                        .kind
                        .iter()
                        .any(|kind| matches!(kind.as_str(), "lib" | "rlib"))
            }) && is_reexport_only(&file.items)
            {
                report.findings.push(Finding {
                    code: "reexport-only-library",
                    package: package.name.clone(),
                    subject: relative.to_string(),
                    recommendation: "Check whether the library preserves an existing import path. Point new callers at the owning crate. Keep the re-exports while that path is supported, and plan a caller migration before removing it.",
                    blocking: false,
                    dependency: None,
                });
            }
            if assignment.role == Role::Contract {
                continue;
            }
            let mut names = Vec::new();
            candidates(&file.items, &mut names);
            for name in names {
                report.findings.push(Finding {
                    code: "contract-candidate",
                    package: package.name.clone(),
                    subject: format!("{relative}: {name}"),
                    recommendation: "If this crosses implementations or adapters, move it to a contract crate. Keep implementation-local interfaces with their owner.",
                    blocking: false,
                    dependency: None,
                });
            }
        }
    }
    for finding in &mut report.findings {
        let Some(dependency) = &mut finding.dependency else {
            continue;
        };
        if dependency
            .declarations
            .iter()
            .any(|declaration| declaration.optional)
        {
            if let Some(requests) = consumer_requests.get(finding.package.as_str()) {
                dependency
                    .source_consumer_feature_requests
                    .clone_from(requests);
            }
        }
        if dependency.source_role == Role::Implementation
            && dependency.target_role == Role::Implementation
        {
            dependency.target_internal_normal_dependencies = graph
                [dependency.target_package.as_str()]
            .iter()
            .map(|name| (*name).to_owned())
            .collect();
            let binary_only = dependency
                .possible_binary_root_references
                .union(&dependency.possible_binary_module_references)
                .filter(|path| !dependency.possible_library_references.contains(*path))
                .cloned()
                .collect();
            dependency.composition_boundary_hint = composition_boundary_hint(
                &binary_only,
                dependency
                    .possible_other_production_references
                    .union(&dependency.possible_reexport_only_references),
            );
        }
    }
    for package in &workspace.packages {
        if let Some((subject, recommendation)) = mixed_target_evidence(package, &graph) {
            report.findings.push(Finding {
                code: "mixed-native-targets",
                package: package.name.clone(),
                subject,
                recommendation,
                blocking: false,
                dependency: None,
            });
        }
    }
    if let Some(chain) = longest_chain(&graph) {
        report.longest_internal_normal_chain = Some(chain.len());
        report.longest_internal_normal_chain_packages =
            Some(chain.into_iter().map(str::to_owned).collect());
    }
    Ok(report)
}

fn composition_boundary_hint<'a>(
    binary_only: &BTreeSet<String>,
    mut production_paths: impl Iterator<Item = &'a String>,
) -> Option<&'static str> {
    if binary_only.is_empty() {
        return None;
    }
    if production_paths.any(|path| !binary_only.contains(path)) {
        Some("Check the source references outside binary-only modules before moving the dependency. Pass shared values or operations through a contract, and account for public compatibility imports.")
    } else {
        Some("The scan found production references only in Cargo binaries and their modules. Verify target and feature reachability, then consider moving the dependency into a dedicated binary package.")
    }
}

fn mixed_target_evidence(
    package: &Package,
    graph: &BTreeMap<&str, Vec<&str>>,
) -> Option<(String, &'static str)> {
    let mut binaries = BTreeSet::new();
    let mut libraries = BTreeSet::new();
    for target in &package.targets {
        if target.kind.iter().any(|kind| kind == "bin") {
            let label = if target.required_features.is_empty() {
                target.name.clone()
            } else {
                format!(
                    "{} (requires {})",
                    target.name,
                    target.required_features.join(", ")
                )
            };
            binaries.insert(label);
        } else if is_library_target(target) {
            libraries.insert(format!(
                "{} ({})",
                target.name,
                target.crate_types.join(", ")
            ));
        }
    }
    if binaries.is_empty() || libraries.is_empty() {
        return None;
    }

    let package = package.name.as_str();
    let consumers: Vec<_> = graph
        .iter()
        .filter(|(source, targets)| **source != package && targets.contains(&package))
        .map(|(&source, _)| source)
        .collect();
    let targets = format!(
        "Cargo binaries: {}; libraries: {}",
        binaries.into_iter().collect::<Vec<_>>().join(", "),
        libraries.into_iter().collect::<Vec<_>>().join(", ")
    );
    Some(if consumers.is_empty() {
        (
            format!("{targets}; no workspace production package declares a dependency on it"),
            "Review published and cross-workspace callers. If the library only supports its colocated entry point and tests, keep the wiring local.",
        )
    } else {
        (
            format!("{targets}; workspace production dependents: {}", consumers.join(", ")),
            "Inspect the named callers. Give reusable APIs a library owner and compose that library from the entry point.",
        )
    })
}

fn longest_chain<'a>(graph: &BTreeMap<&'a str, Vec<&'a str>>) -> Option<Vec<&'a str>> {
    let mut dependents = BTreeMap::<_, Vec<_>>::new();
    let mut remaining = BTreeMap::new();
    let mut depth = BTreeMap::new();
    let mut next_dependency = BTreeMap::new();
    let mut ready = Vec::new();
    for (&name, dependencies) in graph {
        remaining.insert(name, dependencies.len());
        depth.insert(name, 1);
        if dependencies.is_empty() {
            ready.push(name);
        }
        for &dependency in dependencies {
            dependents.entry(dependency).or_default().push(name);
        }
    }
    let mut processed = 0;
    let mut longest = None;
    while let Some(name) = ready.pop() {
        processed += 1;
        let length = depth[name];
        if longest.is_none_or(|best| length > depth[best]) {
            longest = Some(name);
        }
        for &dependent in dependents.get(name).into_iter().flatten() {
            let dependent_depth = depth.get_mut(dependent).expect("workspace package");
            if length + 1 > *dependent_depth {
                *dependent_depth = length + 1;
                next_dependency.insert(dependent, name);
            }
            let count = remaining.get_mut(dependent).expect("workspace package");
            *count -= 1;
            if *count == 0 {
                ready.push(dependent);
            }
        }
    }
    if processed != graph.len() {
        return None;
    }
    Some(std::iter::successors(longest, |name| next_dependency.get(name).copied()).collect())
}

fn report_for(
    path: &Path,
    discovery_roles: &BTreeMap<String, Role>,
) -> Result<Report, Box<dyn Error>> {
    let path = std::path::absolute(path)?;
    let path = if path.is_dir() {
        path.join("Cargo.toml")
    } else {
        path
    };
    let output = Command::new("cargo")
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--offline",
            "--manifest-path",
        ])
        .arg(path)
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
        .into());
    }
    analyze(serde_json::from_slice(&output.stdout)?, discovery_roles)
}

pub(super) fn run(path: &Path, json: bool, enforce: bool) -> Result<u8, Box<dyn Error>> {
    let report = report_for(path, &BTreeMap::new())?;
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        print_report(&report);
    }
    Ok(u8::from(enforce && has_blockers(&report)))
}

fn has_blockers(report: &Report) -> bool {
    report.findings.iter().any(|finding| finding.blocking)
}

#[derive(Serialize)]
struct DiscoveryIssue {
    manifest: PathBuf,
    error: String,
}

#[derive(Serialize)]
struct DiscoveryReport {
    summary: DiscoverySummary,
    workspaces: Vec<Report>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    cross_workspace_edges: Vec<CrossWorkspaceEdge>,
    errors: Vec<DiscoveryIssue>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    excluded_manifests: BTreeSet<PathBuf>,
}

#[derive(Default, Serialize)]
struct DiscoverySummary {
    audited_workspaces: usize,
    blocked_workspaces: usize,
    blocking_findings: usize,
    discovery_errors: usize,
    cross_workspace_edges_to_review: usize,
}

#[derive(Serialize)]
struct CrossWorkspaceEdge {
    source_workspace: PathBuf,
    source_package: String,
    source_role: Role,
    source_role_declared: bool,
    target_workspace: PathBuf,
    target_package: String,
    target_role: Role,
    target_role_declared: bool,
    allowed_by_role: bool,
}

fn cross_workspace_edges(reports: &[Report]) -> Vec<CrossWorkspaceEdge> {
    let mut targets = BTreeMap::new();
    for report in reports {
        for (manifest, &index) in &report.member_manifests {
            targets.insert(manifest, (report, &report.assigned[index]));
        }
    }
    let mut edges = Vec::new();
    for report in reports {
        for edge in &report.external_path_edges {
            let Some((target_report, target)) = targets.get(&edge.target_manifest) else {
                continue;
            };
            if report.workspace == target_report.workspace || edge.target_package != target.package
            {
                continue;
            }
            let source = &report.assigned[edge.source_index];
            edges.push(CrossWorkspaceEdge {
                source_workspace: report.workspace.clone(),
                source_package: source.package.clone(),
                source_role: source.role,
                source_role_declared: source.declared,
                target_workspace: target_report.workspace.clone(),
                target_package: target.package.clone(),
                target_role: target.role,
                target_role_declared: target.declared,
                allowed_by_role: source.role.allows(target.role),
            });
        }
    }
    edges
}

fn locate_workspace(manifest: &Path) -> Result<PathBuf, Box<dyn Error>> {
    #[derive(Deserialize)]
    struct LocatedManifest {
        root: PathBuf,
    }
    let output = Command::new("cargo")
        .args(["locate-project", "--workspace", "--manifest-path"])
        .arg(manifest)
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr).trim()).into());
    }
    let located: LocatedManifest = serde_json::from_slice(&output.stdout)?;
    Ok(located.root.canonicalize()?)
}

pub(super) fn discover(
    root: &Path,
    json: bool,
    enforce: bool,
    exclusions: &[&Path],
) -> Result<u8, Box<dyn Error>> {
    let root = root.canonicalize()?;
    let files = Command::new("git")
        .arg("-C")
        .arg(&root)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--",
            "Cargo.toml",
            ":(glob)**/Cargo.toml",
        ])
        .output()?;
    if !files.status.success() {
        return Err(io::Error::other(format!(
            "workspace discovery requires a Git checkout: {}",
            String::from_utf8_lossy(&files.stderr).trim()
        ))
        .into());
    }
    let manifests = std::str::from_utf8(&files.stdout)?;
    if manifests.is_empty() {
        return Err(
            io::Error::other("no tracked Cargo.toml files under the discovery directory").into(),
        );
    }

    let manifests: BTreeSet<_> = manifests
        .split_terminator('\0')
        .map(PathBuf::from)
        .collect();
    let mut excluded_manifests = BTreeSet::new();
    for exclusion in exclusions {
        if exclusion.components().next().is_none()
            || !exclusion
                .components()
                .all(|part| matches!(part, std::path::Component::Normal(_)))
        {
            eprintln!(
                "discovery exclusion must be a relative path within the checkout: {}",
                exclusion.display()
            );
            return Ok(2);
        }
        let mut matches = manifests
            .iter()
            .filter(|path| path.starts_with(exclusion))
            .peekable();
        if matches.peek().is_none() {
            eprintln!(
                "discovery exclusion matched no tracked manifests: {}",
                exclusion.display()
            );
            return Ok(2);
        }
        excluded_manifests.extend(matches.cloned());
    }

    let mut roots = BTreeSet::new();
    let mut errors = Vec::new();
    for relative in manifests.difference(&excluded_manifests) {
        let manifest = root.join(relative);
        match locate_workspace(&manifest) {
            Ok(workspace) => {
                roots.insert(workspace);
            }
            Err(error) => errors.push(DiscoveryIssue {
                manifest,
                error: error.to_string(),
            }),
        }
    }
    if roots.is_empty() && errors.is_empty() {
        eprintln!("discovery exclusions removed every tracked Cargo manifest");
        return Ok(2);
    }
    let mut result = DiscoveryReport {
        summary: DiscoverySummary::default(),
        workspaces: Vec::new(),
        cross_workspace_edges: Vec::new(),
        errors,
        excluded_manifests,
    };
    let mut discovery_roles = read_discovery_roles(&root)?;
    for excluded in &result.excluded_manifests {
        if !roots.contains(&root.join(excluded)) {
            discovery_roles.remove(excluded);
        }
    }
    for manifest in roots {
        let roles = manifest
            .strip_prefix(&root)
            .ok()
            .and_then(|relative| discovery_roles.remove(relative))
            .unwrap_or_default();
        match report_for(&manifest, &roles) {
            Ok(report) => result.workspaces.push(report),
            Err(error) => result.errors.push(DiscoveryIssue {
                manifest,
                error: error.to_string(),
            }),
        }
    }
    for manifest in discovery_roles.into_keys() {
        result.errors.push(DiscoveryIssue {
            manifest: root.join(&manifest),
            error: format!("{DISCOVERY_ROLE_FILE} entry did not match a discovered workspace root"),
        });
    }
    result.cross_workspace_edges = cross_workspace_edges(&result.workspaces);
    result.summary = DiscoverySummary {
        audited_workspaces: result.workspaces.len(),
        blocked_workspaces: result
            .workspaces
            .iter()
            .filter(|report| has_blockers(report))
            .count(),
        blocking_findings: result
            .workspaces
            .iter()
            .flat_map(|report| &report.findings)
            .filter(|finding| finding.blocking)
            .count(),
        discovery_errors: result.errors.len(),
        cross_workspace_edges_to_review: result
            .cross_workspace_edges
            .iter()
            .filter(|edge| !edge.allowed_by_role)
            .count(),
    };
    if json {
        println!("{}", serde_json::to_string_pretty(&result)?);
    } else {
        for report in &result.workspaces {
            println!("Workspace: {}", report.workspace.display());
            print_report(report);
        }
        for edge in &result.cross_workspace_edges {
            println!(
                "[cross-workspace-path] {} ({:?}, {}) -> {} ({:?}, {}): {}",
                edge.source_package,
                edge.source_role,
                if edge.source_role_declared {
                    "declared"
                } else {
                    "inferred"
                },
                edge.target_package,
                edge.target_role,
                if edge.target_role_declared {
                    "declared"
                } else {
                    "inferred"
                },
                if edge.allowed_by_role {
                    "allowed by roles"
                } else {
                    "review role boundary"
                }
            );
            println!("  Source workspace: {}", edge.source_workspace.display());
            println!("  Target workspace: {}", edge.target_workspace.display());
        }
        for path in &result.excluded_manifests {
            println!("Excluded manifest: {}", path.display());
        }
        for issue in &result.errors {
            eprintln!("{}: {}", issue.manifest.display(), issue.error);
        }
    }
    if !json {
        let summary = &result.summary;
        println!(
            "BICK discovery audited {} workspaces. {} blocking findings across {} workspaces, {} discovery errors, and {} cross-workspace edges to review.",
            summary.audited_workspaces,
            summary.blocking_findings,
            summary.blocked_workspaces,
            summary.discovery_errors,
            summary.cross_workspace_edges_to_review,
        );
    }
    if result.summary.discovery_errors > 0 {
        return Ok(2);
    }
    Ok(u8::from(enforce && result.summary.blocked_workspaces > 0))
}

fn print_report(report: &Report) {
    println!(
        "BICK checked {} packages, {} declared internal normal edges, and {} Rust files.",
        report.assigned.len(),
        report.internal_normal_edges,
        report.rust_files_scanned
    );
    match report.longest_internal_normal_chain {
            Some(length) => {
                println!("Longest internal normal dependency chain: {length} packages.");
                if let Some(chain) = &report.longest_internal_normal_chain_packages {
                    println!("  {}", chain.join(" -> "));
                }
            }
            None => println!(
                "Longest internal normal dependency chain is undefined: the combined graph contains a cycle."
            ),
        }
    for assignment in &report.assigned {
        println!(
            "{}: {:?} ({}), {} internal normal dependencies",
            assignment.package,
            assignment.role,
            assignment.role_basis,
            assignment.internal_normal_dependencies
        );
        for (kind, dependencies) in [
            ("dev", &assignment.internal_dev_dependencies),
            ("build", &assignment.internal_build_dependencies),
        ] {
            if !dependencies.is_empty() {
                let names: Vec<_> = dependencies.iter().map(String::as_str).collect();
                println!("  Internal {kind} dependencies: {}", names.join(", "));
            }
        }
    }
    for finding in &report.findings {
        println!(
            "[{}] {}: {}",
            finding.code, finding.package, finding.subject
        );
        if let Some(dependency) = &finding.dependency {
            for declaration in &dependency.declarations {
                println!(
                    "  Declaration: {} ({}, {})",
                    declaration.manifest_key,
                    declaration.target.as_deref().unwrap_or("all targets"),
                    if declaration.optional {
                        "optional"
                    } else {
                        "required"
                    },
                );
                if let Some(active) = declaration.activated_by_local_default {
                    println!(
                        "    Activated by the declaring package's default feature: {}",
                        if active { "yes" } else { "no" },
                    );
                }
                if let Some(path) = &declaration.local_default_activation_path {
                    println!("    Local default activation path: {}", path.join(" -> "));
                }
                if !declaration.direct_activation_features.is_empty() {
                    println!(
                        "    Direct activation features: {}",
                        declaration
                            .direct_activation_features
                            .iter()
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                }
                if !declaration.indirect_activation_features.is_empty() {
                    println!(
                        "    Indirect activation features: {}",
                        declaration
                            .indirect_activation_features
                            .iter()
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                }
            }
        }
        if let Some(dependency) = &finding.dependency {
            for request in &dependency.source_consumer_feature_requests {
                let default = if request.uses_default_features {
                    "enabled"
                } else {
                    "disabled"
                };
                let optionality = if request.optional {
                    "optional"
                } else {
                    "required"
                };
                let features = if request.features.is_empty() {
                    "none".to_owned()
                } else {
                    request
                        .features
                        .iter()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                println!(
                    "  Workspace consumer {} via {} ({}, {}): default features {default}; explicit features {features}",
                    request.package,
                    request.manifest_key,
                    request.target.as_deref().unwrap_or("all targets"),
                    optionality,
                );
            }
            if !dependency.target_internal_normal_dependencies.is_empty() {
                println!(
                    "  {} depends on {}. A kit cannot have internal production dependencies.",
                    dependency.target_package,
                    dependency.target_internal_normal_dependencies.join(", ")
                );
            }
            for path in &dependency.possible_source_references {
                let target_note = if dependency.possible_binary_root_references.contains(path) {
                    " (Cargo binary entry point)"
                } else if dependency.possible_binary_module_references.contains(path) {
                    " (reachable from a Cargo binary)"
                } else {
                    ""
                };
                let library_note = if dependency.possible_library_references.contains(path) {
                    " (reachable from a Cargo library)"
                } else {
                    ""
                };
                let target_note = format!("{target_note}{library_note}");
                if dependency.possible_test_only_references.contains(path) {
                    println!("      Possible test-only source reference: {path}");
                } else if dependency.possible_reexport_only_references.contains(path) {
                    println!(
                        "      Possible re-export-only production reference: {path}{target_note}"
                    );
                } else {
                    println!("      Possible production reference beyond re-exports: {path}{target_note}");
                    if let Some(locations) =
                        dependency.possible_other_production_locations.get(path)
                    {
                        let positions = locations
                            .iter()
                            .map(|location| format!("{}:{}", location.line, location.column))
                            .collect::<Vec<_>>()
                            .join(", ");
                        println!(
                            "        {} locations (line:column): {positions}",
                            locations.len()
                        );
                    }
                }
            }
            if let Some(hint) = dependency.composition_boundary_hint {
                println!("  {hint}");
            }
            if !dependency.possible_public_reexports.is_empty() {
                for path in &dependency.possible_public_reexports {
                    println!("  Possible public re-export: {path}");
                }
                println!("  Check whether downstream callers rely on the old import path. Move callers to the owning crate before removing a supported re-export.");
            }
        }
        println!("  {}", finding.recommendation);
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn collects_public_import_roots_in_groups_and_inline_modules() {
        let file = syn::parse_file(
            r#"
            pub use {renamed::Thing, other::{Thing, Item}};
            mod nested { pub use ::third::Kind as Alias; }
            pub(crate) use restricted::Type;
            use private::Type;
            pub extern crate exposed as compatibility;
            #[cfg(test)] pub use fixture::OnlyForTests;
            #[cfg(test)] mod fixtures { pub use nested_fixture::OnlyForTests; }
            "#,
        )
        .unwrap();
        let mut references = SourceReferences::default();
        syn::visit::Visit::visit_file(&mut references, &file);
        assert_eq!(
            references.production_reexports,
            BTreeSet::from([
                "exposed".into(),
                "other".into(),
                "renamed".into(),
                "third".into()
            ])
        );
        assert!(references.all.contains("fixture"));
        assert!(references.all.contains("nested_fixture"));
    }

    use super::*;

    fn analyze(workspace: Workspace) -> Result<Report, Box<dyn Error>> {
        super::analyze(workspace, &BTreeMap::new())
    }

    #[test]
    fn validates_workspace_member_role_declarations() {
        let root = std::env::temp_dir();
        let workspace = |name: &str, local: serde_json::Value, role: &str| Workspace {
            workspace_root: root.clone(),
            packages: vec![serde_json::from_value(serde_json::json!({
                "name": "frozen",
                "manifest_path": root.join("Cargo.toml"),
                "metadata": local,
                "targets": [],
                "dependencies": []
            }))
            .unwrap()],
            metadata: serde_json::json!({"bick": {"roles": {(name): role}}}),
        };
        let report = analyze(workspace("frozen", serde_json::Value::Null, "kit")).unwrap();
        assert!(report.assigned[0].declared);
        assert_eq!(report.assigned[0].role, Role::Kit);
        assert_eq!(
            report.assigned[0].role_basis,
            "declared in workspace.metadata.bick.roles"
        );
        assert!(report.findings.is_empty());

        let mut undeclared = workspace("frozen", serde_json::Value::Null, "kit");
        undeclared.metadata = serde_json::Value::Null;
        let roles = BTreeMap::from([("frozen".to_owned(), Role::Contract)]);
        let report = super::analyze(undeclared, &roles).unwrap();
        assert_eq!(report.assigned[0].role, Role::Contract);
        assert_eq!(
            report.assigned[0].role_basis,
            "declared in bick-discovery-roles.json"
        );
        let conflicting = workspace("frozen", serde_json::Value::Null, "kit");
        let error = super::analyze(conflicting, &roles).err().unwrap();
        assert!(error
            .to_string()
            .contains("conflicts with bick-discovery-roles.json"));

        let local = serde_json::json!({"bick": {"role": "implementation"}});
        assert!(analyze(workspace("frozen", local, "kit"))
            .err()
            .unwrap()
            .to_string()
            .contains("conflict"));
        assert!(analyze(workspace("stale", serde_json::Value::Null, "kit"))
            .err()
            .unwrap()
            .to_string()
            .contains("outside the workspace"));
        assert!(
            analyze(workspace("frozen", serde_json::Value::Null, "invalid"))
                .err()
                .unwrap()
                .to_string()
                .contains("workspace.metadata.bick.roles")
        );
    }

    #[test]
    fn recognizes_test_module_files_and_preserves_possible_production_mounts() {
        let mut sites = ModuleSites::default();
        let parent = syn::parse_file(
            r#"
            #[cfg(test)] mod tests;
            #[cfg(all(test, feature = "fixture"))] mod helpers;
            #[cfg(test)] #[path = "fixture.rs"] mod fixture;
            #[cfg_attr(feature = "alternate", path = "fixture.rs")] mod production;
            mod nested { #[cfg(test)] mod tests; }
            "#,
        )
        .unwrap();
        sites.scan(Path::new("src/annex/publication.rs"), &parent, false);
        assert!(sites.test_only(Path::new("src/annex/publication/tests.rs")));
        assert!(sites.test_only(Path::new("src/annex/publication/helpers/mod.rs")));
        assert!(sites.test_only(Path::new("src/annex/publication/nested/tests.rs")));
        assert!(!sites.test_only(Path::new("src/annex/fixture.rs")));
        assert!(!sites.test_only(Path::new("src/annex/publication/production.rs")));

        let root = syn::parse_file("#[cfg(test)] mod tests;").unwrap();
        sites.scan(Path::new("cmd/runner.rs"), &root, true);
        assert!(sites.test_only(Path::new("cmd/tests.rs")));
        assert!(!sites.test_only(Path::new("cmd/runner/tests.rs")));
    }

    #[test]
    fn follows_binary_helpers_and_preserves_shared_and_test_mounts() {
        let fixtures = [
            (
                "src/bin/tool.rs",
                r#"#[path = "tool/runner.rs"] mod runner; #[cfg(test)] mod fixture;"#,
            ),
            (
                "src/bin/tool/runner.rs",
                r#"mod nested; #[path = "../../shared.rs"] mod shared;"#,
            ),
            ("src/lib.rs", "mod shared; mod regular;"),
            ("src/shared.rs", ""),
            ("src/regular.rs", "mod child;"),
        ];
        let modules = fixtures
            .into_iter()
            .map(|(path, source)| {
                let path = PathBuf::from(path);
                let file = syn::parse_file(source).unwrap();
                let module = ModuleFile::scan(&path, &file);
                (path, module)
            })
            .collect();
        let binary = reachable_modules([Path::new("src/bin/tool.rs")], &modules);
        let library = reachable_modules([Path::new("src/lib.rs")], &modules);
        assert!(binary.contains(Path::new("src/bin/tool/nested.rs")));
        assert!(!binary.contains(Path::new("src/bin/tool/runner/nested.rs")));
        assert!(!library.contains(Path::new("src/bin/tool/nested.rs")));
        assert!(library.contains(Path::new("src/regular/child.rs")));
        assert!(binary.contains(Path::new("src/shared.rs")));
        assert!(library.contains(Path::new("src/shared.rs")));
        assert!(!binary.contains(Path::new("src/bin/fixture.rs")));
    }

    #[test]
    fn distinguishes_binary_composition_from_other_production_sites() {
        let roots = BTreeSet::from(["src/main.rs".to_owned()]);
        let no_sources = BTreeSet::new();
        assert_eq!(composition_boundary_hint(&no_sources, roots.iter()), None);

        let root_hint = composition_boundary_hint(&roots, roots.iter()).unwrap();
        assert!(root_hint.contains("dedicated binary package"));

        let outside_root = BTreeSet::from(["src/compat.rs".to_owned()]);
        let mixed_hint = composition_boundary_hint(&roots, roots.union(&outside_root)).unwrap();
        assert!(mixed_hint.contains("outside binary-only modules"));
        assert!(mixed_hint.contains("public compatibility imports"));
    }

    #[test]
    fn reports_target_dependencies_that_preclude_a_kit_role() {
        let root =
            std::env::temp_dir().join(format!("bick-kit-prerequisites-{}", std::process::id()));
        let members = ["consumer", "parser", "records", "harness"];
        for member in members {
            fs::create_dir_all(root.join(member)).unwrap();
        }
        let package = |name: &str, role: &str, deps: &[(&str, Option<&str>)]| {
            let dependencies: Vec<_> = deps
                .iter()
                .map(|(name, kind)| {
                    serde_json::json!({
                        "name": name, "kind": kind, "path": root.join(name)
                    })
                })
                .collect();
            serde_json::from_value(serde_json::json!({
                "name": name,
                "manifest_path": root.join(name).join("Cargo.toml"),
                "metadata": {"bick": {"role": role}},
                "targets": [],
                "dependencies": dependencies
            }))
            .unwrap()
        };
        let report = analyze(Workspace {
            workspace_root: root.clone(),
            packages: vec![
                package("consumer", "implementation", &[("parser", None)]),
                package(
                    "parser",
                    "implementation",
                    &[("records", None), ("harness", Some("dev"))],
                ),
                package("records", "kit", &[]),
                package("harness", "kit", &[]),
            ],
            metadata: serde_json::Value::Null,
        })
        .unwrap();
        for member in members {
            fs::remove_dir(root.join(member)).unwrap();
        }
        fs::remove_dir(root).unwrap();
        let finding = &report.findings[0];
        assert!(finding.blocking);
        let edge = serde_json::to_value(finding.dependency.as_ref().unwrap()).unwrap();
        assert_eq!(edge["target_package"], "parser");
        assert_eq!(
            edge["target_internal_normal_dependencies"],
            serde_json::json!(["records"])
        );
    }

    #[test]
    fn reports_declared_consumer_features_without_suppressing_optional_violations() {
        let root =
            std::env::temp_dir().join(format!("bick-consumer-features-{}", std::process::id()));
        let package = |name: &str, role: &str, dependencies: serde_json::Value| {
            fs::create_dir_all(root.join(name)).unwrap();
            serde_json::from_value(serde_json::json!({
                "name": name,
                "manifest_path": root.join(name).join("Cargo.toml"),
                "metadata": {"bick": {"role": role}},
                "targets": [],
                "dependencies": dependencies
            }))
            .unwrap()
        };
        let report = analyze(Workspace {
            workspace_root: root.clone(),
            packages: vec![
                package("engine", "implementation", serde_json::json!([
                    {"name": "compat", "path": root.join("compat"), "optional": true}
                ])),
                package("compat", "implementation", serde_json::json!([])),
                package("cli", "binary", serde_json::json!([
                    {"name": "engine", "path": root.join("engine"), "rename": "runtime",
                     "uses_default_features": false, "features": ["network", "cache"],
                     "target": "cfg(unix)", "optional": true},
                    {"name": "engine", "path": root.join("engine"), "kind": "dev"}
                ])),
                package("embed", "binary", serde_json::json!([
                    {"name": "engine", "path": root.join("engine"), "uses_default_features": true}
                ])),
            ],
            metadata: serde_json::Value::Null,
        })
        .unwrap();
        for name in ["engine", "compat", "cli", "embed"] {
            fs::remove_dir(root.join(name)).unwrap();
        }
        fs::remove_dir(root).unwrap();
        let finding = report.findings.iter().find(|f| f.blocking).unwrap();
        assert_eq!(finding.package, "engine");
        let edge = serde_json::to_value(finding.dependency.as_ref().unwrap()).unwrap();
        assert_eq!(
            edge["source_consumer_feature_requests"],
            serde_json::json!([
                {"package": "cli", "manifest_key": "runtime", "target": "cfg(unix)",
                 "optional": true, "uses_default_features": false, "features": ["cache", "network"]},
                {"package": "embed", "manifest_key": "engine", "target": null,
                 "optional": false, "uses_default_features": true, "features": []}
            ])
        );
    }

    #[test]
    fn collects_imports_and_qualified_paths_without_counting_bare_names() {
        let file = syn::parse_file(
            "use { private_peer::{Item, other}, std::fmt };
             use ::aliased_peer as peer;
             extern crate legacy_peer as legacy;
             fn run(_: typed_peer::Input) { called_peer::run::<generic_peer::Item>(); }
             fn bare_peer() {}",
        )
        .unwrap();
        let mut references = SourceReferences::default();
        syn::visit::Visit::visit_file(&mut references, &file);
        for name in [
            "private_peer",
            "aliased_peer",
            "legacy_peer",
            "typed_peer",
            "called_peer",
            "generic_peer",
        ] {
            assert!(references.all.contains(name), "{name}");
        }
        assert!(!references.all.contains("bare_peer"));
    }

    #[test]
    fn separates_public_reexports_from_other_production_references() {
        let file = syn::parse_file(
            r#"
            pub use {compat::Record, mixed::Record as Mixed};
            pub use wire::{decode as parse, Packet};
            pub use storage::Reader;
            pub use models::Unused;
            pub(crate) use internal::Record as Internal;
            pub extern crate legacy as old;
            #[cfg(test)]
            fn fixture() { let _ = compat::Record; let _: Unused; }
            fn runtime(packet: Packet) { let _ = mixed::Record; parse(packet); }
            fn load() { self::Reader::open(); }
            "#,
        )
        .unwrap();
        let mut references = SourceReferences::default();
        syn::visit::Visit::visit_file(&mut references, &file);

        for name in ["compat", "legacy", "models"] {
            assert!(references.production_candidates.contains(name), "{name}");
            assert!(
                !references.other_production_candidates.contains_key(name),
                "{name}"
            );
        }
        for name in ["mixed", "internal", "wire", "storage"] {
            assert!(
                references.other_production_candidates.contains_key(name),
                "{name}"
            );
        }
    }

    #[test]
    fn records_distinct_production_locations_for_paths_and_reexport_uses() {
        let file = syn::parse_file(concat!(
            "pub use peer::Value as Local;\n",
            "use {peer::Other, peer::Third};\n",
            "#[test] fn fixture() { peer::test(); }\n",
            "fn runtime() { peer::one(); self::Local::two(); }\n",
        ))
        .unwrap();
        let mut references = SourceReferences::default();
        syn::visit::Visit::visit_file(&mut references, &file);

        assert_eq!(
            references.other_production_candidates["peer"],
            BTreeSet::from([
                SourceLocation { line: 2, column: 6 },
                SourceLocation {
                    line: 2,
                    column: 19
                },
                SourceLocation {
                    line: 4,
                    column: 16
                },
                SourceLocation {
                    line: 4,
                    column: 35
                },
            ])
        );
    }

    #[test]
    fn separates_explicit_test_scopes_from_other_source_matches() {
        let file = syn::parse_file(
            r#"#[cfg(test)] mod tests {
                 use test_import::Item;
                 fn check() { test_call::run(); mixed::run(); }
             }
             #[cfg(test)] fn outside_module() { isolated::run(); }
             #[cfg(test)] use test_alias::Value;
             #[test] fn independent() { harness::run(); }
             #[cfg(all(windows, test))] type Fixture = test_type::Row;
             #[cfg(any(all(test, unix), all(test, windows)))] struct Portable(test_field::Row);
             #[cfg(any(test, all(windows, feature = "tools")))] use optional_tool::Value;
             fn run() { mixed::run(); }"#,
        )
        .unwrap();
        let mut references = SourceReferences::default();
        syn::visit::Visit::visit_file(&mut references, &file);
        for name in [
            "test_import",
            "test_call",
            "isolated",
            "test_alias",
            "harness",
            "test_type",
            "test_field",
        ] {
            assert!(references.all.contains(name), "{name}");
            assert!(!references.production_candidates.contains(name), "{name}");
        }
        for name in ["mixed", "optional_tool"] {
            assert!(references.production_candidates.contains(name), "{name}");
        }
    }

    #[test]
    fn recognizes_only_public_reexport_items() {
        let facade =
            syn::parse_file("#![deny(unsafe_code)] pub use core_api::{read, Write};").unwrap();
        assert!(is_reexport_only(&facade.items));

        for source in [
            "",
            "use core_api::read;",
            "pub(crate) use core_api::read;",
            "pub use core_api::read; pub fn version() {}",
            "pub use core_api::read; mod adapter;",
        ] {
            let file = syn::parse_file(source).unwrap();
            assert!(!is_reexport_only(&file.items), "{source}");
        }
    }

    #[test]
    fn reports_normal_git_dependencies_without_exposing_source_urls() {
        let root = std::env::temp_dir();
        let package = serde_json::json!({
            "name": "consumer",
            "manifest_path": root.join("Cargo.toml"),
            "metadata": { "bick": { "role": "contract" } },
            "targets": [],
            "dependencies": [
                { "name": "graph-kit", "source": "git+https://user@example.invalid/repo?rev=abc" },
                { "name": "graph-kit", "source": "git+https://example.invalid/repo?rev=abc" },
                { "name": "test-helper", "source": "git+https://example.invalid/test", "kind": "dev" },
                { "name": "serde", "source": "registry+https://example.invalid/index" }
            ]
        });
        let report = analyze(Workspace {
            workspace_root: root,
            packages: vec![serde_json::from_value(package).unwrap()],
            metadata: serde_json::Value::Null,
        })
        .unwrap();

        assert_eq!(report.internal_normal_edges, 0);
        assert_eq!(report.findings.len(), 1);
        let finding = &report.findings[0];
        assert_eq!(finding.code, "external-git-dependency");
        assert_eq!(finding.subject, "graph-kit");
        assert!(!finding.blocking);
    }

    #[test]
    fn optional_dependency_activation_follows_feature_aliases_and_ignores_weak_forwarding() {
        let package: Package = serde_json::from_value(serde_json::json!({
            "name": "cli",
            "manifest_path": "Cargo.toml",
            "metadata": {},
            "targets": [],
            "dependencies": [],
            "features": {
                "explicit": ["dep:alias", "alias_chain"],
                "strong": ["alias/serde"],
                "weak": ["alias?/serde"],
                "default": ["alias_chain"],
                "alias_chain": ["explicit"],
                "weak_alias": ["weak"],
                "other": ["dep:original", "alias-extra/serde"]
            }
        }))
        .unwrap();
        let direct = direct_activation_features(&package, "alias");
        assert_eq!(direct, BTreeSet::from(["explicit".into(), "strong".into()]));
        assert_eq!(
            indirect_activation_features(&package, &direct),
            BTreeSet::from(["alias_chain".into(), "default".into()])
        );
        let expected = ["default", "alias_chain", "explicit", "dep:alias"].map(str::to_owned);
        assert_eq!(
            local_default_activation_path(&package, "alias").as_deref(),
            Some(expected.as_slice())
        );
        assert_eq!(local_default_activation_path(&package, "original"), None);

        let mut package = package;
        package
            .features
            .insert("default".into(), vec!["weak".into()]);
        assert_eq!(local_default_activation_path(&package, "alias"), None);
        package.features.insert(
            "default".into(),
            vec!["alias_chain".into(), "strong".into()],
        );
        let expected = ["default", "strong", "alias/serde"].map(str::to_owned);
        assert_eq!(
            local_default_activation_path(&package, "alias").as_deref(),
            Some(expected.as_slice())
        );
    }

    #[test]
    fn mixed_targets_name_workspace_production_dependents() {
        let graph = BTreeMap::from([
            ("cli", vec!["cli"]),
            ("isolated", vec![]),
            ("terminal", vec!["cli"]),
            ("web", vec!["cli"]),
        ]);
        let mut package: Package = serde_json::from_value(serde_json::json!({
            "name": "cli",
            "manifest_path": "Cargo.toml",
            "metadata": {},
            "dependencies": [],
            "targets": [
                { "name": "validate", "kind": ["bin"], "crate_types": ["bin"],
                  "required-features": ["validator"], "src_path": "src/bin/validate.rs" },
                { "name": "cli_lib", "kind": ["rlib", "cdylib"], "crate_types": ["rlib", "cdylib"],
                  "src_path": "src/lib.rs" },
                { "name": "control", "kind": ["example"], "crate_types": ["bin"],
                  "src_path": "examples/control.rs" }
            ],
        }))
        .unwrap();
        let (subject, recommendation) = mixed_target_evidence(&package, &graph).unwrap();
        assert!(subject.contains("Cargo binaries: validate (requires validator)"));
        assert!(subject.contains("libraries: cli_lib (rlib, cdylib)"));
        assert!(!subject.contains("control"));
        assert!(subject.ends_with("workspace production dependents: terminal, web"));
        assert!(recommendation.contains("named callers"));

        package.name = "isolated".into();
        let (subject, recommendation) = mixed_target_evidence(&package, &graph).unwrap();
        assert!(subject.contains("no workspace production package"));
        assert!(recommendation.contains("cross-workspace callers"));
        package.targets.remove(0);
        assert!(mixed_target_evidence(&package, &graph).is_none());
    }

    #[test]
    fn measures_longest_chain_and_rejects_cycles_in_the_combined_graph() {
        let graph = BTreeMap::from([
            ("app", vec!["adapter", "kit"]),
            ("adapter", vec!["kit"]),
            ("kit", vec![]),
            ("isolated", vec![]),
        ]);
        assert_eq!(longest_chain(&graph), Some(vec!["app", "adapter", "kit"]));
        let cyclic = BTreeMap::from([("a", vec!["b"]), ("b", vec!["a"])]);
        assert_eq!(longest_chain(&cyclic), None);
    }

    #[test]
    fn implementations_use_contracts_and_kits_but_do_not_wire_peer_implementations() {
        assert!(Role::Implementation.allows(Role::Contract));
        assert!(Role::Implementation.allows(Role::Kit));
        assert!(!Role::Implementation.allows(Role::Implementation));
        assert!(!Role::Contract.allows(Role::Implementation));
        assert!(Role::Binary.allows(Role::Implementation));
        assert!(!Role::Kit.allows(Role::Contract));
    }

    #[test]
    fn contract_candidates_are_public_traits_and_named_boundary_types() {
        let file = syn::parse_file(
            "pub trait Store {} pub struct ReadRequest; pub struct State;
             pub enum QuietEvent { BeforeStart, Reaped }
             pub enum Status { Ready } enum InternalEvent { Ready }
             trait Private {} pub(crate) trait Internal {} mod helpers { pub trait Hidden {} }",
        )
        .unwrap();
        let mut names = Vec::new();
        candidates(&file.items, &mut names);
        assert_eq!(
            names,
            ["trait Store", "struct ReadRequest", "enum QuietEvent"]
        );
    }
}
