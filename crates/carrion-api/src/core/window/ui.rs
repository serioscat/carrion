use abi_stable::{RMut, sabi_trait};

use crate::types::window::{Button, Label, Response};

pub type UiHandle<'a> = UiApi_TO<'a, RMut<'a, ()>>;

#[sabi_trait]
pub trait UiApi {
    fn label(&mut self, l: Label) -> Response;
    fn button(&mut self, b: Button) -> Response;
}
