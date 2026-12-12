use abi_stable::{
    export_root_module, sabi_extern_fn,
    sabi_trait::TD_Opaque,
    std_types::{RArc, RResult, RString},
};
use carrion_api::{
    PluginBuilder, PluginRef,
    core::feature::{Feature, FeatureApiObj},
};

use math_provider_api::*;

struct MathImpl;

impl MathApi for MathImpl {
    fn add(&self, a: i32, b: i32) -> i32 {
        a + b
    }
}

#[export_root_module]
fn instantiate() -> PluginRef {
    PluginBuilder::new(env!("CARGO_PKG_NAME"))
        .description(env!("CARGO_PKG_DESCRIPTION"))
        .authors(env!("CARGO_PKG_AUTHORS"))
        .version(env!("CARGO_PKG_VERSION"))
        .init(init)
        .build()
}

#[sabi_extern_fn]
fn init(f: &FeatureApiObj) -> RResult<(), RString> {
    let math: Math = MathApi_TO::from_value(MathImpl, TD_Opaque);
    f.add_feature(
        PLUGIN_ID.into(),
        FEATURE_ID.into(),
        RArc::new(Feature::new(math)),
    )
}
