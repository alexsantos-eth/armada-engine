use iso::combat::{Muster, RAIDER_KINDS, RaiderKind};
use iso::entities::EntityCatalog;
use iso::lighting::BakePhase;
use iso::maker::{
    ENTITY_CATEGORIES, MAKER_SURFACES, MakerBrush, MakerTool, browse_entities, category_of,
    display_name, listed_index,
};
use iso::terrain::TerrainMaterial;
use macroquad::math::Rect;

/// Space between a menu and the edge of the window.
const MARGIN: f32 = 12.0;
/// Space between two neighbours.
const GAP: f32 = 8.0;
/// Space inside a panel.
const PAD: f32 = 14.0;
/// The gear button's side.
pub(crate) const GEAR_SIDE: f32 = 56.0;
/// The width the HUD's backpack icon takes in the top right corner, and a gap: 56 px at a 20 px margin.
const BACKPACK_ROOM: f32 = 56.0 + 20.0;
/// A window this wide, and wider than tall, docks the panel to the right.
const DOCK_MIN_WIDTH: f32 = 720.0;
/// A panel shorter than this lays the picker out tighter.
const COMPACT_HEIGHT: f32 = 560.0;
/// A window shorter than this gets fingertip targets a little smaller, to leave room.
const TALL_ENOUGH: f32 = 470.0;
/// How many raiders a press on the crowd's buttons adds or takes away.
const CROWD_STEP: i32 = 2;
/// How many results one page of the picker shows at most, whatever the room.
const MAX_ROWS: usize = 6;

/// The two tabs of the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tab {
    Tools,
    Settings,
    /// The seed of the world and the way to start one.
    World,
    /// The raid to call, how big it is and who comes.
    Raids,
}

/// What the panel shows under its tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum View {
    /// The tab's own page.
    Tab,
    /// The entity picker: search, categories and previews.
    Picker,
}

/// What a press on a widget asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    /// A piece that only sits there (a panel, a heading); a press on it is eaten.
    Nothing,
    Open,
    Close,
    Tab(Tab),
    /// Back from the picker to the tools.
    Back,
    Tool(MakerTool),
    Surface(TerrainMaterial),
    Tint(usize),
    Top(Option<usize>),
    Blueprint(usize),
    /// Filters the picker by category; `None` lists all of them.
    Category(Option<usize>),
    /// The category chip of a compact picker: the next category, then all of them again.
    NextCategory,
    /// Goes `1` pages on in the picker, or `-1` back.
    Page(i32),
    Turn,
    Undo,
    /// Focuses the search field.
    Focus,
    Type(char),
    Backspace,
    ClearSearch,
    /// Puts the keyboard away.
    DoneTyping,
    Phase(Option<BakePhase>),
    Jetpack,
    Terrain,
    Overlay,
    FingerPaints,
    /// Focuses the seed field.
    FocusSeed,
    /// Writes a random seed into the field.
    RandomSeed,
    /// Starts the game on the seed in the field, or on a random one when it is empty.
    StartWorld,
    /// Opens the world of the seed in the field in the editor, to edit its terrain.
    EditWorld,
    /// Moves the raid to call that many waves on (or back).
    RaidWave(i32),
    /// Moves the raid to call that many raiders up (or down).
    RaidCrowd(i32),
    /// Lets a kind of raider into the raid to call, or keeps it out.
    RaidKind(RaiderKind),
    /// Calls the raid now.
    RaidCall,
    /// Calls the raid off.
    RaidStop,
}

/// How a widget is painted; the painter maps each to a piece of the kit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Look {
    /// The umber backing of a panel.
    Panel,
    /// The round gear button.
    Gear,
    /// A round close button.
    Close,
    /// A tab or a button: paper, gold when `on`.
    Chip,
    /// A grid cell: a preview over its name, gold when `on`.
    Tile,
    /// A row of the settings: a name with an on/off switch.
    Switch,
    /// The search field.
    Field,
    /// A key of the on-screen keyboard.
    Key,
    /// A gold key (done).
    KeyAccent,
    /// A heading over a group of choices, written on the panel.
    Heading,
    /// A line of text on the panel.
    Text,
}

/// One piece of the menu.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Widget {
    pub(crate) rect: Rect,
    pub(crate) look: Look,
    pub(crate) label: String,
    pub(crate) action: Action,
    /// Whether the choice is the one in hand.
    pub(crate) on: bool,
    /// The sprite shown as a preview, if the widget has one.
    pub(crate) sprite: Option<String>,
}

impl Widget {
    fn new(rect: Rect, look: Look, label: impl Into<String>, action: Action) -> Self {
        Self {
            rect,
            look,
            label: label.into(),
            action,
            on: false,
            sprite: None,
        }
    }

    fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    fn with_sprite(mut self, sprite: Option<String>) -> Self {
        self.sprite = sprite;
        self
    }
}

/// What an open menu remembers.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Menu {
    pub(crate) open: bool,
    pub(crate) tab: Tab,
    pub(crate) view: View,
    pub(crate) search: String,
    /// Whether the search field takes the keys.
    pub(crate) typing: bool,
    pub(crate) category: Option<usize>,
    pub(crate) page: usize,
    /// What the seed field holds.
    pub(crate) seed: String,
    /// Whether the keys go to the seed field instead of the search field.
    pub(crate) on_seed: bool,
    /// The raid the raids tab calls.
    pub(crate) muster: Muster,
}

impl Default for Menu {
    fn default() -> Self {
        Self {
            open: false,
            tab: Tab::Tools,
            view: View::Tab,
            search: String::new(),
            typing: false,
            category: None,
            page: 0,
            seed: String::new(),
            on_seed: false,
            muster: Muster::default(),
        }
    }
}

/// The longest search a field takes.
const SEARCH_LIMIT: usize = 24;
/// The longest seed a field takes: a `u64` has at most 20 digits.
const SEED_LIMIT: usize = 20;

/// The seed a text stands for: its number when it is one.
pub(crate) fn seed_from_text(text: &str) -> Option<u64> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    if let Ok(number) = text.parse::<u64>() {
        return Some(number);
    }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.to_lowercase().bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    Some(hash)
}

impl Menu {
    /// Takes a letter typed into the field: letters, digits, space and underscore, lowercased.
    pub(crate) fn push_char(&mut self, letter: char) {
        if !(letter.is_alphanumeric() || letter == ' ' || letter == '_') {
            return;
        }
        if self.on_seed {
            if letter != ' ' && self.seed.chars().count() < SEED_LIMIT {
                self.seed.extend(letter.to_lowercase());
            }
            return;
        }
        if self.search.chars().count() < SEARCH_LIMIT {
            self.search.extend(letter.to_lowercase());
            self.page = 0;
        }
    }

    pub(crate) fn pop_char(&mut self) {
        if self.on_seed {
            self.seed.pop();
            return;
        }
        self.search.pop();
        self.page = 0;
    }

    /// Opens the picker on its first page.
    pub(crate) fn open_picker(&mut self) {
        self.open = true;
        self.tab = Tab::Tools;
        self.view = View::Picker;
        self.page = 0;
    }

    /// Puts the menu away, and the keyboard with it.
    pub(crate) fn close(&mut self) {
        self.open = false;
        self.typing = false;
        self.on_seed = false;
        self.view = View::Tab;
    }
}

/// The settings the menu shows and changes; the game owns them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Settings {
    /// The light picked by hand; `None` follows the clock.
    pub(crate) phase: Option<BakePhase>,
    pub(crate) jetpack: bool,
    /// Whether the ground is drawn (the `T` key).
    pub(crate) terrain: bool,
    /// Whether the development readout is up (the `H` key).
    pub(crate) overlay: bool,
    /// Whether a finger paints the world; off, it walks with the stick.
    pub(crate) finger_paints: bool,
}

/// How many choices the world offers the brush right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Counts {
    /// Colour zones in the palette of the cell the menu is laid out for.
    pub(crate) tints: usize,
    /// Tops the grass of that cell can grow.
    pub(crate) tops: usize,
}

/// Everything the layout reads besides the menu and the screen.
pub(crate) struct Content<'a> {
    pub(crate) brush: &'a MakerBrush,
    pub(crate) catalog: &'a EntityCatalog,
    pub(crate) counts: Counts,
    pub(crate) settings: Settings,
    /// A touch screen: bigger targets, the on-screen keyboard, the finger switch.
    pub(crate) touch: bool,
    /// Whether a tool has been taken in hand yet; the quick bar waits for one.
    pub(crate) armed: bool,
    /// Whether the game's HUD draws its backpack icon in the top right corner.
    pub(crate) backpack: bool,
    /// Whether a raid called from the panel is under way.
    pub(crate) raiding: bool,
    /// Whether it is night, which brings a bigger crowd.
    pub(crate) night: bool,
}

/// The laid-out menu.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Laid {
    pub(crate) widgets: Vec<Widget>,
    /// How many pages the picker has for the current search (at least one).
    pub(crate) pages: usize,
}

/// The name of a tool on the menu.
pub(crate) fn tool_label(tool: MakerTool) -> String {
    match tool {
        MakerTool::Raise => t("tool.raise"),
        MakerTool::Lower => t("tool.lower"),
        MakerTool::Surface => t("tool.surface"),
        MakerTool::Tint => t("tool.tint"),
        MakerTool::Top => t("tool.top"),
        MakerTool::Place => t("tool.place"),
        MakerTool::Erase => t("tool.erase"),
    }
}

