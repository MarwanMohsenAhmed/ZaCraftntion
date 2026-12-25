//! Integration tests for zc-items mining, loot, and inventory.

use zc_items::*;
use zc_registry::{builtin, Registry};

fn held(key: &str) -> &'static ItemDef {
    item_def(item_by_key(key).unwrap()).unwrap()
}

#[test]
fn mining_times_match_minecraft() {
    let reg = Registry::builtin();
    let stone = reg.get(builtin::STONE).unwrap();
    assert_eq!(break_ticks(stone, None), Some(150)); // hand 7.5s, no drop
    assert_eq!(
        break_ticks(stone, Some(held("zc:wooden_pickaxe"))),
        Some(23)
    );
    assert_eq!(
        break_ticks(stone, Some(held("zc:diamond_pickaxe"))),
        Some(6)
    );
    assert!(!can_harvest(stone, None));
    assert!(can_harvest(stone, Some(held("zc:wooden_pickaxe"))));
    // Wrong tool tag: no speed, no harvest.
    assert_eq!(break_ticks(stone, Some(held("zc:wooden_axe"))), Some(150));
    let dirt = reg.get(builtin::DIRT).unwrap();
    assert_eq!(break_ticks(dirt, None), Some(15)); // 0.75s
    assert_eq!(break_ticks(dirt, Some(held("zc:wooden_shovel"))), Some(8));
    let obsidian = reg.get(builtin::OBSIDIAN).unwrap();
    assert!(!can_harvest(obsidian, Some(held("zc:iron_pickaxe"))));
    assert!(can_harvest(obsidian, Some(held("zc:diamond_pickaxe"))));
    assert_eq!(break_ticks(reg.get(builtin::BEDROCK).unwrap(), None), None);
    let cobble = reg.get(builtin::COBBLESTONE).unwrap();
    assert_eq!(break_ticks(cobble, None), Some(200)); // 10s hand
    assert_eq!(
        break_ticks(cobble, Some(held("zc:wooden_pickaxe"))),
        Some(30)
    );
}

#[test]
fn loot_rules() {
    let reg = Registry::builtin();
    let stone = reg.get(builtin::STONE).unwrap();
    let mut rng = |_| 0;
    assert_eq!(resolve_loot(stone, None, &mut rng), Vec::new());
    assert_eq!(
        resolve_loot(stone, Some(held("zc:wooden_pickaxe")), &mut rng),
        vec![(item_by_key("zc:cobblestone").unwrap(), 1)]
    );
    let grass = reg.get(builtin::GRASS_BLOCK).unwrap();
    assert_eq!(
        resolve_loot(grass, None, &mut rng),
        vec![(item_by_key("zc:dirt").unwrap(), 1)]
    );
    let gravel = reg.get(builtin::GRAVEL).unwrap();
    let mut flint_rng = |_| 0; // roll 0 of 10 -> flint
    assert_eq!(
        resolve_loot(gravel, None, &mut flint_rng),
        vec![(item_by_key("zc:flint").unwrap(), 1)]
    );
    let mut gravel_rng = |_| 5;
    assert_eq!(
        resolve_loot(gravel, None, &mut gravel_rng),
        vec![(item_by_key("zc:gravel").unwrap(), 1)]
    );
    let glass = reg.get(builtin::GLASS).unwrap();
    assert_eq!(resolve_loot(glass, None, &mut rng), Vec::new()); // silk only
}

#[test]
fn inventory_merging_and_tool_break() {
    let mut inv = Inventory::new();
    let dirt = item_by_key("zc:dirt").unwrap();
    assert!(inv.add(ItemStack::new(dirt, 60)).is_none());
    assert!(inv.add(ItemStack::new(dirt, 10)).is_none());
    assert_eq!(inv.count_of(dirt), 70);
    assert_eq!(inv.slots[0].unwrap().count, 64);
    assert_eq!(inv.slots[1].unwrap().count, 6);
    assert!(inv.consume_one(1));
    assert_eq!(inv.count_of(dirt), 69);
    let pick = item_by_key("zc:wooden_pickaxe").unwrap();
    inv.slots[2] = Some(ItemStack::new(pick, 1));
    for _ in 0..58 {
        assert!(!inv.damage_tool(2));
    }
    assert!(inv.damage_tool(2)); // 59th use breaks
    assert!(inv.slots[2].is_none());
}
