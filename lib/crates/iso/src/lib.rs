#![forbid(unsafe_code)]

rust_i18n::i18n!("../../data/locales", fallback = "en");

pub mod ai;
pub mod assets;
pub mod biomes;
pub mod building;
pub mod camera;
pub mod combat;
pub mod debris;
pub mod drops;
pub mod economy;
pub mod entities;
pub mod guide;
pub mod harvest;
pub mod i18n;
pub mod inventory;
pub mod items;
pub mod lighting;
pub mod maker;
pub mod minimap;
pub mod npc;
pub mod player;
pub mod scene_order;
pub mod services;
pub mod settlements;
pub mod space;
pub mod terrain;
pub mod testbed;
pub mod time;
pub mod windows;
pub mod world;

pub use iso_engine_core::{
    det_math, grid, paths, projection, random, simulation, sound, water, wind,
};