/// The name of a surface on the menu.
pub(crate) fn surface_label(material: TerrainMaterial) -> String {
    match material {
        TerrainMaterial::Grass => t("material.grass"),
        TerrainMaterial::Sand => t("material.sand"),
        TerrainMaterial::Ground => t("material.ground"),
        TerrainMaterial::Path => t("material.path"),
        TerrainMaterial::Stairs => t("material.stairs"),
        TerrainMaterial::Water => t("material.water"),
        TerrainMaterial::Ice => t("material.ice"),
    }
}

/// The lights the settings offer, with the key of the short name each chip carries.
const LIGHTS: [(Option<BakePhase>, &str); 8] = [
    (None, "phase.auto"),
    (Some(BakePhase::Dawn), "phase.dawn"),
    (Some(BakePhase::Morning), "phase.morning"),
    (Some(BakePhase::Day), "phase.day"),
    (Some(BakePhase::Afternoon), "phase.afternoon"),
    (Some(BakePhase::Sunset), "phase.sunset"),
    (Some(BakePhase::Dusk), "phase.dusk"),
    (Some(BakePhase::Night), "phase.night"),
];

/// A text of the editor's menu in the current language.
fn t(key: &str) -> String {
    iso::i18n::tr(&format!("maker.{key}"))
}

/// The rows of the on-screen keyboard.
const KEY_ROWS: [&str; 3] = ["1234567890", "qwertyuiop", "asdfghjkl_"];
const LAST_KEY_ROW: &str = "zxcvbnm";

/// Where the cursor is while a panel is filled top to bottom.
struct Flow {
    left: f32,
    width: f32,
    y: f32,
}

impl Flow {
    /// A row of `count` equal cells of `height`, one under the other; leaves the cursor under the last row.
    fn grid(&mut self, count: usize, columns: usize, height: f32) -> Vec<Rect> {
        let columns = columns.max(1);
        let cell = (self.width - GAP * (columns as f32 - 1.0)) / columns as f32;
        let mut cells = Vec::with_capacity(count);
        for index in 0..count {
            let (row, column) = (index / columns, index % columns);
            cells.push(Rect::new(
                self.left + column as f32 * (cell + GAP),
                self.y + row as f32 * (height + GAP),
                cell,
                height,
            ));
        }
        if count > 0 {
            self.y += count.div_ceil(columns) as f32 * (height + GAP);
        }
        cells
    }

    /// One full-width row of `height`.
    fn row(&mut self, height: f32) -> Rect {
        let rect = Rect::new(self.left, self.y, self.width, height);
        self.y += height + GAP;
        rect
    }
}

/// Whether the panel docks to the right edge of a window instead of rising from the bottom.
fn is_docked(width: f32, height: f32) -> bool {
    width >= DOCK_MIN_WIDTH && width > height
}

/// The panel's rectangle for a window: docked to the right on a wide one.
pub(crate) fn panel_rect(width: f32, height: f32) -> Rect {
    if is_docked(width, height) {
        let panel_width = (width * 0.38).clamp(340.0, 460.0);
        return Rect::new(
            width - panel_width - MARGIN,
            MARGIN,
            panel_width,
            height - 2.0 * MARGIN,
        );
    }
    let panel_width = (width - 2.0 * MARGIN).min(560.0);
    let panel_height = (height * 0.82).min(height - 2.0 * MARGIN);
    Rect::new(
        (width - panel_width) / 2.0,
        height - panel_height - MARGIN,
        panel_width,
        panel_height,
    )
}

/// The gear's rectangle: the top right corner, or just left of the backpack icon when the game's HUD.
pub(crate) fn gear_rect(width: f32, backpack: bool) -> Rect {
    let taken = if backpack { BACKPACK_ROOM } else { 0.0 };
    Rect::new(
        width - GEAR_SIDE - MARGIN - taken,
        MARGIN,
        GEAR_SIDE,
        GEAR_SIDE,
    )
}

/// What the entity in hand is called, with its folder's category.
fn blueprint_name(catalog: &EntityCatalog, index: usize) -> String {
    catalog
        .entities
        .get(index)
        .map_or_else(|| "-".to_owned(), |blueprint| display_name(&blueprint.id))
}

