use iso::assets::{AssetManifest, validate_manifest};
use iso::camera::{Camera, CameraFocus};
use iso::entities::{EntityCatalog, validate_catalog};
use iso::grid::{WorldCoord, to_chunk_coord};
use iso::inventory::Tools;
use iso::lighting::phase_at;
use iso::player::physics::{create_player, find_player_spawn, get_player_render_position};
use iso::simulation::FixedStepper;
use iso::terrain::{TerrainConfig, terrain_generator};
use iso::time::WorldClock;
use iso::world::{ChunkArchive, ChunkManager};
use macroquad::prelude::*;

use crate::space::PlanetBackdrop;

use crate::assets::sprites::{SpriteAtlas, SpriteDraw};
use crate::effects::ambient::AmbientParticles;
use crate::effects::emitters::{EffectSpot, Emitters};
use crate::effects::fire::{Fire, FireSpot};
use crate::game::config::{
    CHUNK_RADII, DEFAULT_ZOOM, MAKER_CHUNK, MAX_FRAME_MS, PLAYER_SPRITE, SceneMetrics, WORLD_SEED,
};
use crate::game::ground::ChunkGround;
use crate::game::scene::{PlayerSprite, npc_sheets, player_sheets};
use crate::gui::Route;
use crate::lighting::shadow_view::ShadowScene;
use crate::maker::MakerSession;
use crate::player::body_motion::BodyMotion;
use crate::player::dust_view::DustPuffs;
use crate::player::flip::FlipMotion;
use crate::player::player_view::PlayerAnimation;
use crate::save::{
    boot_seed, load_archive_into_manager, load_save, restore_archive, take_fresh_seed,
};
use crate::services::{MacroquadAudio, MacroquadUi};
use crate::terrain::terrain_view_appearance::TerrainLook;
use crate::terrain::terrain_view_blocks::TerrainFrames;
use crate::touch::touch_controls;
use iso_engine::blocks::BlockArt;
use iso_engine::camera::CameraLook;
use iso_engine::input::PointerLook;
use iso_engine::lighting::BoxMetrics;
use iso_engine::perf::PerfLog;
use iso_engine::presentation::{DepthMap, DepthMaterial, GradeConfig, GradeMaterial, SceneTarget};
use iso_engine::scene::{CloudShadows, SceneConfig, SceneMaterial};
use iso_engine::shadows::SilhouetteMasks;
use iso_engine::touch::TouchControls;
use iso_engine::water::Wake;

/// The pattern of the cloud shadows, relative to the client root.
const CLOUD_SHADOW_SOURCE: &str = "content/images/cloud-shadow.png";

/// Where a manifest path is fetched from.
#[cfg(target_arch = "wasm32")]
pub(crate) fn client_path(path: &str) -> String {
    format!("./{path}")
}

/// Where a manifest path is fetched from.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn client_path(path: &str) -> String {
    crate::app::asset_path(path)
}

/// `manifest`, over the half-size artwork on a `phone` or where the GPU's texture `limit` calls for it.
fn fitting_manifest(manifest: AssetManifest, phone: bool, limit: u32) -> AssetManifest {
    if !iso::assets::wants_lite_atlas(phone, manifest.atlas_size.height, limit) {
        return manifest;
    }
    let lite: iso::assets::LiteAtlas =
        serde_json::from_str(include_str!("../../content/json/assets.lite.json"))
            .expect("lite atlas is valid JSON");
    match iso::assets::lighten_manifest(manifest.clone(), &lite) {
        Ok(light) => light,
        Err(id) => {
            eprintln!("warning: the lite artwork has no {id}; the full one is loaded instead");
            manifest
        }
    }
}

