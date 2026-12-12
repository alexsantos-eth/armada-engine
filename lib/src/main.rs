//! The engine's client: declares the domains and enters through `app`.

mod app;
mod assets;
mod effects;
mod game;
mod gui;
mod harvest;
mod lighting;
mod loops;
mod maker;
mod npc;
mod perf;
mod player;
mod projectile;
mod rendering;
mod save;
mod services;
mod shop;
mod space;
mod terrain;
mod testbed;
mod touch;
mod ui;
mod water;

use app::window_conf;

#[macroquad::main(window_conf)]
async fn main() {
    app::run().await;
}
