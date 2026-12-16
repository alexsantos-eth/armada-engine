//! Game domain shared by native and WebAssembly clients.

#![forbid(unsafe_code)]

rust_i18n::i18n!("../../data/locales", fallback = "en");

pub mod ai;
pub mod assets;
pub mod biomes;
pub mod camera;
pub mod debris;
pub mod det_math;
pub mod drops;
pub mod economy;
pub mod entities;
pub mod grid;
pub mod harvest;
pub mod i18n;
pub mod inventory;
pub mod items;
pub mod lighting;
pub mod maker;
pub mod minimap;
pub mod npc;
pub mod paths;
pub mod player;
pub mod projection;
pub mod scene_order;
pub mod services;
pub mod settlements;
pub mod simulation;
pub mod space;
pub mod terrain;
pub mod testbed;
pub mod time;
pub mod water;
pub mod wind;
pub mod windows;
pub mod world;
