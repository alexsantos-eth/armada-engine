use super::lessons::Lessons;
use super::steps::{Guide, GuideStep};

/// The key of the guide's part inside a save's `systems`.
pub const GUIDE_PART: &str = "guide";
/// The version of the guide part this engine writes and reads.
pub const GUIDE_PART_VERSION: u32 = 1;

#[derive(serde::Serialize, serde::Deserialize)]
struct RawPart {
    version: u32,
    step: Option<GuideStep>,
    waited: u32,
    #[serde(default)]
    learnt: Lessons,
}

/// `systems` with the guide written into it; other parts are kept as they are.
pub fn with_guide(mut systems: serde_json::Value, guide: &Guide) -> serde_json::Value {
    let part = RawPart {
        version: GUIDE_PART_VERSION,
        step: guide.step,
        waited: guide.waited,
        learnt: guide.lessons.clone(),
    };
    let value = serde_json::to_value(part).unwrap_or(serde_json::Value::Null);
    if let Some(object) = systems.as_object_mut() {
        object.insert(GUIDE_PART.to_owned(), value);
        return systems;
    }
    serde_json::json!({ GUIDE_PART: value })
}

/// The guide a save's `systems` records, or `None` when it predates the part or has another version.
pub fn saved_guide(systems: &serde_json::Value) -> Option<Guide> {
    let part: RawPart = serde_json::from_value(systems.get(GUIDE_PART)?.clone()).ok()?;
    (part.version == GUIDE_PART_VERSION).then_some(Guide {
        step: part.step,
        waited: part.waited,
        lessons: part.learnt,
    })
}

#[cfg(test)]
#[path = "part.test.rs"]
mod tests;
