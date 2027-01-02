use super::Belt;
use crate::items::{ItemCatalog, ToolDef, ToolKind, ToolPerk};

/// What the rules of the tools ask of the belt that carries them.
pub trait Tools {
    /// Adds one unit of the tool `id`, and says whether the catalog declares it.
    fn gain(&mut self, id: &str, items: &ItemCatalog) -> bool;

    /// The best tool carried of `kind`: the highest tier, the one gained first among equals.
    fn best_of<'a>(&self, kind: ToolKind, items: &'a ItemCatalog) -> Option<&'a ToolDef>;

    /// Whether a carried tool of `kind` has `perk`; `None` for `kind` asks any family.
    fn has_perk(&self, perk: ToolPerk, kind: Option<ToolKind>, items: &ItemCatalog) -> bool;

    /// The highest tier carried of `kind`.
    fn best_tier(&self, kind: ToolKind, items: &ItemCatalog) -> Option<u8> {
        self.best_of(kind, items).map(|tool| tool.tier)
    }
}

impl Tools for Belt {
    fn gain(&mut self, id: &str, items: &ItemCatalog) -> bool {
        let is_known = items.tool(id).is_some();
        if is_known {
            self.give(id);
        }
        is_known
    }

    fn best_of<'a>(&self, kind: ToolKind, items: &'a ItemCatalog) -> Option<&'a ToolDef> {
        let tier = |id: &str| {
            let tool = items.tool(id).filter(|tool| tool.kind == kind)?;
            Some(tool.tier)
        };
        self.best(tier).and_then(|id| items.tool(id))
    }

    fn has_perk(&self, perk: ToolPerk, kind: Option<ToolKind>, items: &ItemCatalog) -> bool {
        self.carried()
            .iter()
            .filter_map(|id| items.tool(id))
            .any(|tool| tool.perk == Some(perk) && kind.is_none_or(|kind| tool.kind == kind))
    }
}

/// The tools a new player lands with.
pub fn starting_tools(items: &ItemCatalog) -> Belt {
    items.starting_tools().iter().collect()
}

#[cfg(test)]
#[path = "tools.test.rs"]
mod tests;
