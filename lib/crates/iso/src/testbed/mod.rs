//! The rules of a scripted run: what a scene describes, what its edits do, how its steps are
//! sequenced, and what it answers with.

mod apply;
mod report;
mod scene;
mod script;
mod space;

pub use apply::apply_edit;
pub use report::{
    Report, ReportEntity, ReportPlayer, ReportSpace, entities_in, player_of, refusal_note,
};
pub use scene::{
    Scene, SceneCarry, SceneClock, SceneEdit, SceneFly, SceneMaker, SceneMakerMenu, SceneMinimap,
    ScenePack, ScenePhase, SceneSpace, SceneStep, SceneTrade, SceneWorld, is_shot_name,
    parse_scene,
};
pub use script::{Script, ScriptFrame};
pub use space::stage_space;
