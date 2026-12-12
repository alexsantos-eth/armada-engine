//! What the HUD is told about the harvest: the slots, the work progress while it is under way and
//! where it sits (above the player), the desktop action button and the full-inventory note.

use crate::ui::{UiAction, UiFrame, UiGain, UiStack, UiTool};
use iso::drops::StackGain;
use iso::harvest::{HarvestStatus, HarvestTarget};
use iso::inventory::Carried;
use iso::items::{ItemCatalog, ItemRarity, ToolKind};

/// The tool and the verb of holding a blueprint's harvest.
fn action_of(blueprint: &str, carried: &Carried, items: &ItemCatalog) -> UiAction {
    let tool = items.harvest_rule(blueprint).and_then(|rule| rule.tool);
    let verb = match tool {
        Some(ToolKind::Axe) => "axe",
        Some(ToolKind::Pickaxe) => "pickaxe",
        Some(ToolKind::Net) => "net",
        None => "hand",
    };
    let id = tool
        .and_then(|kind| {
            carried
                .toolbelt
                .best(kind, items)
                .or_else(|| items.first_tool(kind))
        })
        .map_or("hand", |tool| tool.id.as_str());
    UiAction {
        tool: id.into(),
        verb: iso::i18n::tr(&format!("action.{verb}")),
    }
}

/// The button next to a market: the hand and the verb of opening the shop.
fn trade_action() -> UiAction {
    UiAction {
        tool: "hand".into(),
        verb: iso::i18n::tr("action.trade"),
    }
}

/// The name of what the harvest yields: the first yield's item, as the catalog names it.
fn yield_name(target: &HarvestTarget, items: &ItemCatalog) -> Option<String> {
    items
        .harvest_rule(&target.blueprint)
        .and_then(|rule| rule.yields.first())
        .and_then(|yielded| items.item(&yielded.item))
        .map(|def| def.label())
}

/// The HUD frame for what the player carries, the harvest's `status`, the hotbar's `note` (only the
/// full-inventory one goes out) and whether the touch controls are on screen.
pub(crate) fn hud_frame(
    carried: &Carried,
    items: &ItemCatalog,
    status: &HarvestStatus,
    note: Option<&str>,
    touch: bool,
    progress_at: Option<(f32, f32)>,
    trade: bool,
) -> UiFrame {
    let (progress, progress_name, action) = match status {
        HarvestStatus::Ready { target } | HarvestStatus::Approaching { target } => (
            None,
            yield_name(target, items),
            Some(action_of(&target.blueprint, carried, items)),
        ),
        HarvestStatus::Working {
            target,
            progress,
            total,
        } => (
            Some((*progress as f32 / (*total).max(1) as f32 * 100.0).round() / 100.0),
            yield_name(target, items),
            Some(action_of(&target.blueprint, carried, items)),
        ),
        HarvestStatus::Idle | HarvestStatus::Done { .. } | HarvestStatus::Blocked { .. } => {
            (None, None, None)
        }
    };
    // Next to a market the action button trades, whatever else is in reach.
    let (progress, progress_name, action) = if trade {
        (None, None, Some(trade_action()))
    } else {
        (progress, progress_name, action)
    };
    UiFrame {
        visible: true,
        touch,
        slots: carried
            .inventory
            .slots()
            .iter()
            .map(|slot| {
                slot.as_ref().map(|stack| UiStack {
                    item: stack.item.clone(),
                    name: item_name(&stack.item, items),
                    count: stack.count,
                    rarity: items
                        .item(&stack.item)
                        .map_or(ItemRarity::Common, |def| def.rarity),
                })
            })
            .collect(),
        tools: carried
            .toolbelt
            .owned()
            .into_iter()
            .filter_map(|(id, count)| items.tool(id).map(|tool| (tool, count)))
            .map(|(tool, count)| UiTool {
                icon: tool.id.clone(),
                name: tool.label(),
                tier: tool.tier,
                count,
            })
            .collect(),
        progress,
        progress_at,
        progress_name,
        action,
        note: note
            .filter(|text| *text == crate::harvest::hotbar::full_note())
            .map(str::to_owned),
    }
}

fn item_name(item: &str, items: &ItemCatalog) -> String {
    items
        .item(item)
        .map_or_else(|| item.to_owned(), |def| def.label())
}

/// One flying gain per slot deposit, starting at `at` (shares of the screen).
pub(crate) fn gains(stacks: &[StackGain], items: &ItemCatalog, at: (f32, f32)) -> Vec<UiGain> {
    stacks
        .iter()
        .map(|y| UiGain {
            slot: y.slot,
            item: y.item.clone(),
            name: item_name(&y.item, items),
            amount: y.amount,
            x: at.0,
            y: at.1,
        })
        .collect()
}

/// A screen point as shares of a `width` × `height` screen, clamped to it; the middle when the
/// screen has no size.
pub(crate) fn screen_share(x: f64, y: f64, width: f32, height: f32) -> (f32, f32) {
    if width <= 0.0 || height <= 0.0 {
        return (0.5, 0.5);
    }
    (
        (x as f32 / width).clamp(0.0, 1.0),
        (y as f32 / height).clamp(0.0, 1.0),
    )
}

#[cfg(test)]
#[path = "hud_frame.test.rs"]
mod tests;
