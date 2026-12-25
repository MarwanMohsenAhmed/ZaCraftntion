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

#[test]
fn crafting_log_to_planks_table_sticks_and_tool_gate() {
    let mut inv = Inventory::new();
    let log = item_by_key("zc:oak_log").unwrap();
    inv.add(ItemStack::new(log, 1));
    let (key, count, _) = inv.craft_first(false).unwrap();
    assert_eq!((key, count), ("zc:oak_planks", 4));
    // 4 planks -> crafting table (priority before sticks).
    let (key, _, _) = inv.craft_first(false).unwrap();
    assert_eq!(key, "zc:crafting_table");
    // Tool recipe gated without table in reach.
    let planks = item_by_key("zc:oak_planks").unwrap();
    let stick = item_by_key("zc:stick").unwrap();
    inv.add(ItemStack::new(planks, 3));
    inv.add(ItemStack::new(stick, 2));
    // Without table: sticks recipe (2 planks) fires instead of pickaxe.
    let (key, _, _) = inv.craft_first(false).unwrap();
    assert_eq!(key, "zc:stick");
    // Fresh inventory with table and no sticks: slab recipe fires.
    let mut inv2 = Inventory::new();
    inv2.add(ItemStack::new(planks, 3));
    let (key, count, _) = inv2.craft_first(true).unwrap();
    assert_eq!((key, count), ("zc:oak_slab", 6));
    assert_eq!(inv2.count_of(planks), 0);
}

#[test]
fn mixed_species_planks_craft_crafting_table() {
    // Minecraft #planks: 2 oak + 2 birch = crafting table.
    let mut inv = Inventory::new();
    inv.add(ItemStack::new(item_by_key("zc:oak_planks").unwrap(), 2));
    inv.add(ItemStack::new(item_by_key("zc:birch_planks").unwrap(), 2));
    let (key, count, _) = inv.craft_first(false).unwrap();
    assert_eq!((key, count), ("zc:crafting_table", 1));
    assert_eq!(inv.count_of(item_by_key("zc:oak_planks").unwrap()), 0);
    assert_eq!(inv.count_of(item_by_key("zc:birch_planks").unwrap()), 0);
    // Spruce alone also works for sticks (second-class no longer).
    let mut inv2 = Inventory::new();
    inv2.add(ItemStack::new(item_by_key("zc:spruce_planks").unwrap(), 2));
    let (key, count, _) = inv2.craft_first(false).unwrap();
    assert_eq!((key, count), ("zc:stick", 4));
}

#[test]
fn every_log_form_and_recipe_key_resolves_to_item() {
    // Wave-12 regression: species-adder silently skipped 24 item
    // rows; mining those logs dropped nothing while tests stayed
    // green. Every descriptor form base key and every recipe
    // result/ingredient must resolve.
    let registry = zc_registry::Registry::builtin();
    for species in zc_registry::builtin::WOOD_SPECIES {
        for form in 0..4_u8 {
            if let Some(state) = zc_registry::builtin::log_family_state(
                zc_registry::builtin::WOOD_SPECIES
                    .iter()
                    .position(|s| s.name == species.name)
                    .unwrap(),
                form,
                1,
            ) {
                let def = registry.get(state).expect("descriptor state in registry");
                let base = def.key.split('/').next().unwrap();
                assert!(
                    zc_items::item_by_key(base).is_some(),
                    "no item for {base} ({} form {form})",
                    species.name
                );
            }
        }
    }
    for recipe in zc_items::RECIPES {
        assert!(
            zc_items::item_by_key(recipe.result).is_some(),
            "recipe result {} has no item",
            recipe.result
        );
        for (key, _) in recipe.ingredients {
            assert!(
                zc_items::item_by_key(key).is_some(),
                "recipe ingredient {key} has no item"
            );
        }
        for (group, _) in recipe.any_of {
            for key in *group {
                assert!(
                    zc_items::item_by_key(key).is_some(),
                    "recipe any_of {key} has no item"
                );
            }
        }
    }
}
