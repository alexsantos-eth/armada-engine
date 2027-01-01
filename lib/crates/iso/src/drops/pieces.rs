use crate::debris::EntityParts;
use crate::items::{HarvestYield, ItemCatalog};
use crate::random::RandomStream;

/// Most pieces one felling leaves floating.
pub const MAX_PIECE_DROPS: usize = 8;

/// One piece of an entity that becomes a drop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PiecePick {
    /// The index of the piece in `EntityParts::parts`.
    pub part: usize,
    pub item: String,
    /// Units of the item collecting it gives.
    pub amount: u32,
}

/// The pieces that stay as items.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PiecePlan {
    pub picks: Vec<PiecePick>,
}

impl PiecePlan {
    /// The indexes of the picked pieces.
    pub fn parts(&self) -> Vec<usize> {
        self.picks.iter().map(|pick| pick.part).collect()
    }

    /// Has the picked pieces carry all of `yields` between them; tells what no piece can carry.
    pub fn load(&mut self, yields: &[HarvestYield]) -> Vec<HarvestYield> {
        let mut left = Vec::new();
        for gained in yields {
            let mut carriers: Vec<&mut PiecePick> = self
                .picks
                .iter_mut()
                .filter(|pick| pick.item == gained.item)
                .collect();
            let count = carriers.len() as u32;
            if count == 0 {
                left.push(gained.clone());
                continue;
            }
            for (index, pick) in carriers.iter_mut().enumerate() {
                let extra = u32::from((index as u32) < gained.amount % count);
                pick.amount = (gained.amount / count + extra).max(1);
            }
        }
        left
    }
}

/// Picks, for each item of `yields`, up to as many pieces of `parts` as it has units.
pub fn plan_pieces(
    parts: &EntityParts,
    yields: &[HarvestYield],
    items: &ItemCatalog,
    seed: u64,
) -> PiecePlan {
    let mut random = RandomStream::new(seed ^ 0x9e37_79b9_7f4a_7c15);
    let mut taken = vec![false; parts.parts.len()];
    let mut plan = PiecePlan::default();
    for gained in yields {
        let names = items
            .item(&gained.item)
            .map_or(&[][..], |item| &item.pieces[..]);
        let mut candidates: Vec<usize> = (0..parts.parts.len())
            .filter(|&index| {
                !taken[index]
                    && parts.parts[index].collect
                    && names.iter().any(|name| *name == parts.parts[index].piece)
            })
            .collect();
        let room = MAX_PIECE_DROPS.saturating_sub(plan.picks.len());
        let count = candidates.len().min(room).min(gained.amount as usize);
        for index in 0..count {
            let left = candidates.len() - index;
            let other = index + ((random.roll() * left as f64) as usize).min(left - 1);
            candidates.swap(index, other);
        }
        for &part in &candidates[..count] {
            taken[part] = true;
            plan.picks.push(PiecePick {
                part,
                item: gained.item.clone(),
                amount: 1,
            });
        }
    }
    plan
}

#[cfg(test)]
#[path = "pieces.test.rs"]
mod tests;
