use abi_stable::{
    export_root_module, sabi_extern_fn,
    std_types::{RResult, RString},
};
use carrion_api::{PluginBuilder, PluginRef, core::feature::FeatureApiObj};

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
    let logger = match f.import(carrion_api::core::logger::FEATURE_KEY) {
        Ok(p) => p,
        Err(e) => return RResult::RErr(RString::from(e)),
    };

    carrion_api::core::logger::init_logger(logger);
    carrion_api::info!("Hello, World!");

    RResult::ROk(())
}
