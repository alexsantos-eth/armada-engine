use iso_engine_core::testbed as engine;
use serde::Deserialize;

use crate::combat::{Ailment, BoonKind, StructureKind, Upgrade};
use crate::guide::{GuideStep, Lesson};
use crate::lighting::BakePhase;
use crate::terrain::TerrainMaterial;

/// What a run opens before anything is built.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SceneWorld {
    /// The procedural world, streamed around the centre, as the game plays it.
    #[default]
    Procedural,
    /// One flat grass chunk with nothing generated or placed, as the editor opens.
    Blank,
}

/// A phase of the day a scene can pin the light to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScenePhase {
    Dawn,
    Morning,
    Day,
    Afternoon,
    Sunset,
    Dusk,
    Night,
}

impl ScenePhase {
    /// The bake phase this one names.
    pub const fn bake(self) -> BakePhase {
        match self {
            Self::Dawn => BakePhase::Dawn,
            Self::Morning => BakePhase::Morning,
            Self::Day => BakePhase::Day,
            Self::Afternoon => BakePhase::Afternoon,
            Self::Sunset => BakePhase::Sunset,
            Self::Dusk => BakePhase::Dusk,
            Self::Night => BakePhase::Night,
        }
    }
}

/// How many times a repeatable edit is applied when the scene does not say.
const fn once() -> u32 {
    1
}

/// One change to the world, in the terms the editor's brush already understands.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum SceneEdit {
    /// Lifts the column `times` blocks.
    Raise {
        at: [i32; 2],
        #[serde(default = "once")]
        times: u32,
    },
    /// Sinks the column `times` blocks.
    Lower {
        at: [i32; 2],
        #[serde(default = "once")]
        times: u32,
    },
    /// Paints the column's surface.
    Surface {
        at: [i32; 2],
        material: TerrainMaterial,
    },
    /// Writes the colour zone of the cell's top.
    Tint { at: [i32; 2], zone: usize },
    /// Grows a top variant on the cell; `variant` absent leaves the plain block.
    Top {
        at: [i32; 2],
        #[serde(default)]
        variant: Option<usize>,
    },
    /// Puts a blueprint down, anchored on the cell, optionally turned a quarter turn.
    Place {
        at: [i32; 2],
        blueprint: String,
        #[serde(default)]
        turned: bool,
    },
    /// Takes away whatever stands on the cell, then its dressing.
    Erase { at: [i32; 2] },
}

impl SceneEdit {
    /// The cell this edit works on.
    pub const fn at(&self) -> [i32; 2] {
        match self {
            Self::Raise { at, .. }
            | Self::Lower { at, .. }
            | Self::Surface { at, .. }
            | Self::Tint { at, .. }
            | Self::Top { at, .. }
            | Self::Place { at, .. }
            | Self::Erase { at } => *at,
        }
    }

    /// How many strokes this edit takes.
    pub const fn times(&self) -> u32 {
        match self {
            Self::Raise { times, .. } | Self::Lower { times, .. } => *times,
            _ => 1,
        }
    }
}

/// What a scripted player does at a merchant's shop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SceneTrade {
    /// Opens the shop of the merchant in reach.
    Open,
    /// Goes to the tab of what the player sells.
    Sell,
    /// Goes to the tab of the tools on the shelf.
    Buy,
    /// Moves the cursor one row up.
    Up,
    /// Moves the cursor one row down.
    Down,
    /// Trades the row under the cursor.
    Confirm,
    /// Closes the shop.
    Close,
}

/// What a scripted player does with the inventory panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScenePack {
    /// Opens the panel on the items tab.
    Open,
    /// Shows the items tab.
    Items,
    /// Shows the tools tab.
    Tools,
    /// Shows the list of what can be built.
    Build,
    /// Closes the panel.
    Close,
}

/// What a scripted run does with the raids and with what the player builds.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum SceneRaid {
    /// Has raid `wave` start at once.
    Start { wave: u32 },
    /// Calls raid `wave` as the editor's raids tab does, with `crowd` raiders when it says.
    Call {
        wave: u32,
        #[serde(default)]
        crowd: Option<u32>,
    },
    /// Puts a structure up on a cell, free of charge.
    Build {
        kind: StructureKind,
        at: [i32; 2],
        #[serde(default = "first")]
        level: u8,
    },
    /// Gives the player `ranks` ranks of an upgrade.
    Upgrade {
        upgrade: Upgrade,
        #[serde(default = "first")]
        ranks: u8,
    },
    /// Leaves a boon on a cell.
    Boon { kind: BoonKind, at: [i32; 2] },
    /// Blows something up on a cell for show, `tenths` of a column wide: it hurts nobody.
    Blast { at: [i32; 2], tenths: u32 },
    /// Shows on a cell what a blow looks like, without anybody giving it or taking it.
    Show { blow: SceneBlow, at: [i32; 2] },
    /// Leaves on the player this ailment alone, for `ticks`.
    Ail { kind: Ailment, ticks: u32 },
    /// Puts units of an item in the backpack.
    Give(SceneCarry),
    /// Gives the player this much experience.
    Learn(u32),
    /// Picks the upgrade card of this number, from 0.
    Pick(usize),
    /// Puts an entry of the building list up on a cell, free of charge.
    Put {
        entry: String,
        #[serde(default)]
        look: usize,
        at: [i32; 2],
    },
    /// Takes the row of this number, from 0, of the build list's page: what is new waits for `Place`.
    Row(usize),
    /// Turns the page of the build list.
    More,
    /// Opens a shelf of the build list: 0 the defences, then the groups of `data/building.json`.
    Shelf(usize),
    /// Changes the look of what is being placed.
    Turn,
    /// Holds the button that builds down, or lets it go.
    Hold(bool),
    /// Confirms what is being placed: the player walks off it and it goes up.
    Place,
    /// Gives up what is being placed.
    Cancel,
    /// Presses a button over what the player built, or the ship, beside them.
    Owned(SceneOwned),
    /// Starts the guide at this step.
    Guide(GuideStep),
    /// Teaches this one with the glove, whatever the player already knows.
    Lesson(Lesson),
}

