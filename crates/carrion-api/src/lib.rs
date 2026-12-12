#[allow(non_local_definitions)]
pub mod core;
pub mod event;
pub mod types;

use std::sync::OnceLock;

use abi_stable::{
    StableAbi,
    library::RootModule,
    package_version_strings,
    prefix_type::PrefixTypeTrait,
    sabi_types::VersionStrings,
    std_types::{RResult, RStr, RString},
};

use crate::core::feature::FeatureApiObj;

static PLUGIN_ID: OnceLock<&'static str> = OnceLock::new();
type InitFn = extern "C" fn(&FeatureApiObj) -> RResult<(), RString>;

#[doc(hidden)]
pub fn __plugin_id() -> &'static str {
    PLUGIN_ID.get().copied().expect("plugin id not set")
}

pub struct Missing;
pub struct Set<T>(T);

pub struct PluginBuilder<D, A, V, I> {
    id: &'static str,
    description: D,
    authors: A,
    version: V,
    init_fn: I,
}

impl PluginBuilder<Missing, Missing, Missing, Missing> {
    pub fn new(id: &'static str) -> Self {
        Self {
            id,
            description: Missing,
            authors: Missing,
            version: Missing,
            init_fn: Missing,
        }
    }
}

impl<D, A, V, I> PluginBuilder<D, A, V, I> {
    pub fn description(self, desc: &'static str) -> PluginBuilder<Set<&'static str>, A, V, I> {
        PluginBuilder {
            id: self.id,
            description: Set(desc),
            authors: self.authors,
            version: self.version,
            init_fn: self.init_fn,
        }
    }

    pub fn authors(self, a: &'static str) -> PluginBuilder<D, Set<&'static str>, V, I> {
        PluginBuilder {
            id: self.id,
            description: self.description,
            authors: Set(a),
            version: self.version,
            init_fn: self.init_fn,
        }
    }

    pub fn version(self, ver: &'static str) -> PluginBuilder<D, A, Set<&'static str>, I> {
        PluginBuilder {
            id: self.id,
            description: self.description,
            authors: self.authors,
            version: Set(ver),
            init_fn: self.init_fn,
        }
    }

    pub fn init(self, func: InitFn) -> PluginBuilder<D, A, V, Set<InitFn>> {
        PluginBuilder {
            id: self.id,
            description: self.description,
            authors: self.authors,
            version: self.version,
            init_fn: Set(func),
        }
    }
}

impl PluginBuilder<Set<&'static str>, Set<&'static str>, Set<&'static str>, Set<InitFn>> {
    pub fn build(self) -> PluginRef {
        let _ = PLUGIN_ID.set(self.id);

        Plugin {
            id: RStr::from_str(self.id),
            description: RStr::from_str(self.description.0),
            authors: RStr::from_str(self.authors.0),
            version: RStr::from_str(self.version.0),
            init_fn: self.init_fn.0,
        }
        .leak_into_prefix()
    }
}

#[repr(C)]
#[derive(StableAbi, Clone, Copy, Debug)]
#[sabi(kind(Prefix(prefix_ref = PluginRef)))]
#[sabi(missing_field(panic))]
pub struct Plugin {
    pub id: RStr<'static>,
    pub description: RStr<'static>,
    pub authors: RStr<'static>,
    pub version: RStr<'static>,
    pub init_fn: extern "C" fn(&FeatureApiObj) -> RResult<(), RString>,
}

impl RootModule for PluginRef {
    abi_stable::declare_root_module_statics! {PluginRef}
    const BASE_NAME: &'static str = "plugin";
    const NAME: &'static str = "plugin";
    const VERSION_STRINGS: VersionStrings = package_version_strings!();
}
