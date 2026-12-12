//! The editing session: the brush in hand, the menu, the pointer over the chunk and the strokes
//! taken.

use iso::grid::{CHUNK_SIZE, ChunkCoord, WorldCoord, to_chunk_coord, to_world_coord};
use iso::lighting::BakePhase;
use iso::maker::{
    MAKER_MAX_ELEVATION, MAKER_MIN_ELEVATION, MakerBrush, MakerStroke, MakerTool, apply_brush,
    pick_column, restore, snapshot,
};
use iso::projection::{GridPoint, ProjectionConfig, ScreenPoint, project_grid_point};
use iso::terrain::TerrainMaterial;
use iso::world::ChunkManager;
use macroquad::prelude::*;

use crate::assets::sprites::SpriteAtlas;
use crate::maker::menu::{
    Action, Content, Counts, Laid, Menu, Settings, Tab, View, blocked, covers, lay_out,
    seed_from_text, widget_at,
};
use crate::terrain::terrain_view_appearance::TerrainLook;
use crate::ui::ClaySkin;

/// How many strokes can be taken back.
const HISTORY_STEPS: usize = 40;

/// Which tool a key press takes in hand: the number keys, in the order of the panel.
fn tool_for_key(pressed: impl Fn(KeyCode) -> bool) -> Option<MakerTool> {
    const KEYS: [(KeyCode, MakerTool); 7] = [
        (KeyCode::Key1, MakerTool::Raise),
        (KeyCode::Key2, MakerTool::Lower),
        (KeyCode::Key3, MakerTool::Surface),
        (KeyCode::Key4, MakerTool::Tint),
        (KeyCode::Key5, MakerTool::Top),
        (KeyCode::Key6, MakerTool::Place),
        (KeyCode::Key7, MakerTool::Erase),
    ];
    KEYS.into_iter()
        .find_map(|(key, tool)| pressed(key).then_some(tool))
}

/// The next of `len` choices after `current`, wrapping around; `current` when there are none.
fn cycled(current: usize, len: usize, forward: bool) -> usize {
    if len == 0 {
        return current;
    }
    let current = current.min(len - 1);
    if forward {
        (current + 1) % len
    } else {
        (current + len - 1) % len
    }
}

/// The next top after `current` out of `tops`, with the plain block as one more choice.
fn cycled_top(current: Option<usize>, tops: usize, forward: bool) -> Option<usize> {
    if tops == 0 {
        return None;
    }
    let at = current.map_or(0, |top| top.min(tops - 1) + 1);
    let next = cycled(at, tops + 1, forward);
    (next > 0).then(|| next - 1)
}

/// What to tell the maker after a stroke: nothing, unless a tool that can be refused was.
fn note_for(stroke: MakerStroke, tool: MakerTool) -> &'static str {
    match (stroke, tool) {
        (MakerStroke::Nothing, MakerTool::Place) => "maker.note.no_room",
        _ => "",
    }
}

/// The words of a note: its text in the current language, nothing for no note.
fn note_text(note: &str) -> String {
    if note.is_empty() {
        String::new()
    } else {
        iso::i18n::tr(note)
    }
}

/// Whether any of the presses of this frame lands on a piece of the menu, laid out as it was when
/// the press happened (before the press changed it).
fn press_lands_on_menu(widgets: &[crate::maker::menu::Widget], taps: &[(f32, f32)]) -> bool {
    taps.iter().any(|(x, y)| covers(widgets, *x, *y))
}

/// How long a note stays up, in milliseconds.
const NOTE_MS: f64 = 2200.0;

/// A setting the game owns that the menu asked to change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Change {
    Phase(Option<BakePhase>),
    Jetpack,
    Terrain,
    Overlay,
}

/// A world the editor was asked to open on a seed, to play or to edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WorldStart {
    pub(crate) seed: u64,
    /// Whether it opens in the editor, not as the plain game.
    pub(crate) edit: bool,
}

/// What a frame of editing asks of the game.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct MakerOutcome {
    /// The chunk whose light has to be baked again, if a stroke changed it.
    pub(crate) rebake: Option<ChunkCoord>,
    /// The settings the menu flipped.
    pub(crate) changes: Vec<Change>,
    /// The world the player asked to open.
    pub(crate) start: Option<WorldStart>,
}