/// Lays the menu out for a window of `screen`.
pub(crate) fn lay_out(menu: &Menu, content: &Content<'_>, screen: (f32, f32)) -> Laid {
    let mut widgets = Vec::new();
    let mut pages = 1;
    let (width, height) = screen;
    let target = if content.touch && height >= TALL_ENOUGH {
        48.0
    } else {
        40.0
    };
    if !menu.open {
        widgets.push(Widget::new(
            gear_rect(width, content.backpack),
            Look::Gear,
            "",
            Action::Open,
        ));
        quick_bar(&mut widgets, content, width, target);
        return Laid { widgets, pages };
    }
    let panel = panel_rect(width, height);
    widgets.push(Widget::new(panel, Look::Panel, "", Action::Nothing));
    let mut flow = Flow {
        left: panel.x + PAD,
        width: panel.w - 2.0 * PAD,
        y: panel.y + PAD,
    };
    let compact = panel.h < COMPACT_HEIGHT;
    let close = Rect::new(flow.left + flow.width - target, flow.y, target, target);
    widgets.push(Widget::new(close, Look::Close, "X", Action::Close));
    let header_width = flow.width - target - GAP;
    match menu.view {
        View::Tab => {
            let tabs = [
                (Tab::Tools, t("tab.tools")),
                (Tab::Settings, t("tab.settings")),
                (Tab::World, t("tab.world")),
                (Tab::Raids, t("tab.raids")),
            ];
            let quarter = (header_width - GAP * 3.0) / 4.0;
            for (index, (tab, label)) in tabs.into_iter().enumerate() {
                let rect = Rect::new(
                    flow.left + index as f32 * (quarter + GAP),
                    flow.y,
                    quarter,
                    target,
                );
                widgets.push(
                    Widget::new(rect, Look::Chip, label, Action::Tab(tab)).on(menu.tab == tab),
                );
            }
        }
        View::Picker => {
            let rect = Rect::new(flow.left, flow.y, header_width, target);
            widgets.push(Widget::new(rect, Look::Chip, t("back"), Action::Back));
        }
    }
    flow.y += target + GAP;
    match (menu.view, menu.tab) {
        (View::Picker, _) => {
            pages = picker(
                &mut widgets,
                menu,
                content,
                &mut flow,
                panel,
                target,
                compact,
            );
        }
        (View::Tab, Tab::Tools) => tools(&mut widgets, content, &mut flow, target),
        (View::Tab, Tab::Settings) => settings(&mut widgets, content, &mut flow, target, compact),
        (View::Tab, Tab::World) => world(&mut widgets, menu, content, &mut flow, target, compact),
        (View::Tab, Tab::Raids) => raids(&mut widgets, menu, content, &mut flow, target, compact),
    }
    let keys_up = menu.typing
        && content.touch
        && (menu.view == View::Picker || (menu.tab == Tab::World && menu.on_seed));
    if menu.view == View::Tab || keys_up {
        let used = flow.y - GAP + PAD - panel.y;
        if used < panel.h {
            let rise = if is_docked(width, height) {
                0.0
            } else {
                panel.h - used
            };
            for widget in widgets.iter_mut().skip(1) {
                widget.rect.y += rise;
            }
            widgets[0].rect = Rect::new(panel.x, panel.y + rise, panel.w, used);
        }
    }
    Laid { widgets, pages }
}

/// The bar that stays on screen once a tool is in hand: the tool and undo.
fn quick_bar(widgets: &mut Vec<Widget>, content: &Content<'_>, width: f32, target: f32) {
    if !content.armed {
        return;
    }
    let room =
        width - GEAR_SIDE - 3.0 * MARGIN - if content.backpack { BACKPACK_ROOM } else { 0.0 };
    let brush = content.brush;
    let mut x = MARGIN;
    let mut y = MARGIN;
    let mut place =
        |widgets: &mut Vec<Widget>, wanted: f32, look, label: String, action, sprite| {
            let wide = wanted.min(room);
            if x > MARGIN && x + wide > MARGIN + room {
                x = MARGIN;
                y += target + GAP;
            }
            let rect = Rect::new(x, y, wide, target);
            x += wide + GAP;
            widgets.push(Widget::new(rect, look, label, action).with_sprite(sprite));
        };
    let name = match brush.tool {
        MakerTool::Place => blueprint_name(content.catalog, brush.blueprint),
        MakerTool::Surface => surface_label(brush.surface).to_owned(),
        tool => tool_label(tool).to_owned(),
    };
    let sprite = (brush.tool == MakerTool::Place)
        .then(|| {
            content
                .catalog
                .entities
                .get(brush.blueprint)
                .map(|blueprint| blueprint.asset.sprite.clone())
        })
        .flatten();
    let tool_action = if brush.tool == MakerTool::Place {
        Action::Tool(MakerTool::Place)
    } else {
        Action::Open
    };
    place(widgets, 170.0, Look::Tile, name, tool_action, sprite);
    place(widgets, 104.0, Look::Chip, t("undo"), Action::Undo, None);
}