/// A blow of the fight a scene can show on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneBlow {
    /// A burning stone hits.
    Stone,
    /// A dart hits.
    Dart,
    /// The fire of the wisp jumps.
    Scorch,
    /// Lightning comes down.
    Storm,
    /// A bolt jumps from the cell to two others.
    Bolt,
    /// A flame tower breathes.
    Breath,
    /// A totem stings.
    Pulse,
    /// The wave of a new upgrade.
    Nova,
    /// A blow lands far harder than the rest.
    Hard,
    /// A raider bursts.
    Burst,
}

/// What a scripted player does with the thing of theirs in reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum SceneOwned {
    /// Opens the dialog of its levels.
    Open,
    /// Raises it to its next level.
    Raise,
    /// Destroys it; the ship asks first, so it takes two.
    Raze,
    /// Closes the dialog.
    Close,
}

/// The level or the ranks a step gives when it does not say.
const fn first() -> u8 {
    1
}

/// What a scripted player does with the minimap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SceneMinimap {
    /// Shows the minimap, as a press on the compass does.
    Open,
    /// Hides it.
    Close,
}

/// What a scripted player does with the day dial.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SceneClock {
    /// Shows the day dial, as a press on the clock button does.
    Open,
    /// Hides it.
    Close,
}

/// Units of an item the scripted player starts out carrying.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneCarry {
    pub item: String,
    pub amount: u32,
}

/// Where a scene starts a flight through space: the system, the ship's pose and the clock.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneSpace {
    /// The star system, by number from zero; the home system by default.
    #[serde(default)]
    pub system: u32,
    /// Where the ship is, in world units.
    #[serde(default)]
    pub ship: Option<[f32; 3]>,
    /// The heading, `[yaw, pitch]` in radians.
    #[serde(default)]
    pub facing: Option<[f32; 2]>,
    /// Seconds since the flight began: where the planets are on their orbits.
    #[serde(default)]
    pub t: f64,
    /// Puts the ship inside the approach radius of `planet`, with the landing prompt up.
    #[serde(default)]
    pub approach: bool,
    /// The planet `approach` is about, by index in its system.
    #[serde(default)]
    pub planet: usize,
    /// Puts the ship in range of the jump gate.
    #[serde(default)]
    pub gate: bool,
    /// Puts the ship in the middle of the belt with this index, flying along it.
    #[serde(default)]
    pub belt: Option<usize>,
}

/// Steering held for a number of frames of a flight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneFly {
    /// Turn to the right (positive) or left, from -1 to 1.
    #[serde(default)]
    pub yaw: f32,
    /// Nose up (positive) or down, from -1 to 1.
    #[serde(default)]
    pub pitch: f32,
    /// Holds the boost.
    #[serde(default)]
    pub boost: bool,
    pub frames: u32,
}

/// The steps that only this game takes, besides those of every game of the engine.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum SceneAct {
    /// Presses the key that straps the jetpack on, for one frame.
    Jetpack,
    /// Holds the gather key, standing still, for a number of frames.
    Gather { frames: u32 },
    /// Does something at a merchant's shop; the frame goes on with the next step.
    Trade(SceneTrade),
    /// Does something with the inventory panel.
    Pack(ScenePack),
    /// Does something with the raids; the frame goes on with the next step.
    Raid(SceneRaid),
    /// Shows or hides the minimap.
    Minimap(SceneMinimap),
    /// Shows or hides the day dial.
    Clock(SceneClock),
    /// Steers the ship of a flight for a number of frames.
    Fly(SceneFly),
    /// Presses the action button of a flight for one frame: lands on the planet.
    Land,
}

impl engine::SceneAction for SceneAct {
    fn frames(&self) -> Option<u32> {
        match self {
            Self::Jetpack | Self::Land => Some(1),
            Self::Gather { frames } | Self::Fly(SceneFly { frames, .. }) => Some(*frames),
            Self::Trade(_) | Self::Pack(_) | Self::Raid(_) | Self::Minimap(_) | Self::Clock(_) => {
                None
            }
        }
    }