/// Everything one frame of editing reaches into.
pub(crate) struct MakerFrame<'a> {
    pub(crate) manager: &'a mut ChunkManager,
    pub(crate) look: &'a mut TerrainLook,
    pub(crate) projection: ProjectionConfig,
    /// The game's settings as they stand; `finger_paints` is the session's own.
    pub(crate) settings: Settings,
    /// Whether the touch controls are on screen.
    pub(crate) touch: bool,
}

/// The editing session over one chunk.
pub(crate) struct MakerSession {
    /// The chunk this session edits; strokes outside it are refused.
    pub(crate) chunk: ChunkCoord,
    /// Whether the session edits every chunk of a streamed world, not just `chunk`.
    anywhere: bool,
    brush: MakerBrush,
    history: iso::maker::History,
    menu: Menu,
    laid: Laid,
    /// Whether a tool has been taken in hand: until then the world is only looked at.
    armed: bool,
    /// Whether a finger paints the world on a touch screen instead of walking.
    finger_paints: bool,
    hovered: Option<WorldCoord>,
    /// Whether the press in progress began on the menu.
    pressed_menu: bool,
    /// The presses of this frame that landed on the menu, as it was before they changed it.
    eaten: Vec<(f32, f32)>,
    /// The cell this drag has already painted, so holding the button does not stack strokes.
    painted: Option<WorldCoord>,
    note: &'static str,
    note_left: f64,
}

impl MakerSession {
    /// A session with the default brush over `chunk`, with every menu put away.
    pub(crate) fn new(chunk: ChunkCoord) -> Self {
        Self {
            chunk,
            anywhere: false,
            brush: MakerBrush::default(),
            history: iso::maker::History::new(HISTORY_STEPS),
            menu: Menu::default(),
            laid: Laid {
                widgets: Vec::new(),
                pages: 1,
            },
            armed: false,
            finger_paints: true,
            hovered: None,
            pressed_menu: false,
            eaten: Vec::new(),
            painted: None,
            note: "",
            note_left: 0.0,
        }
    }

    /// A session over a streamed world: any chunk the world has loaded can be edited.
    pub(crate) fn over_world(mut self) -> Self {
        self.anywhere = true;
        self
    }

    /// A session that starts as a scene file describes: its menu open, its tool in hand.
    pub(crate) fn opened_by(
        mut self,
        scene: &iso::testbed::SceneMaker,
        catalog: &iso::entities::EntityCatalog,
    ) -> Self {
        use iso::testbed::SceneMakerMenu;
        let tool = scene.tool.as_deref().and_then(|name| {
            iso::maker::MAKER_TOOLS
                .into_iter()
                .find(|tool| format!("{tool:?}").eq_ignore_ascii_case(name))
        });
        if let Some(tool) = tool {
            self.brush.tool = tool;
            self.armed = true;
        }
        if let Some(index) = scene.blueprint.as_deref().and_then(|id| {
            catalog
                .entities
                .iter()
                .position(|blueprint| blueprint.id == id)
        }) {
            self.brush.blueprint = index;
        }
        match scene.menu {
            SceneMakerMenu::Closed => {}
            SceneMakerMenu::Tools => self.menu.open = true,
            SceneMakerMenu::Picker => self.menu.open_picker(),
            SceneMakerMenu::Settings => {
                self.menu.open = true;
                self.menu.tab = Tab::Settings;
            }
            SceneMakerMenu::World => {
                self.menu.open = true;
                self.menu.tab = Tab::World;
            }
        }
        self.menu.search.clone_from(&scene.search);
        self.menu.category = scene.category;
        self.menu.page = scene.page;
        self.menu.typing = scene.typing;
        self
    }

    /// The seed a started world gets: the one in the field, or a random one when it is empty.
    fn start_seed(&self) -> u64 {
        seed_from_text(&self.menu.seed).unwrap_or_else(crate::save::clock_seed)
    }

    /// Whether the editor's menu is open, and with it nothing outside the menu may act.
    pub(crate) fn menu_open(&self) -> bool {
        self.menu.open
    }

    /// Whether the search field is taking the keys, so nothing else may read them.
    pub(crate) fn typing(&self) -> bool {
        self.menu.typing
    }

    /// Whether a point is on a piece of the menu, so a press there belongs to the menu and to
    /// nothing drawn under it (the backpack icon, for one).
    pub(crate) fn covers(&self, x: f32, y: f32) -> bool {
        self.eaten.contains(&(x, y)) || covers(&self.laid.widgets, x, y)
    }