/// The tools tab: the tool grid and the choices of the tool in hand.
fn tools(widgets: &mut Vec<Widget>, content: &Content<'_>, flow: &mut Flow, target: f32) {
    let brush = content.brush;
    let cells = flow.grid(MakerTool::ALL.len() + 1, 4, target);
    for (rect, tool) in cells.iter().zip(MakerTool::ALL) {
        let on = content.armed && tool == brush.tool;
        widgets.push(Widget::new(*rect, Look::Chip, tool_label(tool), Action::Tool(tool)).on(on));
    }
    widgets.push(Widget::new(
        cells[MakerTool::ALL.len()],
        Look::Chip,
        t("undo"),
        Action::Undo,
    ));
    let heading = |widgets: &mut Vec<Widget>, flow: &mut Flow, text: &str| {
        let rect = flow.row(target * 0.6);
        widgets.push(Widget::new(rect, Look::Heading, text, Action::Nothing));
    };
    match brush.tool {
        MakerTool::Surface => {
            heading(widgets, flow, &t("head.surface"));
            let cells = flow.grid(MAKER_SURFACES.len(), 3, target);
            for (rect, material) in cells.iter().zip(MAKER_SURFACES) {
                widgets.push(
                    Widget::new(
                        *rect,
                        Look::Chip,
                        surface_label(material),
                        Action::Surface(material),
                    )
                    .on(material == brush.surface),
                );
            }
        }
        MakerTool::Tint => {
            heading(widgets, flow, &t("head.tint"));
            let cells = flow.grid(content.counts.tints, 6, target);
            for (zone, rect) in cells.iter().enumerate() {
                widgets.push(
                    Widget::new(
                        *rect,
                        Look::Chip,
                        format!("{}", zone + 1),
                        Action::Tint(zone),
                    )
                    .on(zone == brush.tint),
                );
            }
        }
        MakerTool::Top => {
            heading(widgets, flow, &t("head.top"));
            let cells = flow.grid(content.counts.tops + 1, 6, target);
            widgets.push(
                Widget::new(cells[0], Look::Chip, t("flat"), Action::Top(None))
                    .on(brush.top.is_none()),
            );
            for (top, rect) in cells.iter().skip(1).enumerate() {
                widgets.push(
                    Widget::new(
                        *rect,
                        Look::Chip,
                        format!("{}", top + 1),
                        Action::Top(Some(top)),
                    )
                    .on(brush.top == Some(top)),
                );
            }
        }
        MakerTool::Place => {
            heading(widgets, flow, &t("head.entity"));
            let rect = flow.row(target + 14.0);
            let sprite = content
                .catalog
                .entities
                .get(brush.blueprint)
                .map(|blueprint| blueprint.asset.sprite.clone());
            widgets.push(
                Widget::new(
                    rect,
                    Look::Tile,
                    blueprint_name(
                        content.catalog,
                        listed_index(content.catalog, brush.blueprint),
                    ),
                    Action::Tool(MakerTool::Place),
                )
                .with_sprite(sprite),
            );
            let cells = flow.grid(2, 2, target);
            widgets.push(Widget::new(
                cells[0],
                Look::Chip,
                t("pick"),
                Action::Tool(MakerTool::Place),
            ));
            widgets.push(Widget::new(cells[1], Look::Chip, t("turn"), Action::Turn));
        }
        MakerTool::Raise | MakerTool::Lower | MakerTool::Erase => {
            let rect = flow.row(target * 0.8);
            widgets.push(Widget::new(
                rect,
                Look::Text,
                t("tap_world"),
                Action::Nothing,
            ));
        }
    }
    if !content.armed {
        let rect = flow.row(target * 0.8);
        widgets.push(Widget::new(
            rect,
            Look::Text,
            t("pick_tool"),
            Action::Nothing,
        ));
    }
}