/// The composed game: world, player, camera, artwork and the save in flight.
pub(crate) struct Game {
    pub(crate) manager: ChunkManager,
    pub(crate) archive: ChunkArchive,
    pub(crate) player: iso::player::physics::PlayerState,
    /// The characters of the chunks on show; born from the seed, never saved.
    pub(crate) npcs: iso::npc::Npcs,
    /// Their animation between frames; view state like the player's.
    pub(crate) npc_views: crate::npc::npc_view::NpcViews,
    /// The seed of the world in play, for what is born from it after the boot.
    pub(crate) world_seed: u64,
    pub(crate) camera: Camera,
    pub(crate) camera_focus: CameraFocus,
    pub(crate) stepper: FixedStepper,
    pub(crate) show_terrain: bool,
    pub(crate) last_save: f64,
    pub(crate) unsaved_changes: bool,
    pub(crate) atlas: SpriteAtlas,
    pub(crate) clouds: Option<CloudShadows>,
    pub(crate) light_shafts: crate::lighting::light_shafts::LightShafts,
    pub(crate) shadows: Option<ShadowScene>,
    pub(crate) material: Option<SceneMaterial>,
    pub(crate) grade: Option<GradeMaterial>,
    pub(crate) fire_map: iso_engine::lights::LightMap,
    pub(crate) scene_target: SceneTarget,
    /// The depth pass's material; without it the blur falls back to the height on screen.
    pub(crate) depth_material: Option<DepthMaterial>,
    pub(crate) depth_target: DepthMap,
    /// Where the light of windows and doors is drawn, to be blurred with the scene.
    pub(crate) glow_target: iso_engine::lights::GlowTarget,
    /// The glows of this frame, taken out of the emissive queue for that target.
    pub(crate) glow_queue: Vec<crate::assets::sprites::SpriteDraw>,
    pub(crate) terrain_frames: TerrainFrames,
    pub(crate) terrain_look: TerrainLook,
    pub(crate) player_asset: Option<PlayerSprite>,
    pub(crate) sheets: crate::player::player_view::PlayerSheets,
    /// How many poses each animal's sheets hold.
    pub(crate) npc_sheets: NpcSheets,
    pub(crate) animation: PlayerAnimation,
    pub(crate) body: BodyMotion,
    pub(crate) flip: FlipMotion,
    /// The fade of each entity sprite the player stands behind.
    pub(crate) occlusion: iso::scene_order::OcclusionFades,
    /// The water field of the last frame and what it was built from, kept while that holds.
    pub(crate) water_cache: Option<(
        crate::game::ground::WaterStamp,
        crate::game::ground::WaterField,
    )>,
    pub(crate) drawn_at: (f64, f64),
    pub(crate) dust: DustPuffs,
    /// The motes and fireflies drifting over the world; view state like the dust.
    pub(crate) particles: AmbientParticles,
    /// The sparks and smoke of the campfires in view; view state like the dust.
    pub(crate) fire: Fire,
    /// The fires on screen this frame, gathered while the entities are laid out.
    pub(crate) fire_spots: Vec<FireSpot>,
    /// The swell and foam the swimming player stirs in the water; view state like the dust.
    pub(crate) wake: Wake,
    /// How much of the player's reflection shows, 0 to 1: gone while climbing, fading back after.
    pub(crate) reflection_fade: f32,
    /// The fires that light the view, on screen or just off it, for the light and the shadows.
    pub(crate) lit_fires: Vec<FireSpot>,
    /// The entities in view whose volume a fire can throw a shadow from, gathered with the fires.
    pub(crate) fire_casters: Vec<iso_engine::shadows::FireCaster>,
    /// How strongly a fire's light reads under the grade on screen: faint by day, full at night.
    pub(crate) fire_response: f32,
    /// How far into the night the grade is: the fires shape faces and throw shadows only then.
    pub(crate) night_share: f32,
    /// What the animated entities in view throw off (sparks, steam, leaves); view state.
    pub(crate) emitters: Emitters,
    /// The wisp that floats around the player.
    pub(crate) wisp: crate::effects::wisp::Wisp,
    /// The animated entities on screen this frame, gathered while the entities are laid out.
    pub(crate) effect_spots: Vec<EffectSpot>,
    /// The lit windows of the buildings on screen this frame; they glow only at night.
    pub(crate) window_glows: Vec<crate::effects::windows::WindowGlow>,
    /// The lit windows of each building, by its sprite.
    pub(crate) windows: iso::windows::WindowCatalog,
    pub(crate) draws: Vec<SpriteDraw>,
    /// What glows at night, drawn over the graded scene so the night tint does not darken it.
    pub(crate) emissive: Vec<SpriteDraw>,
    pub(crate) perf: PerfLog,
    pub(crate) audio: MacroquadAudio,
    /// The motion state the audio layer last reacted to, one frame behind `player.motion`.
    pub(crate) look: CameraLook,
    pub(crate) pointer: PointerLook,
    pub(crate) last_motion: Option<iso::player::PlayerMotionType>,
    pub(crate) ui: MacroquadUi,
    pub(crate) touch: TouchControls,
    /// The logical world clock; only the fixed step advances it.
    pub(crate) clock: WorldClock,
    /// A phase picked by hand (the maker's light setting or a scene), overriding the clock.
    pub(crate) phase_override: Option<iso::lighting::BakePhase>,
    pub(crate) tile_metrics: SceneMetrics,
    /// The editing session, on the `/maker` route only; `None` plays the streamed world.
    pub(crate) maker: Option<MakerSession>,
    /// Whether the stats are written over the game as plain text.
    pub(crate) show_overlay: bool,
    /// The seed of a world the editor was asked to start; the frame loop hands it to the boot.
    pub(crate) start_world: Option<crate::maker::WorldStart>,
    /// The scripted run in flight, when a scene file is driving the game; `None` reads input.
    pub(crate) script: Option<crate::testbed::ScriptRun>,
    /// Whether the world streams around the player.
    pub(crate) streams: bool,
    /// Whether this run loads and writes the player's save.
    pub(crate) persists: bool,
    /// Whether what is on screen is generated and its shadows are baked and faded in, as of the end.
    pub(crate) lit: bool,
    /// The chunks the last frame drew, so a scripted report lists what its shots show.
    pub(crate) shown: Vec<iso::grid::ChunkCoord>,
    /// Whether a scripted scene leaves the player out of the picture.
    pub(crate) hide_player: bool,
    /// Whether a scripted scene leaves the wisp and its light out of the picture.
    pub(crate) hide_wisp: bool,
    /// Whether the player is wearing the jetpack: equipment the development surfaces toggle.
    pub(crate) jetpack: bool,
    /// What can be carried, the tools and which entities yield what (`data/items.json`).
    pub(crate) items: iso::items::ItemCatalog,
    /// The player's slots and tools; saved in the save's `systems`.
    pub(crate) carried: iso::inventory::Carried,
    /// What merchants pay and charge (`data/economy.json`).
    pub(crate) economy: iso::economy::EconomyCatalog,
    /// What the player can build besides the defences (`data/building.json`).
    pub(crate) building: iso::building::BuildingCatalog,
    /// The player's coins; saved in the save's `systems`.
    pub(crate) wallet: iso::economy::Wallet,
    /// What this planet pays and charges today and the tools on the shelf; restocked each day.
    pub(crate) market: iso::economy::Market,
    /// The shop the player has open, if any; never saved.
    pub(crate) shop: Option<crate::shop::Shop>,
    /// The shop tab a press just switched to, drawn sunk until the pointer is let go: the list changes size.
    pub(crate) shop_pressed: Option<crate::shop::Tab>,
    /// Pixels of blur behind an open menu this frame (see `iso_engine::presentation::BlurFade`).
    pub(crate) menu_blur: f32,
    /// The opening shot, while it plays; `None` once it is over (or for a run that has none).
    pub(crate) intro: Option<crate::game::intro::Intro>,
    /// The loading screen's picture, which the opening shot fades out of.
    pub(crate) loading_backdrop: Option<PlanetBackdrop>,
    /// A scripted scene's load share, held so the loading screen can be photographed.
    pub(crate) held_share: Option<f32>,
    /// The choice between survival and creative over the blurred world, until the player picks.
    pub(crate) mode_choice: Option<crate::game::mode_choice::ModeChoice>,
    /// The toasts on screen.
    pub(crate) toasts: crate::ui::Toasts,
    /// Whether the gather action was held last frame, to tell a new press from a held one.
    pub(crate) gather_was_held: bool,
    /// The merchant in reach this frame, if any.
    pub(crate) merchant: Option<iso::economy::Merchant>,
    /// The icons floating over the markets on screen, gathered while the entities are laid out.
    pub(crate) market_marks: Vec<crate::shop::MarketMark>,
    /// What a scripted run asked of the shop since the last frame.
    pub(crate) scripted_trade: Vec<iso::testbed::SceneTrade>,
    /// The work on what is in reach; never saved.
    pub(crate) harvester: iso::harvest::Harvester,
    /// Whether the gather button was already held the tick before.
    pub(crate) gathering: bool,
    /// What the harvest did on the last fixed step, for the prompt.
    pub(crate) harvest_status: iso::harvest::HarvestStatus,
    /// The note of the last harvest and how long it stays up, in milliseconds.
    pub(crate) gain_note: Option<(String, f64)>,
    /// The run of pickups the chime climbs with; view state.
    pub(crate) combo: crate::harvest::combo::PickupCombo,
    /// The notes a rarer pickup adds to its chime, still to sound.
    pub(crate) arpeggio: crate::harvest::arpeggio::Arpeggio,
    /// The sparks a pickup throws up around the player.
    pub(crate) pickup_sparks: crate::effects::pickup_sparks::PickupSparks,
    /// The glints the blows strike where the hands land.
    pub(crate) hit_sparks: crate::effects::hit_spark::HitSparks,
    /// The rarity of the pickup whose sparks are yet to be thrown.
    pub(crate) pending_sparks: Option<iso::items::ItemRarity>,
    /// What the player picked up since the last frame was drawn, for the HUD's flights.
    pub(crate) pending_gains: Vec<iso::drops::StackGain>,
    /// The exported UI kit the HUD draws with; `None` when `content/ui/` cannot be loaded.
    pub(crate) clay_skin: Option<crate::ui::ClaySkin>,
    /// The HUD's animations.
    pub(crate) clay_hud: crate::ui::ClayHud,
    /// The raids, the player's upgrades and what it built; saved in the save's `systems`.
    pub(crate) combat: crate::combat::Front,
    /// The guide of the first steps; saved in the save's `systems`.
    pub(crate) guide: crate::guide::GuideView,
    /// The heaps of items lying on the ground; saved in the save's `systems`.
    pub(crate) drops: iso::drops::Drops,
    /// Leaves loose items on the way of a player who explores; never saved.
    pub(crate) forage: iso::drops::Forage,
    /// How long each heap has been on the ground, for its toss and bob; view state.
    pub(crate) drop_views: crate::harvest::drop_view::DropViews,
    /// The shake of what the player strikes and the bursts of chips due; view state.
    pub(crate) impacts: crate::harvest::impact::Impacts,
    /// The pieces each gatherable entity is built from (`content/json/entity-parts.json`).
    pub(crate) entity_parts: iso::debris::PartsCatalog,
    pub(crate) debris: crate::harvest::debris_view::DebrisView,
    /// Real time the wind has been blowing, for the sway of what reacts to it.
    pub(crate) wind_ms: f64,
    /// Real time since a bird last sang, for the gap between calls.
    pub(crate) since_bird_call_ms: f64,
    /// Real milliseconds since a cricket last chirped.
    pub(crate) since_cricket_call_ms: f64,
    /// The draws that decide when a bird sings and which phrase.
    pub(crate) bird_random: iso::random::RandomStream,
}