    /// The rectangles a touch must not turn into walking or jumping: the menu where a finger is on
    /// it, and the whole screen when fingers paint.
    pub(crate) fn touch_blocks(&self, touch: bool) -> Vec<Rect> {
        if self.menu.open || (touch && self.finger_paints) {
            return vec![Rect::new(0.0, 0.0, screen_width(), screen_height())];
        }
        blocked(&self.laid.widgets, self.menu.open)
    }

    /// Says something to the maker for a moment: `note` is the key of the text.
    fn say(&mut self, note: &'static str) {
        self.note = note;
        self.note_left = if note.is_empty() { 0.0 } else { NOTE_MS };
    }

    /// The centre cell of the edited chunk: where the menu reads how many choices the world offers,
    /// so the palettes it lists are the ones this chunk is painted from.
    fn centre(&self) -> WorldCoord {
        if self.anywhere
            && let Some(cell) = self.hovered
        {
            return cell;
        }
        to_world_coord(
            self.chunk,
            iso::grid::LocalCoord {
                lx: CHUNK_SIZE / 2,
                ly: CHUNK_SIZE / 2,
            },
        )
    }

    /// Takes a tool in hand; the placing tool opens the picker when the menu is up.
    fn take_tool(&mut self, tool: MakerTool) {
        self.brush.tool = tool;
        self.armed = true;
        self.say("");
        if tool == MakerTool::Place {
            self.menu.open_picker();
        } else if self.menu.view == View::Picker {
            self.menu.view = View::Tab;
            self.menu.typing = false;
        }
    }

    /// Lays the menu out, reads the keyboard and the pointer, and applies at most one stroke.
    pub(crate) fn update(&mut self, frame: MakerFrame<'_>, frame_ms: f64) -> MakerOutcome {
        let mut outcome = MakerOutcome::default();
        self.note_left = (self.note_left - frame_ms).max(0.0);
        if self.note_left == 0.0 {
            self.note = "";
        }
        let centre = self.centre();
        let counts = Counts {
            tints: frame
                .look
                .tint_zones(TerrainMaterial::Grass, centre.x, centre.y),
            tops: frame.look.top_count(),
        };
        let mut settings = frame.settings;
        settings.finger_paints = self.finger_paints;
        let screen = (screen_width(), screen_height());
        let lay = |session: &Self, catalog: &iso::entities::EntityCatalog| {
            let content = Content {
                brush: &session.brush,
                catalog,
                counts,
                settings,
                touch: frame.touch,
                armed: session.armed,
                backpack: session.anywhere,
            };
            lay_out(&session.menu, &content, screen)
        };
        self.laid = lay(self, frame.manager.catalog());
        self.menu.page = self.menu.page.min(self.laid.pages - 1);

        // Letters typed into the field; the queue is drained every frame so that what was
        // typed while the field was not listening never turns up later.
        let mut typed = Vec::new();
        while let Some(letter) = get_char_pressed() {
            typed.push(letter);
        }
        if self.menu.typing {
            for letter in typed {
                self.menu.push_char(letter);
            }
            if is_key_pressed(KeyCode::Backspace) {
                self.menu.pop_char();
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Escape) {
                self.menu.typing = false;
            }
        } else {
            self.read_keys(&frame, counts, &mut outcome);
        }

        let taps = crate::game::shop::pointer_taps();
        if press_lands_on_menu(&self.laid.widgets, &taps) {
            self.pressed_menu = true;
        }
        self.eaten.clear();
        for (x, y) in taps {
            let Some(action) = widget_at(&self.laid.widgets, x, y).map(|widget| widget.action)
            else {
                if self.menu.typing {
                    self.menu.typing = false;
                }
                continue;
            };
            self.eaten.push((x, y));
            if !matches!(
                action,
                Action::Focus
                    | Action::FocusSeed
                    | Action::Type(_)
                    | Action::Backspace
                    | Action::ClearSearch
                    | Action::Nothing
            ) {
                self.menu.typing = false;
            }
            self.press(action, frame.manager, frame.look, &mut outcome);
        }
        self.laid = lay(self, frame.manager.catalog());

        let (pointer_x, pointer_y) = mouse_position();
        if self.menu.open {
            // An open menu is modal: nothing outside it reaches the world, and a press that is
            // still down when it closes is not a stroke.
            self.hovered = None;
            self.painted = None;
            self.pressed_menu = is_mouse_button_down(MouseButton::Left);
            return outcome;
        }
        if covers(&self.laid.widgets, pointer_x, pointer_y) {
            self.hovered = None;
            return outcome;
        }
        if frame.touch && !self.finger_paints {
            self.hovered = None;
            return outcome;
        }
        self.hovered = pick_column(
            ScreenPoint {
                x: f64::from(pointer_x),
                y: f64::from(pointer_y),
            },
            frame.projection,
            MAKER_MIN_ELEVATION..=MAKER_MAX_ELEVATION,
            |cell| {
                frame
                    .manager
                    .column_at(cell.x, cell.y)
                    .map(|column| column.elevation)
            },
        );

        if !is_mouse_button_down(MouseButton::Left) {
            self.painted = None;
            self.pressed_menu = false;
            return outcome;
        }
        if !self.armed || self.pressed_menu {
            return outcome;
        }
        let Some(cell) = self.hovered else {
            return outcome;
        };
        let chunk = if self.anywhere {
            to_chunk_coord(cell)
        } else {
            self.chunk
        };
        if to_chunk_coord(cell) != chunk {
            self.say("maker.note.one_chunk");
            return outcome;
        }
        if is_mouse_button_pressed(MouseButton::Left)
            && let Some(step) = snapshot(frame.manager, frame.look.dressing_mut(), chunk)
        {
            self.history.record(step);
        }
        if self.painted == Some(cell) {
            return outcome;
        }
        self.painted = Some(cell);
        let stroke = apply_brush(frame.manager, frame.look.dressing_mut(), &self.brush, cell);
        self.say(note_for(stroke, self.brush.tool));
        if matches!(stroke, MakerStroke::Terrain | MakerStroke::Entities) {
            outcome.rebake = Some(chunk);
        }
        outcome
    }