/// The settings tab: the light, the world and the readout, grouped.
fn settings(
    widgets: &mut Vec<Widget>,
    content: &Content<'_>,
    flow: &mut Flow,
    target: f32,
    compact: bool,
) {
    let settings = content.settings;
    let heading = |widgets: &mut Vec<Widget>, flow: &mut Flow, text: &str| {
        let rect = flow.row(if compact { target * 0.5 } else { target * 0.6 });
        widgets.push(Widget::new(rect, Look::Heading, text, Action::Nothing));
    };
    if !compact {
        heading(widgets, flow, &t("head.daylight"));
    }
    let chip = if compact { target.min(36.0) } else { target };
    let cells = flow.grid(LIGHTS.len(), 4, chip);
    for (rect, (phase, label)) in cells.iter().zip(LIGHTS) {
        widgets.push(
            Widget::new(*rect, Look::Chip, t(label), Action::Phase(phase))
                .on(settings.phase == phase),
        );
    }
    let switch = |widgets: &mut Vec<Widget>, flow: &mut Flow, label: &str, action, on| {
        let rect = flow.row(target);
        widgets.push(Widget::new(rect, Look::Switch, label, action).on(on));
    };
    heading(widgets, flow, &t("head.world"));
    switch(
        widgets,
        flow,
        &t("terrain_visible"),
        Action::Terrain,
        settings.terrain,
    );
    switch(widgets, flow, "Jetpack", Action::Jetpack, settings.jetpack);
    if content.touch {
        switch(
            widgets,
            flow,
            &t("paint_finger"),
            Action::FingerPaints,
            settings.finger_paints,
        );
    }
    if !compact {
        heading(widgets, flow, &t("head.debug"));
    }
    switch(
        widgets,
        flow,
        &t("show_stats"),
        Action::Overlay,
        settings.overlay,
    );
    if !content.touch && !compact {
        let rect = flow.row(target * 0.8);
        widgets.push(Widget::new(
            rect,
            Look::Text,
            "1-7 herramienta · R girar · Ctrl+Z deshacer · H datos",
            Action::Nothing,
        ));
    }
}

/// The world tab: the seed field, a random seed and the button that starts a world with it.
fn world(
    widgets: &mut Vec<Widget>,
    menu: &Menu,
    content: &Content<'_>,
    flow: &mut Flow,
    target: f32,
    compact: bool,
) {
    if !compact {
        let rect = flow.row(target * 0.6);
        widgets.push(Widget::new(rect, Look::Heading, t("seed"), Action::Nothing));
    }
    let text = if menu.on_seed && menu.typing {
        format!("{}|", menu.seed)
    } else if menu.seed.is_empty() {
        t("seed_hint")
    } else {
        menu.seed.clone()
    };
    let field = flow.row(target);
    let editing = menu.typing && menu.on_seed;
    widgets.push(Widget::new(field, Look::Field, text, Action::FocusSeed).on(editing));
    if editing && content.touch {
        keyboard(widgets, flow, target, compact);
        return;
    }
    let cells = flow.grid(3, 3, target);
    widgets.push(Widget::new(
        cells[0],
        Look::Chip,
        t("random"),
        Action::RandomSeed,
    ));
    widgets.push(Widget::new(
        cells[1],
        Look::Chip,
        t("play"),
        Action::StartWorld,
    ));
    widgets.push(Widget::new(
        cells[2],
        Look::Chip,
        t("edit"),
        Action::EditWorld,
    ));
    if !compact {
        let rect = flow.row(target * 0.8);
        widgets.push(Widget::new(
            rect,
            Look::Text,
            t("seed_help"),
            Action::Nothing,
        ));
    }
}

/// The raids tab: the wave and the crowd to call, who comes, and the buttons that call it or call it off.
fn raids(
    widgets: &mut Vec<Widget>,
    menu: &Menu,
    content: &Content<'_>,
    flow: &mut Flow,
    target: f32,
    compact: bool,
) {
    let muster = &menu.muster;
    let heading = |widgets: &mut Vec<Widget>, flow: &mut Flow, text: &str| {
        let rect = flow.row(if compact { target * 0.5 } else { target * 0.6 });
        widgets.push(Widget::new(rect, Look::Heading, text, Action::Nothing));
    };
    let stepper = |widgets: &mut Vec<Widget>, flow: &mut Flow, label: String, less, more| {
        let cells = flow.grid(3, 3, target);
        widgets.push(Widget::new(cells[0], Look::Chip, "-", less));
        widgets.push(Widget::new(cells[1], Look::Text, label, Action::Nothing));
        widgets.push(Widget::new(cells[2], Look::Chip, "+", more));
    };
    heading(widgets, flow, &t("head.raid"));
    let wave = iso::i18n::tr_with("maker.raid.wave", &[("wave", &muster.wave.to_string())]);
    stepper(
        widgets,
        flow,
        wave,
        Action::RaidWave(-1),
        Action::RaidWave(1),
    );
    let crowd = iso::i18n::tr_with(
        "maker.raid.crowd",
        &[("crowd", &muster.crowd_for(content.night).to_string())],
    );
    stepper(
        widgets,
        flow,
        crowd,
        Action::RaidCrowd(-CROWD_STEP),
        Action::RaidCrowd(CROWD_STEP),
    );
    heading(widgets, flow, &t("head.raiders"));
    let cells = flow.grid(RAIDER_KINDS.len(), 4, target);
    for (rect, kind) in cells.iter().zip(RAIDER_KINDS) {
        widgets.push(
            Widget::new(
                *rect,
                Look::Chip,
                t(&format!("raid.kind.{}", kind.name())),
                Action::RaidKind(kind),
            )
            .on(muster.allows(kind)),
        );
    }
    let cells = flow.grid(2, 2, target);
    let call = if content.raiding {
        "raid.again"
    } else {
        "raid.call"
    };
    widgets.push(Widget::new(cells[0], Look::Chip, t(call), Action::RaidCall).on(content.raiding));
    widgets.push(Widget::new(
        cells[1],
        Look::Chip,
        t("raid.stop"),
        Action::RaidStop,
    ));
    if !compact {
        let rect = flow.row(target * 0.8);
        widgets.push(Widget::new(
            rect,
            Look::Text,
            t("raid.help"),
            Action::Nothing,
        ));
    }
}