impl Game {
    /// Boots the game: loads the catalog and the artwork, restores the save if there is one.
    pub(crate) async fn new(
        route: Route,
        scene: Option<&iso::testbed::Scene>,
        landed: Option<u64>,
    ) -> Self {
        let catalog_json = include_str!("../../data/entities.json");
        let catalog: EntityCatalog =
            serde_json::from_str(catalog_json).expect("entity catalog is valid JSON");
        validate_catalog(&catalog).expect("entity catalog validates");
        let items_json = include_str!("../../data/items.json");
        let mut items =
            iso::items::parse_items(items_json, &catalog).expect("item content validates");
        let loading = scene.is_none();
        let plain = crate::ui::LoadingScreen::new(loading, None, None);
        let backdrop = plain
            .during(0.0, async { PlanetBackdrop::load().await.ok() })
            .await;
        let bare = crate::ui::LoadingScreen::new(loading, backdrop.as_ref(), None);
        let clay_skin = bare
            .during(
                0.0,
                crate::ui::ClaySkin::load(
                    client_path,
                    items
                        .item_ids()
                        .into_iter()
                        .chain(items.tool_ids())
                        .chain([crate::combat::BUILD_ICON, crate::ui::GLOVE, "hand"])
                        .chain(crate::ui::MICE)
                        .map(str::to_owned),
                ),
            )
            .await;
        let screen = crate::ui::LoadingScreen::new(loading, backdrop.as_ref(), clay_skin.as_ref());
        screen.show(0.05).await;

        let manifest_json = include_str!("../../content/json/assets.manifest.json");
        let manifest: AssetManifest =
            serde_json::from_str(manifest_json).expect("asset manifest is valid JSON");
        let texture_limit = crate::assets::sprites::max_texture_size();
        let phone =
            iso_engine::device::is_touch_first() || scene.is_some_and(|scene| scene.extras.lite);
        let manifest = fitting_manifest(manifest, phone, texture_limit);
        validate_manifest(&manifest).expect("asset manifest validates");
        let page_count = iso::assets::atlas_page_count(manifest.atlas_size.height);
        let grid = iso::assets::atlas_grid(page_count, texture_limit);
        let stitched = grid.map(|(columns, rows)| {
            crate::assets::sprites::empty_texture(
                columns * iso::assets::ATLAS_PAGE_WIDTH,
                rows * iso::assets::ATLAS_PAGE_HEIGHT,
            )
        });
        let mut page_textures = Vec::new();
        let mut page_origins = Vec::new();
        let mut atlas_bytes = Vec::new();
        for page in 0..page_count {
            let page_path = client_path(&iso::assets::atlas_page_path(&manifest.atlas, page));
            let image = screen
                .during(0.1 / page_count as f32, load_image(&page_path))
                .await
                .unwrap_or_else(|err| panic!("could not load the atlas at {page_path}: {err}"));
            match (&stitched, grid) {
                (Some(texture), Some((columns, _))) => {
                    let (left, top) = iso::assets::atlas_page_origin(page, columns);
                    texture.update_part(
                        &image,
                        left as i32,
                        top as i32,
                        i32::from(image.width),
                        i32::from(image.height),
                    );
                    page_textures.push(texture.clone());
                    page_origins.push((left, top));
                }
                _ => {
                    page_textures.push(Texture2D::from_image(&image));
                    page_origins.push((0, 0));
                }
            }
            let rows = iso::assets::atlas_page_used_rows(manifest.atlas_size.height, page) as usize;
            let colour = rows * usize::from(image.width) * 4;
            atlas_bytes.extend_from_slice(&image.bytes[..colour.min(image.bytes.len())]);
        }
        let page_uv = grid.map_or((1.0, 1.0), |(columns, rows)| {
            (1.0 / columns as f32, 1.0 / rows as f32)
        });
        let atlas_image = Image {
            bytes: atlas_bytes,
            width: iso::assets::ATLAS_PAGE_WIDTH as u16,
            height: manifest.atlas_size.height as u16,
        };
        let mut sheet_textures = Vec::new();
        let mut sheet_paths: Vec<String> = manifest
            .entries
            .iter()
            .filter_map(|entry| entry.texture.clone())
            .collect();
        sheet_paths.sort();
        sheet_paths.dedup();
        let sheets_loaded = screen
            .during(
                0.2,
                iso_engine::loading::load_together(
                    sheet_paths.iter().map(|path| {
                        let path = path.clone();
                        let full_path = client_path(&path);
                        async move { (path, load_texture(&full_path).await) }
                    }),
                    iso_engine::loading::DEFAULT_GROUP,
                ),
            )
            .await;
        for (path, loaded) in sheets_loaded {
            match loaded {
                Ok(texture) => sheet_textures.push((path, texture)),
                Err(err) => eprintln!("warning: could not load the sheet at {path}: {err}"),
            }
        }
        screen.show(0.4).await;
        let mut atlas = SpriteAtlas::new(page_textures, page_origins, sheet_textures, &manifest);
        atlas.measure_cover(
            u32::from(atlas_image.width),
            u32::from(atlas_image.height),
            &atlas_image.bytes,
        );
        let masks = SilhouetteMasks::new(&atlas_image, &manifest);
        drop(atlas_image);
        let clouds = match screen
            .during(0.45, load_texture(&client_path(CLOUD_SHADOW_SOURCE)))
            .await
        {
            Ok(texture) => Some(CloudShadows::new(texture)),
            Err(err) => {
                eprintln!(
                    "warning: could not load the cloud shadows at {CLOUD_SHADOW_SOURCE}: {err}"
                );
                None
            }
        };
        if !atlas.has_white_patch() {
            eprintln!(
                "warning: the atlas has no {}; the shadows still draw, but each one binds a texture \
                 of its own and the scene is no longer one batch",
                crate::assets::sprites::WHITE_PATCH
            );
        }
        let metrics =
            SceneMetrics::for_pointer(iso_engine::device::is_touch_first()).scaled(DEFAULT_ZOOM);
        let tile_metrics = match scene.and_then(|scene| scene.zoom) {
            Some(zoom) => metrics.scaled(zoom),
            None => metrics,
        };
        let shadows = ShadowScene::new(
            phase_at(iso::time::WORLD_START_TICK),
            masks,
            BoxMetrics {
                tile_width: tile_metrics.tile_width,
                box_height: tile_metrics.elevation_step,
            },
        );
        screen.show(0.6).await;
        let material = match SceneMaterial::load(SceneConfig::DEFAULT, shadows.texture()) {
            Ok(material) => {
                material.set_page_uv(page_uv);
                Some(material)
            }
            Err(reason) => {
                eprintln!("warning: {reason}; drawing without baked shadows");
                None
            }
        };
        let grade = match GradeMaterial::load(
            GradeConfig::DEFAULT,
            &crate::rendering::ailment_lens::effect(),
        ) {
            Ok(grade) => Some(grade),
            Err(reason) => {
                eprintln!("warning: {reason}; the scene is presented without its grade");
                None
            }
        };
        let depth_material = match DepthMaterial::load() {
            Ok(depth) => Some(depth),
            Err(reason) => {
                eprintln!("warning: {reason}; the blur follows the height on screen");
                None
            }
        };
        let glow_material = match iso_engine::lights::GlowMaterial::load() {
            Ok(glow) => Some(glow),
            Err(reason) => {
                eprintln!("warning: {reason}; la luz de noche se oculta por esquinas");
                None
            }
        };
        atlas.set_glow_material(glow_material);
        let shadows = material.is_some().then_some(shadows);
        let (terrain_frames, missing_terrain, missing_paths) =
            TerrainFrames::new(|source| BlockArt::find(&atlas, source));
        for material in &missing_terrain {
            eprintln!("warning: the atlas has no block for {material:?}; it will not be drawn");
        }
        for mask in &missing_paths {
            if *mask == 0 {
                eprintln!(
                    "warning: the atlas has no path block for connection mask 0; path columns will not be drawn"
                );
            } else {
                eprintln!(
                    "warning: the atlas has no path block for connection mask {mask}; it will fall back to the plain path block"
                );
            }
        }
        let flushed = crate::save::flush_requested();
        let keeps_save = route.keeps_the_save() && !flushed;
        let (fresh, save) = if route.keeps_the_save() && flushed {
            (Some(crate::save::clock_seed()), None)
        } else if keeps_save {
            let fresh = take_fresh_seed();
            let save = if fresh.is_some() {
                None
            } else {
                load_save().await
            };
            (fresh, save)
        } else {
            (None, None)
        };
        let save = save.filter(|save| {
            landed.is_none_or(|seed| iso::world::saved_seed(&save.systems) == Some(seed))
        });
        screen.show(0.7).await;
        let saved_systems = save.as_ref().map(|save| save.systems.clone());
        let terrain_config = TerrainConfig {
            seed: boot_seed(
                scene.and_then(|scene| scene.seed).or(landed),
                fresh,
                save.as_ref()
                    .and_then(|save| iso::world::saved_seed(&save.systems)),
                WORLD_SEED,
            ),
            ..TerrainConfig::default()
        };
        let world_seed = terrain_config.seed;

        let entity_parts =
            iso::debris::parse_parts(include_str!("../../content/json/entity-parts.json"))
                .expect("entity parts validate");
        let windows =
            iso::windows::parse_windows(include_str!("../../content/json/entity-windows.json"))
                .expect("entity windows validate");
        let mut carried = match saved_systems.as_ref().and_then(|systems| {
            iso::inventory::saved_load(systems, iso::inventory::STARTING_SLOTS, &items)
        }) {
            Some(restored) => {
                for id in &restored.dropped {
                    eprintln!("warning: save carries unknown item or tool {id}; dropped");
                }
                restored.carried
            }
            None => iso::inventory::starting_load(iso::inventory::STARTING_SLOTS, &items),
        };

        let economy_json = include_str!("../../data/economy.json");
        let economy = iso::economy::parse_economy(economy_json, &items, &catalog)
            .expect("economy content validates");
        let wallet = saved_systems
            .as_ref()
            .and_then(iso::economy::saved_wallet)
            .unwrap_or_default();

        let drops = saved_systems
            .as_ref()
            .and_then(|systems| iso::drops::saved_drops(systems, &items))
            .unwrap_or_default();

        let combat_json = include_str!("../../data/combat.json");
        let combat_catalog = iso::combat::parse_combat(combat_json, &items, &catalog)
            .expect("combat content validates");
        combat_catalog.teach_dismantling(&mut items);
        let building_json = include_str!("../../data/building.json");
        let building = iso::building::parse_building(building_json, &items, &catalog)
            .expect("building content validates");
        iso::building::teach_dismantling(&building, &mut items);
        let fight = saved_systems
            .as_ref()
            .and_then(|systems| iso::combat::saved_combat(systems, &combat_catalog, world_seed))
            .unwrap_or_else(|| iso::combat::Combat::new(world_seed));

        let biomes_json = include_str!("../../data/biomes.json");
        let biomes_catalog =
            iso::biomes::parse_biomes(biomes_json, &catalog).expect("biomes content validates");
        let wfc_json = include_str!("../../data/wfc.json");
        let wfc_catalog = iso::entities::wfc::parse_wfc(wfc_json, &catalog, Some(&biomes_catalog))
            .expect("wfc content validates");
        let world_biomes = iso::biomes::WorldBiomes::new(terrain_config.seed, &biomes_catalog);
        let settlements_json = include_str!("../../data/settlements.json");
        let settlements_catalog =
            iso::settlements::parse_settlements(settlements_json, &catalog, &wfc_catalog)
                .expect("settlements content validates");
        let generator =
            terrain_generator(terrain_config).expect("default terrain configuration is valid");
        let world_settlements =
            iso::settlements::WorldSettlements::new(terrain_config.seed, &settlements_catalog)
                .on_ground(generator.clone());
        let spawn_centre = iso::entities::spawn_centre(Some(&world_settlements));

        let (terrain_look, missing_tops) = TerrainLook::new(
            terrain_config.seed,
            |source| BlockArt::find(&atlas, source),
            Some(&world_biomes),
        );
        for source in &missing_tops {
            eprintln!("warning: the atlas has no measured artwork for {source}; it will not grow");
        }

        let mut manager = ChunkManager::with_radii(generator, catalog, CHUNK_RADII);
        manager.set_biomes(world_biomes);
        manager.set_wfc(wfc_catalog);
        manager.set_settlements(world_settlements);
        #[cfg(target_arch = "wasm32")]
        manager.set_placement_budget(iso::world::PlacementBudget {
            now_ms: || get_time() * 1000.0,
            ms_per_tick: 3.0,
        });

        let blank = scene.map_or(route.edits_the_world() && landed.is_none(), |scene| {
            scene.extras.world == iso::testbed::SceneWorld::Blank
        });
        let guide = crate::guide::opening(saved_systems.as_ref(), scene.is_some() || blank);
        if guide.step.is_none() && scene.is_none_or(|scene| !scene.extras.no_gadgets) {
            for gadget in ["compass", "clock"] {
                if carried.belt.count(gadget) == 0 {
                    carried.belt.gain(gadget, &items);
                }
            }
        }
        let archive = if !keeps_save {
            restore_archive(None)
        } else {
            let archive = restore_archive(save);
            if archive.chunks().count() > 0 {
                for id in load_archive_into_manager(&mut manager, &archive) {
                    eprintln!("warning: save refers to unknown entity blueprint {id}; skipped");
                }
            }
            archive
        };

        let asked_centre = scene
            .and_then(|scene| scene.extras.centre)
            .map(|[x, y]| WorldCoord { x, y });
        let generated_centre = if blank {
            iso::grid::to_world_coord(
                MAKER_CHUNK,
                iso::grid::LocalCoord {
                    lx: iso::grid::CHUNK_SIZE / 2,
                    ly: iso::grid::CHUNK_SIZE / 2,
                },
            )
        } else {
            spawn_centre
        };
        let centre = asked_centre.unwrap_or(generated_centre);
        if blank {
            let flat = asked_centre.map_or(MAKER_CHUNK, to_chunk_coord);
            manager.load_columns(
                flat,
                iso::terrain::flat_chunk(flat, 0, iso::terrain::TerrainMaterial::Grass),
            );
            manager.set_single_focus(flat);
        } else {
            manager.set_focus(vec![to_chunk_coord(centre)]);
            for _ in 0..20 {
                manager.tick();
            }
        }

        let ground = ChunkGround { manager: &manager };
        let spawn = find_player_spawn(
            &ground,
            iso::projection::GridPoint {
                x: f64::from(centre.x),
                y: f64::from(centre.y),
            },
        );
        let player = create_player(
            &ground,
            iso::projection::GridPoint {
                x: spawn.x,
                y: spawn.y,
            },
        );

        let spawned = get_player_render_position(&player, 1.0);
        let camera_focus = CameraFocus::new(&spawned);
        let camera = Camera {
            x: spawned.x,
            y: spawned.y,
            zoom: 1.0,
        };

        let player_asset = atlas.asset(PLAYER_SPRITE).and_then(|asset| {
            Some(PlayerSprite {
                frame: asset.frame,
                ink: asset.ink?,
                texture: asset.texture,
            })
        });
        if player_asset.is_none() {
            eprintln!("warning: the atlas has no measured player sprite at {PLAYER_SPRITE}");
        }
        let sheets = player_sheets(&atlas);
        let npc_sheets = NpcSheets {
            crab: npc_sheets(&atlas, crate::game::config::CRAB_ART),
            rabbit: npc_sheets(&atlas, crate::game::config::RABBIT_ART),
            chicken: npc_sheets(&atlas, crate::game::config::CHICKEN_ART),
            hen: npc_sheets(&atlas, crate::game::config::HEN_ART),
            deer: npc_sheets(&atlas, crate::game::config::DEER_ART),
        };
        if sheets.walk_poses.is_none() {
            eprintln!("warning: the atlas has no player sheets; the still figure will be drawn");
        }

        prevent_quit();

        let scene_maker = scene.and_then(|scene| scene.extras.maker.as_ref());
        let maker = (route.edits_the_world() || scene_maker.is_some()).then(|| {
            let session = if blank {
                MakerSession::new(MAKER_CHUNK)
            } else {
                MakerSession::new(to_chunk_coord(centre)).over_world()
            };
            match scene_maker {
                Some(state) => session.opened_by(state, manager.catalog()),
                None => session,
            }
        });

        let audio = screen.during(0.8, MacroquadAudio::load()).await;
        screen.show(1.0).await;
        iso_engine::audio::ask_for_tap();
        let choosing = scene.is_none() && landed.is_none() && matches!(route, Route::Plain);
        if !choosing {
            screen
                .wait_until(crate::ui::TAP, iso_engine::audio::tap_arrived)
                .await;
        }
        let held_share = scene.and_then(|scene| scene.extras.downloading);
        Self {
            manager,
            archive,
            player,
            npcs: iso::npc::Npcs::default(),
            npc_views: crate::npc::npc_view::NpcViews::default(),
            world_seed,
            camera,
            camera_focus,
            stepper: FixedStepper::new(iso::simulation::StepperOptions {
                max_frame_ms: MAX_FRAME_MS,
                ..iso::simulation::StepperOptions::default()
            })
            .expect("the client's stepper options are valid"),
            show_terrain: true,
            jetpack: false,
            last_save: get_time(),
            unsaved_changes: false,
            atlas,
            clouds,
            light_shafts: crate::lighting::light_shafts::LightShafts::new(),
            shadows,
            material,
            grade,
            scene_target: SceneTarget::new(screen_width(), screen_height()),
            depth_material,
            depth_target: DepthMap::new(screen_width(), screen_height()),
            fire_map: iso_engine::lights::LightMap::new(),
            glow_target: iso_engine::lights::GlowTarget::new(screen_width(), screen_height()),
            glow_queue: Vec::new(),
            terrain_frames,
            terrain_look,
            player_asset,
            sheets,
            npc_sheets,
            animation: PlayerAnimation::default(),
            body: BodyMotion::default(),
            flip: FlipMotion::default(),
            occlusion: iso::scene_order::OcclusionFades::default(),
            water_cache: None,
            drawn_at: (spawned.x, spawned.y),
            dust: DustPuffs::new(),
            particles: AmbientParticles::new(WORLD_SEED),
            fire: Fire::default(),
            fire_spots: Vec::new(),
            wake: Wake::default(),
            reflection_fade: 1.0,
            lit_fires: Vec::new(),
            fire_casters: Vec::new(),
            fire_response: iso_engine::lights::LampConfig::DEFAULT.day,
            night_share: 0.0,
            emitters: Emitters::default(),
            wisp: crate::effects::wisp::Wisp::default(),
            effect_spots: Vec::new(),
            window_glows: Vec::new(),
            windows,
            draws: Vec::new(),
            emissive: Vec::new(),
            perf: PerfLog::default(),
            audio,
            look: Default::default(),
            pointer: Default::default(),
            last_motion: None,
            ui: MacroquadUi::default(),
            touch: touch_controls(iso_engine::device::is_touch_first()),
            tile_metrics,
            clock: WorldClock::default(),
            maker,
            show_overlay: scene
                .and_then(|scene| scene.extras.maker.as_ref())
                .is_some_and(|maker| maker.overlay),
            start_world: None,
            script: None,
            streams: !blank,
            persists: keeps_save,
            lit: false,
            shown: Vec::new(),
            hide_player: scene.is_some_and(|scene| scene.extras.hide_player),
            hide_wisp: scene.is_some_and(|scene| scene.extras.hide_wisp),
            phase_override: None,
            wind_ms: 0.0,
            since_bird_call_ms: 0.0,
            since_cricket_call_ms: 0.0,
            bird_random: iso::random::RandomStream::new(world_seed),
            market: iso::economy::Market::open(
                &economy,
                world_seed,
                iso::time::clock_time(iso::time::WorldClock::default().tick).day,
            ),
            economy,
            wallet,
            shop: None,
            shop_pressed: None,
            menu_blur: 0.0,
            held_share,
            mode_choice: if let Some(how) = scene.and_then(|scene| scene.extras.paused.as_deref()) {
                crate::save::preview_cloud(how);
                Some(crate::game::mode_choice::ModeChoice::held_paused())
            } else if scene.is_some_and(|scene| scene.extras.sign_in) {
                Some(crate::game::mode_choice::ModeChoice::held_sign_in())
            } else if scene.is_some_and(|scene| scene.extras.settings) {
                Some(crate::game::mode_choice::ModeChoice::held_settings())
            } else if scene.is_some_and(|scene| scene.extras.modes) {
                Some(crate::game::mode_choice::ModeChoice::held())
            } else {
                choosing.then(crate::game::mode_choice::ModeChoice::new)
            },
            intro: scene
                .and_then(|scene| scene.extras.intro)
                .map(crate::game::intro::Intro::held),
            loading_backdrop: backdrop,
            toasts: crate::ui::Toasts::default(),
            gather_was_held: false,
            merchant: None,
            market_marks: Vec::new(),
            scripted_trade: Vec::new(),
            items,
            carried,
            harvester: iso::harvest::Harvester::default(),
            gathering: false,
            harvest_status: iso::harvest::HarvestStatus::Idle,
            gain_note: None,
            combo: crate::harvest::combo::PickupCombo::default(),
            arpeggio: crate::harvest::arpeggio::Arpeggio::default(),
            pickup_sparks: crate::effects::pickup_sparks::PickupSparks::default(),
            hit_sparks: crate::effects::hit_spark::HitSparks::default(),
            pending_sparks: None,
            pending_gains: Vec::new(),
            clay_skin,
            clay_hud: crate::ui::ClayHud::default(),
            building,
            combat: crate::combat::Front::new(combat_catalog, fight, scene.is_none() && !blank),
            guide: crate::guide::GuideView::new(guide),
            impacts: crate::harvest::impact::Impacts::default(),
            entity_parts,
            debris: crate::harvest::debris_view::DebrisView::default(),
            drop_views: crate::harvest::drop_view::DropViews::landed(drops.list()),
            drops,
            forage: iso::drops::Forage::new(iso::terrain::derive_seed(world_seed, "forage")),
        }
    }
}

#[cfg(test)]
#[path = "state.test.rs"]
mod tests;

/// How many poses the sheets of each animal hold, read once from the atlas.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct NpcSheets {
    pub(crate) crab: crate::player::player_view::PlayerSheets,
    pub(crate) rabbit: crate::player::player_view::PlayerSheets,
    pub(crate) chicken: crate::player::player_view::PlayerSheets,
    pub(crate) hen: crate::player::player_view::PlayerSheets,
    pub(crate) deer: crate::player::player_view::PlayerSheets,
}

impl NpcSheets {
    /// The sheets of `kind`.
    pub(crate) fn of(&self, kind: iso::npc::NpcKind) -> crate::player::player_view::PlayerSheets {
        match kind {
            iso::npc::NpcKind::Crab => self.crab,
            iso::npc::NpcKind::Rabbit => self.rabbit,
            iso::npc::NpcKind::Chicken => self.chicken,
            iso::npc::NpcKind::Hen => self.hen,
            iso::npc::NpcKind::Deer => self.deer,
        }
    }
}