    /// The keyboard shortcuts of the editor, read while the search field is not typing.
    fn read_keys(&mut self, frame: &MakerFrame<'_>, counts: Counts, outcome: &mut MakerOutcome) {
        if let Some(tool) = tool_for_key(is_key_pressed) {
            self.take_tool(tool);
        }
        if is_key_pressed(KeyCode::Escape) {
            if self.menu.open {
                self.menu.close();
            } else {
                self.menu.open = true;
            }
        }
        if is_key_pressed(KeyCode::R) {
            self.brush.turn(frame.manager.catalog());
        }
        for (key, forward) in [(KeyCode::RightBracket, true), (KeyCode::LeftBracket, false)] {
            if is_key_pressed(key) {
                self.brush.blueprint = cycled(
                    self.brush.blueprint,
                    frame.manager.catalog().entities.len(),
                    forward,
                );
            }
        }
        for (key, forward) in [(KeyCode::Period, true), (KeyCode::Comma, false)] {
            if is_key_pressed(key) {
                self.brush.top = cycled_top(self.brush.top, counts.tops, forward);
            }
        }
        for (key, forward) in [(KeyCode::Equal, true), (KeyCode::Minus, false)] {
            if is_key_pressed(key) {
                self.brush.tint = cycled(self.brush.tint, counts.tints, forward);
            }
        }
        if is_key_pressed(KeyCode::H) {
            outcome.changes.push(Change::Overlay);
        }
    }