    fn lasts_through_shots(&self) -> bool {
        matches!(self, Self::Gather { .. })
    }
}

/// Which menu of the maker a scene opens on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneMakerMenu {
    /// Everything put away but the gear: how the editor opens.
    #[default]
    Closed,
    /// The panel on its tools tab.
    Tools,
    /// The panel on the entity picker.
    Picker,
    /// The panel on its settings tab.
    Settings,
    /// The panel on its world tab: the seed and the start button.
    World,
    /// The panel on its raids tab: the raid to call and who comes.
    Raids,
}

/// The editor's own state a scene starts from, so a run can look at its menus.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SceneMaker {
    /// The menu that is open.
    #[serde(default)]
    pub menu: SceneMakerMenu,
    /// The tool in hand (`raise`, `lower`, `surface`, `tint`, `top`, `place`, `erase`).
    #[serde(default)]
    pub tool: Option<String>,
    /// The blueprint in hand, by id.
    #[serde(default)]
    pub blueprint: Option<String>,
    /// What the picker's search field holds.
    #[serde(default)]
    pub search: String,
    /// The picker's category, as an index of the chips.
    #[serde(default)]
    pub category: Option<usize>,
    /// The picker's page, counted from zero.
    #[serde(default)]
    pub page: usize,
    /// Whether the search field has the keys (and, with touch controls, the on-screen keyboard).
    #[serde(default)]
    pub typing: bool,
    /// Whether the development readout is up.
    #[serde(default)]
    pub overlay: bool,
}

/// The fields that only this game's scenes have, besides those of every game of the engine.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SceneExtras {
    /// What the run opens: the streamed world, or one flat chunk.
    #[serde(default)]
    pub world: SceneWorld,
    /// The cell the world opens around; absent keeps the game's own centre.
    #[serde(default)]
    pub centre: Option<[i32; 2]>,
    /// The language the run speaks (`en`, `es`); absent keeps the system's.
    #[serde(default)]
    pub language: Option<String>,
    /// What the player carries before the first step, on top of the starting tools.
    #[serde(default)]
    pub carry: Vec<SceneCarry>,
    /// The tools, by id, the player is given before the first step besides the starting ones.
    #[serde(default)]
    pub tools: Vec<String>,
    /// Leaves the player without the compass and the clock, which a scene gives like a game with no guide.
    #[serde(default)]
    pub no_gadgets: bool,
    /// The coins the player has before the first step.
    #[serde(default)]
    pub wallet: u64,
    /// Leaves the player (the monkey), its shadow and its reflection out of every shot; it still walks.
    #[serde(default)]
    pub hide_player: bool,
    /// Leaves the floating wisp and its light out of every shot.
    #[serde(default)]
    pub hide_wisp: bool,
    /// Whether the touch controls are on, as on a phone: the inventory is then the backpack and its panel.
    #[serde(default)]
    pub touch: bool,
    /// Draws with the half-size artwork a phone loads.
    #[serde(default)]
    pub lite: bool,
    /// Keeps the loading screen over the world at this share of the load (0 to 1).
    #[serde(default)]
    pub downloading: Option<f32>,
    /// Keeps the mode choice (survival or creative) over the blurred world.
    #[serde(default)]
    pub modes: bool,
    /// Keeps the settings of the controls open over the blurred world, waiting for a key.
    #[serde(default)]
    pub settings: bool,
    /// Holds the menu the game returns to after the guide, with the online save as "anonymous" or "linked".
    #[serde(default)]
    pub paused: Option<String>,
    /// Keeps the dialog that offers to sign in with Google open over the blurred world.
    #[serde(default)]
    pub sign_in: bool,
    /// Holds the opening shot (the pull-back from the crashed ship) at this many milliseconds into it.
    #[serde(default)]
    pub intro: Option<f32>,
    /// Opens the world editor's menus over the run, in the state this describes.
    #[serde(default)]
    pub maker: Option<SceneMaker>,
    /// Starts the run in space, as the minigame at `/space` does, instead of in the world.
    #[serde(default)]
    pub space: Option<SceneSpace>,
}

/// What the scenes of this game are made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArmadaScenes;

impl engine::SceneKind for ArmadaScenes {
    type Extras = SceneExtras;
    type Action = SceneAct;
    type Edit = SceneEdit;
    type Phase = ScenePhase;

    fn check(scene: &Scene) -> Result<(), String> {
        if let Some(space) = &scene.extras.space
            && !space.t.is_finite()
        {
            return Err("space.t has to be a finite number of seconds".to_owned());
        }
        for edit in &scene.edits {
            if edit.times() == 0 {
                return Err(format!("an edit on {:?} repeats zero times", edit.at()));
            }
        }
        Ok(())
    }
}

/// One scripted run, as `scene.json` describes it.
pub type Scene = engine::Scene<ArmadaScenes>;

/// One step of a run, in the order the scene lists them.
pub type SceneStep = engine::Step<ArmadaScenes>;

#[cfg(test)]
#[path = "scene.test.rs"]
mod tests;
