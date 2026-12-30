mod app;
mod assets;
mod combat;
mod controls;
mod effects;
mod game;
mod gui;
mod guide;
mod harvest;
mod lighting;
mod loops;
mod maker;
mod npc;
mod perf;
mod player;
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
