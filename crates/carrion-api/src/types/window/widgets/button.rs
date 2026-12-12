use abi_stable::std_types::ROption;

use crate::types::{
    math::Vec2,
    window::{Color32, CornerRadius, Stroke},
};

#[repr(C)]
#[derive(abi_stable::StableAbi, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Button {
    fill: ROption<Color32>,
    stroke: ROption<Stroke>,
    min_size: Vec2,
    corner_radius: ROption<CornerRadius>,
    selected: ROption<bool>,
    limit_image_size: bool,
}