/// The entity picker: the search field, the categories, the previews and their pager.
fn picker(
    widgets: &mut Vec<Widget>,
    menu: &Menu,
    content: &Content<'_>,
    flow: &mut Flow,
    panel: Rect,
    target: f32,
    compact: bool,
) -> usize {
    let on_screen_keys = menu.typing && content.touch;
    let field_height = target;
    let field = if compact && !on_screen_keys {
        let rect = Rect::new(flow.left, flow.y, flow.width * 0.6, field_height);
        let chip = Rect::new(
            rect.x + rect.w + GAP,
            flow.y,
            flow.width - rect.w - GAP,
            field_height,
        );
        let label = menu.category.map_or_else(
            || t("category.all"),
            |category| ENTITY_CATEGORIES[category].label(),
        );
        widgets.push(Widget::new(chip, Look::Chip, label, Action::NextCategory));
        flow.y += field_height + GAP;
        rect
    } else {
        flow.row(field_height)
    };
    let text = if menu.search.is_empty() && !menu.typing {
        t("search")
    } else if menu.typing {
        format!("{}|", menu.search)
    } else {
        menu.search.clone()
    };
    widgets.push(Widget::new(field, Look::Field, text, Action::Focus).on(menu.typing));
    if on_screen_keys {
        keyboard(widgets, flow, target, compact);
        return 1;
    }
    if !compact {
        let cells = flow.grid(ENTITY_CATEGORIES.len() + 1, 4, target * 0.8);
        widgets.push(
            Widget::new(
                cells[0],
                Look::Chip,
                t("category.all"),
                Action::Category(None),
            )
            .on(menu.category.is_none()),
        );
        for (category, (rect, info)) in cells.iter().skip(1).zip(ENTITY_CATEGORIES).enumerate() {
            widgets.push(
                Widget::new(
                    *rect,
                    Look::Chip,
                    info.label(),
                    Action::Category(Some(category)),
                )
                .on(menu.category == Some(category)),
            );
        }
    }
    let results = browse_entities(content.catalog, &menu.search, menu.category);
    let columns = if flow.width < 400.0 { 3 } else { 4 };
    let tile_width = (flow.width - GAP * (columns as f32 - 1.0)) / columns as f32;
    let tile_height = tile_width * if compact { 0.8 } else { 0.95 };
    let detail_height = target + 6.0;
    let bottom = if compact {
        target
    } else {
        target + GAP + detail_height
    };
    let pager_y = panel.y + panel.h - PAD - bottom;
    let room = pager_y - GAP - flow.y;
    let rows = (((room + GAP) / (tile_height + GAP)).floor().max(1.0) as usize).min(MAX_ROWS);
    let per_page = rows * columns;
    let pages = results.len().div_ceil(per_page).max(1);
    let page = menu.page.min(pages - 1);
    if results.is_empty() {
        let rect = flow.row(target);
        widgets.push(Widget::new(
            rect,
            Look::Text,
            t("nothing_found"),
            Action::Nothing,
        ));
    }
    let shown: Vec<usize> = results
        .iter()
        .copied()
        .skip(page * per_page)
        .take(per_page)
        .collect();
    let cells = flow.grid(shown.len(), columns, tile_height);
    let held = listed_index(content.catalog, content.brush.blueprint);
    for (rect, index) in cells.iter().zip(&shown) {
        let blueprint = &content.catalog.entities[*index];
        widgets.push(
            Widget::new(
                *rect,
                Look::Tile,
                display_name(&blueprint.id),
                Action::Blueprint(*index),
            )
            .on(*index == held)
            .with_sprite(Some(blueprint.asset.sprite.clone())),
        );
    }
    let third = (flow.width - 2.0 * GAP) / 3.0;
    let at = |index: f32| Rect::new(flow.left + index * (third + GAP), pager_y, third, target);
    widgets.push(Widget::new(at(0.0), Look::Chip, t("before"), Action::Page(-1)).on(false));
    widgets.push(Widget::new(
        at(1.0),
        Look::Text,
        format!("{} / {}", page + 1, pages),
        Action::Nothing,
    ));
    widgets.push(Widget::new(at(2.0), Look::Chip, t("more"), Action::Page(1)));
    if !compact {
        let rect = Rect::new(flow.left, pager_y + target + GAP, flow.width, detail_height);
        let sprite = content
            .catalog
            .entities
            .get(content.brush.blueprint)
            .map(|blueprint| blueprint.asset.sprite.clone());
        let name = blueprint_name(content.catalog, held);
        let info = content
            .catalog
            .entities
            .get(content.brush.blueprint)
            .map_or_else(String::new, |blueprint| {
                let width = if blueprint.shape.width > 1 {
                    iso::i18n::tr_with(
                        "maker.info_width",
                        &[("width", &blueprint.shape.width.to_string())],
                    )
                } else {
                    String::new()
                };
                iso::i18n::tr_with(
                    "maker.info",
                    &[
                        ("name", &ENTITY_CATEGORIES[category_of(blueprint)].label()),
                        ("height", &blueprint.shape.height.to_string()),
                        ("length", &blueprint.shape.length.to_string()),
                        ("width", &width),
                    ],
                )
            });
        widgets.push(
            Widget::new(rect, Look::Tile, format!("{name}\n{info}"), Action::Nothing)
                .with_sprite(sprite)
                .on(true),
        );
    }
    pages
}