    /// Applies a press on a piece of the menu.
    fn press(
        &mut self,
        action: Action,
        manager: &mut ChunkManager,
        look: &mut TerrainLook,
        outcome: &mut MakerOutcome,
    ) {
        match action {
            Action::Nothing => {}
            Action::Open => self.menu.open = true,
            Action::Close => self.menu.close(),
            Action::Tab(tab) => {
                self.menu.tab = tab;
                self.menu.view = View::Tab;
            }
            Action::Back => {
                self.menu.view = View::Tab;
                self.menu.tab = Tab::Tools;
            }
            Action::Tool(MakerTool::Place) if !self.menu.open => {
                self.brush.tool = MakerTool::Place;
                self.armed = true;
                self.menu.open_picker();
            }
            Action::Tool(tool) => self.take_tool(tool),
            Action::Surface(material) => {
                self.brush.surface = material;
                self.brush.tool = MakerTool::Surface;
                self.armed = true;
            }
            Action::Tint(zone) => self.brush.tint = zone,
            Action::Top(top) => self.brush.top = top,
            Action::Blueprint(index) => {
                self.brush.blueprint = index;
                self.brush.tool = MakerTool::Place;
                self.armed = true;
                // On a touch screen the picker covers the world; the choice puts it away.
                if self.touch_sheet() {
                    self.menu.close();
                }
            }
            Action::Category(category) => {
                self.menu.category = category;
                self.menu.page = 0;
            }
            Action::NextCategory => {
                let next = self.menu.category.map_or(0, |category| category + 1);
                self.menu.category = (next < iso::maker::ENTITY_CATEGORIES.len()).then_some(next);
                self.menu.page = 0;
            }
            Action::Page(step) => {
                let page = self.menu.page as i32 + step;
                self.menu.page = page.clamp(0, self.laid.pages as i32 - 1) as usize;
            }
            Action::Turn => {
                self.brush.turn(manager.catalog());
            }
            Action::Undo => {
                if let Some(chunk) = self.undo(manager, look) {
                    outcome.rebake = Some(chunk);
                }
            }
            Action::Focus => {
                self.menu.typing = true;
                self.menu.on_seed = false;
            }
            Action::FocusSeed => {
                self.menu.typing = true;
                self.menu.on_seed = true;
            }
            Action::RandomSeed => self.menu.seed = crate::save::clock_seed().to_string(),
            Action::StartWorld => {
                outcome.start = Some(WorldStart {
                    seed: self.start_seed(),
                    edit: false,
                });
            }
            Action::EditWorld => {
                outcome.start = Some(WorldStart {
                    seed: self.start_seed(),
                    edit: true,
                });
            }
            Action::Type(letter) => self.menu.push_char(letter),
            Action::Backspace => self.menu.pop_char(),
            Action::ClearSearch => {
                if self.menu.on_seed {
                    self.menu.seed.clear();
                } else {
                    self.menu.search.clear();
                    self.menu.page = 0;
                }
            }
            Action::DoneTyping => {
                self.menu.typing = false;
                self.menu.on_seed = false;
            }
            Action::Phase(phase) => outcome.changes.push(Change::Phase(phase)),
            Action::Jetpack => outcome.changes.push(Change::Jetpack),
            Action::Terrain => outcome.changes.push(Change::Terrain),
            Action::Overlay => outcome.changes.push(Change::Overlay),
            Action::FingerPaints => self.finger_paints = !self.finger_paints,
        }
    }

    /// Whether the open menu is a sheet over the world, as it is on a touch screen.
    fn touch_sheet(&self) -> bool {
        self.laid.widgets.iter().any(|widget| {
            widget.look == crate::maker::menu::Look::Panel && widget.rect.w >= screen_width() - 40.0
        })
    }

    /// Takes the last stroke back, and says whether the light has to be baked again.
    fn undo(&mut self, manager: &mut ChunkManager, look: &mut TerrainLook) -> Option<ChunkCoord> {
        let Some(step) = self.history.undo() else {
            self.say("maker.note.nothing_to_undo");
            return None;
        };
        let chunk = step.coord();
        restore(manager, look.dressing_mut(), chunk, step);
        Some(chunk)
    }

    /// Paints the cell under the pointer, the menu and the note, over the finished scene.
    pub(crate) fn draw(
        &self,
        manager: &ChunkManager,
        projection: ProjectionConfig,
        skin: Option<&ClaySkin>,
        atlas: &SpriteAtlas,
    ) {
        if self.armed
            && let Some(cell) = self.hovered
            && let Some(column) = manager.column_at(cell.x, cell.y)
        {
            let corner = |dx: f64, dy: f64| {
                let point = project_grid_point(
                    GridPoint {
                        x: f64::from(cell.x) + dx,
                        y: f64::from(cell.y) + dy,
                    },
                    projection,
                );
                let step = projection
                    .elevation_step
                    .unwrap_or(projection.tile_height / 2.0);
                vec2(
                    point.x as f32,
                    (point.y - f64::from(column.elevation) * step) as f32,
                )
            };
            let outline = [
                corner(0.0, 0.0),
                corner(1.0, 0.0),
                corner(1.0, 1.0),
                corner(0.0, 1.0),
            ];
            for index in 0..outline.len() {
                let from = outline[index];
                let to = outline[(index + 1) % outline.len()];
                draw_line(from.x, from.y, to.x, to.y, 2.0, GOLD);
            }
        }
        crate::ui::draw_maker_menu(skin, atlas, &self.laid.widgets, &note_text(self.note));
    }
}

#[cfg(test)]
#[path = "session.test.rs"]
mod tests;