/// The on-screen keyboard under the field: digits, three rows of letters and the commands.
fn keyboard(widgets: &mut Vec<Widget>, flow: &mut Flow, target: f32, compact: bool) {
    let key_height = if compact { 36.0 } else { target };
    let key_gap = 4.0;
    let key_width = (flow.width - 9.0 * key_gap) / 10.0;
    let row_of = |widgets: &mut Vec<Widget>, flow: &mut Flow, keys: &str, indent: f32| {
        for (index, letter) in keys.chars().enumerate() {
            let rect = Rect::new(
                flow.left + indent + index as f32 * (key_width + key_gap),
                flow.y,
                key_width,
                key_height,
            );
            let label = letter.to_string();
            widgets.push(Widget::new(rect, Look::Key, label, Action::Type(letter)));
        }
        flow.y += key_height + key_gap;
    };
    for keys in KEY_ROWS {
        row_of(widgets, flow, keys, 0.0);
    }
    let backspace_at = flow.y;
    row_of(widgets, flow, LAST_KEY_ROW, (key_width + key_gap) * 0.5);
    let used =
        LAST_KEY_ROW.chars().count() as f32 * (key_width + key_gap) + (key_width + key_gap) * 0.5;
    let rect = Rect::new(
        flow.left + used,
        backspace_at,
        flow.width - used,
        key_height,
    );
    widgets.push(Widget::new(
        rect,
        Look::Key,
        t("key.del"),
        Action::Backspace,
    ));
    let clear = (flow.width - 2.0 * key_gap) * 0.25;
    let space = (flow.width - 2.0 * key_gap) * 0.45;
    let done = flow.width - 2.0 * key_gap - clear - space;
    let mut x = flow.left;
    for (width, look, label, action) in [
        (clear, Look::Key, t("key.clear"), Action::ClearSearch),
        (space, Look::Key, t("key.space"), Action::Type(' ')),
        (done, Look::KeyAccent, t("key.done"), Action::DoneTyping),
    ] {
        let rect = Rect::new(x, flow.y, width, key_height);
        widgets.push(Widget::new(rect, look, label, action));
        x += width + key_gap;
    }
    flow.y += key_height + key_gap;
}

/// The topmost widget with an action under `(x, y)`, if any.
pub(crate) fn widget_at(widgets: &[Widget], x: f32, y: f32) -> Option<&Widget> {
    widgets
        .iter()
        .rev()
        .find(|widget| widget.rect.contains(macroquad::math::vec2(x, y)))
}

/// Whether the pointer is over any piece of the menu, backing included.
pub(crate) fn covers(widgets: &[Widget], x: f32, y: f32) -> bool {
    widget_at(widgets, x, y).is_some()
}

/// The rectangles a touch must not turn into walking or jumping.
pub(crate) fn blocked(widgets: &[Widget], open: bool) -> Vec<Rect> {
    widgets
        .iter()
        .filter(|widget| !open || widget.look == Look::Panel)
        .map(|widget| widget.rect)
        .collect()
}

#[cfg(test)]
#[path = "menu.test.rs"]
mod tests;
