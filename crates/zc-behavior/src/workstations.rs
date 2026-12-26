//! Wave 3 workstation and special block-entity logic:
//! crafting table 3×3 grid, enchanting table (god-lite levels), anvil rename/repair,
//! grindstone, stonecutter, loom, cartography table, smithing table, brewing stand,
//! lectern, jukebox, bell, composter, beehive/bee nest honey, signs/hanging signs,
//! banners, beds sleep/respawn, respawn anchor charges, beacon pyramid stub, and
//! conduit frame stub.

use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{BeItemStack, BlockEntity, BlockPos, World};

// ---------------------------------------------------------------------------
// 1. Crafting Table (3x3 grid)
// ---------------------------------------------------------------------------

/// Matches a 3×3 crafting grid (`row * 3 + col`) against built-in crafting recipes.
/// Returns `(output_item_key, output_count)` on match.
#[must_use]
#[allow(clippy::too_many_lines)]
#[allow(clippy::missing_panics_doc)]
pub fn craft_3x3(grid: &[Option<&str>; 9]) -> Option<(String, u8)> {
    // Collect non-empty cells as (row, col, key) and compute tight bounding box.
    let mut non_empty: Vec<(usize, usize, &str)> = Vec::new();
    for (idx, cell) in grid.iter().enumerate() {
        if let Some(k) = *cell {
            non_empty.push((idx / 3, idx % 3, k));
        }
    }
    if non_empty.is_empty() {
        return None;
    }

    // Single-item shapeless recipes (logs -> 4 planks, mineral blocks -> 9 ingots, bone -> 3 bone_meal).
    if non_empty.len() == 1 {
        let key = non_empty[0].2;
        if let Some(wood) = key.strip_prefix("zc:").and_then(|s| s.strip_suffix("_log")) {
            let wood = wood.strip_prefix("stripped_").unwrap_or(wood);
            return Some((format!("zc:{wood}_planks"), 4));
        }
        return match key {
            "zc:iron_block" => Some(("zc:iron_ingot".to_owned(), 9)),
            "zc:gold_block" => Some(("zc:gold_ingot".to_owned(), 9)),
            "zc:diamond_block" => Some(("zc:diamond".to_owned(), 9)),
            "zc:coal_block" => Some(("zc:coal".to_owned(), 9)),
            "zc:bone" => Some(("zc:bone_meal".to_owned(), 3)),
            _ => None,
        };
    }

    // Normalize shaped bounding box to (0..h, 0..w).
    let min_r = non_empty.iter().map(|c| c.0).min().unwrap_or(0);
    let max_r = non_empty.iter().map(|c| c.0).max().unwrap_or(0);
    let min_c = non_empty.iter().map(|c| c.1).min().unwrap_or(0);
    let max_c = non_empty.iter().map(|c| c.1).max().unwrap_or(0);
    let h = max_r - min_r + 1;
    let w = max_c - min_c + 1;
    let mut norm = [[None; 3]; 3];
    for &(r, c, k) in &non_empty {
        norm[r - min_r][c - min_c] = Some(k);
    }

    let is_planks = |s: Option<&str>| s.is_some_and(|k| k.ends_with("_planks"));
    let is_cobble =
        |s: Option<&str>| s == Some("zc:cobblestone") || s == Some("zc:cobbled_deepslate");

    // 1x2 vertical: 2 planks -> 4 sticks; coal/charcoal over stick -> 4 torches.
    if h == 2 && w == 1 {
        if is_planks(norm[0][0]) && is_planks(norm[1][0]) {
            return Some(("zc:stick".to_owned(), 4));
        }
        if matches!(norm[0][0], Some("zc:coal" | "zc:charcoal")) && norm[1][0] == Some("zc:stick") {
            return Some(("zc:torch".to_owned(), 4));
        }
        if norm[0][0] == Some("zc:redstone") && norm[1][0] == Some("zc:stick") {
            return Some(("zc:redstone_torch".to_owned(), 1));
        }
    }

    // 2x2: 4 planks -> crafting_table.
    if h == 2
        && w == 2
        && is_planks(norm[0][0])
        && is_planks(norm[0][1])
        && is_planks(norm[1][0])
        && is_planks(norm[1][1])
    {
        return Some(("zc:crafting_table".to_owned(), 1));
    }

    // 1x3 horizontal: 3 planks -> 6 oak_slab, 3 wheat -> 1 bread, 3 cobblestone -> 6 cobblestone_slab.
    if h == 1 && w == 3 {
        if is_planks(norm[0][0]) && norm[0][0] == norm[0][1] && norm[0][1] == norm[0][2] {
            let wood = norm[0][0]
                .unwrap()
                .strip_prefix("zc:")
                .and_then(|s| s.strip_suffix("_planks"))
                .unwrap_or("oak");
            return Some((format!("zc:{wood}_slab"), 6));
        }
        if norm[0][0] == Some("zc:wheat")
            && norm[0][1] == Some("zc:wheat")
            && norm[0][2] == Some("zc:wheat")
        {
            return Some(("zc:bread".to_owned(), 1));
        }
    }

    // 3x2: 6 matching planks -> 3 doors.
    if h == 3 && w == 2 {
        if let Some(first) = norm[0][0] {
            if is_planks(Some(first))
                && (0..3).all(|r| norm[r][0] == Some(first) && norm[r][1] == Some(first))
            {
                let wood = first
                    .strip_prefix("zc:")
                    .and_then(|s| s.strip_suffix("_planks"))
                    .unwrap_or("oak");
                return Some((format!("zc:{wood}_door"), 3));
            }
        }
    }

    // 3x3 ring: 8 planks -> chest; 8 cobble -> furnace.
    if h == 3 && w == 3 && norm[1][1].is_none() {
        let ring = [
            norm[0][0], norm[0][1], norm[0][2], norm[1][0], norm[1][2], norm[2][0], norm[2][1],
            norm[2][2],
        ];
        if ring.iter().all(|&c| is_planks(c)) {
            return Some(("zc:chest".to_owned(), 1));
        }
        if ring.iter().all(|&c| is_cobble(c)) {
            return Some(("zc:furnace".to_owned(), 1));
        }
    }

    // 3x3 full 9 of same mineral -> mineral block.
    if h == 3 && w == 3 {
        if let Some(first) = norm[0][0] {
            if (0..3).all(|r| (0..3).all(|c| norm[r][c] == Some(first))) {
                return match first {
                    "zc:iron_ingot" => Some(("zc:iron_block".to_owned(), 1)),
                    "zc:gold_ingot" => Some(("zc:gold_block".to_owned(), 1)),
                    "zc:diamond" => Some(("zc:diamond_block".to_owned(), 1)),
                    "zc:coal" => Some(("zc:coal_block".to_owned(), 1)),
                    _ => None,
                };
            }
        }
        // Hopper: iron ingots in V around chest.
        if norm[0][0] == Some("zc:iron_ingot")
            && norm[0][1].is_none()
            && norm[0][2] == Some("zc:iron_ingot")
            && norm[1][0] == Some("zc:iron_ingot")
            && norm[1][1] == Some("zc:chest")
            && norm[1][2] == Some("zc:iron_ingot")
            && norm[2][0].is_none()
            && norm[2][1] == Some("zc:iron_ingot")
            && norm[2][2].is_none()
        {
            return Some(("zc:hopper".to_owned(), 1));
        }
    }

    // Pickaxe (3x3): 3 head + 2 sticks in center column.
    if h == 3
        && w == 3
        && norm[1][0].is_none()
        && norm[1][1] == Some("zc:stick")
        && norm[1][2].is_none()
        && norm[2][0].is_none()
        && norm[2][1] == Some("zc:stick")
        && norm[2][2].is_none()
        && norm[0][0].is_some()
        && norm[0][0] == norm[0][1]
        && norm[0][1] == norm[0][2]
    {
        return match norm[0][0].unwrap() {
            "zc:cobblestone" => Some(("zc:stone_pickaxe".to_owned(), 1)),
            "zc:iron_ingot" => Some(("zc:iron_pickaxe".to_owned(), 1)),
            "zc:gold_ingot" => Some(("zc:golden_pickaxe".to_owned(), 1)),
            "zc:diamond" => Some(("zc:diamond_pickaxe".to_owned(), 1)),
            k if k.ends_with("_planks") => Some(("zc:wooden_pickaxe".to_owned(), 1)),
            _ => None,
        };
    }

    None
}

// ---------------------------------------------------------------------------
// 2. Enchanting Table (god-lite: bookshelf count + 3 level offers)
// ---------------------------------------------------------------------------

/// Counts valid bookshelves in the 5×5×2 ring around an enchanting table at `pos`
/// (capped at 15, requiring an air gap between the table and each shelf).
#[must_use]
pub fn count_bookshelves(world: &World, pos: BlockPos) -> u8 {
    let mut count = 0u8;
    for dy in 0..=1 {
        for dz in -2i32..=2 {
            for dx in -2i32..=2 {
                if dx.abs() != 2 && dz.abs() != 2 {
                    continue;
                }
                let shelf_pos = BlockPos::new(pos.x + dx, pos.y + dy, pos.z + dz);
                if world.get_block(shelf_pos) != builtin::BOOKSHELF {
                    continue;
                }
                // Check air gap halfway toward the table.
                let gap_pos = BlockPos::new(pos.x + dx / 2, pos.y + dy, pos.z + dz / 2);
                if world.get_block(gap_pos) == BlockStateId::AIR {
                    count = count.saturating_add(1).min(15);
                }
            }
        }
    }
    count
}

/// Computes the 3 deterministic enchanting level costs (`top`, `middle`, `bottom`)
/// from `bookshelves` (`0..=15`) and a deterministic `seed`.
#[must_use]
pub fn enchant_offers(bookshelves: u8, seed: u64) -> [u8; 3] {
    let b = u64::from(bookshelves.min(15));
    let base = 1 + (seed % 8) + (b / 2) + (seed.wrapping_mul(17) % (b + 1));
    let top = (base / 3).clamp(1, 30) as u8;
    let mid = ((base * 2) / 3 + 1).min(30) as u8;
    let bot = base.max(b * 2).min(30) as u8;
    [top, mid, bot]
}

/// Applies a god-lite enchantment from `slot` (`0..3`) if `player_levels >= required`.
/// Returns `(enchanted_item, levels_spent)`.
#[must_use]
pub fn apply_enchantment(
    item: &BeItemStack,
    slot: usize,
    bookshelves: u8,
    player_levels: u32,
    seed: u64,
) -> Option<(BeItemStack, u8)> {
    if slot >= 3 || !item.enchantments.is_empty() {
        return None;
    }
    let offers = enchant_offers(bookshelves, seed);
    let required = offers[slot];
    if player_levels < u32::from(required) {
        return None;
    }
    let cost = (slot as u8) + 1; // 1, 2, or 3 levels spent (Minecraft 1.8+ lapis rule)
    let mut out = item.clone();
    let enc_level = ((required / 10) + 1).min(5);
    let enc_id = if item.item_key.contains("pickaxe")
        || item.item_key.contains("shovel")
        || item.item_key.contains("axe")
    {
        "efficiency"
    } else if item.item_key.contains("sword") {
        "sharpness"
    } else {
        "unbreaking"
    };
    out.enchantments.push((enc_id.to_owned(), enc_level));
    Some((out, cost))
}

// ---------------------------------------------------------------------------
// 3. Anvil (rename, repair, combine, 12% damage roll)
// ---------------------------------------------------------------------------

/// Combines/repairs/renames items on an anvil.
/// Returns `(result_stack, xp_level_cost)` or `None` if no valid operation.
#[must_use]
pub fn anvil_combine(
    left: &BeItemStack,
    right: Option<&BeItemStack>,
    rename: Option<&str>,
) -> Option<(BeItemStack, u16)> {
    let mut out = left.clone();
    let mut cost: u16 = left.repair_cost;
    let mut changed = false;

    if let Some(r) = right {
        cost = cost.saturating_add(r.repair_cost);
        if left.item_key == r.item_key && left.max_damage > 0 {
            // Durability repair (+12% bonus).
            let rem_l = left.max_damage.saturating_sub(left.damage);
            let rem_r = r.max_damage.saturating_sub(r.damage);
            let bonus = (left.max_damage * 12) / 100;
            let new_rem = (rem_l + rem_r + bonus).min(left.max_damage);
            out.damage = left.max_damage.saturating_sub(new_rem);
            cost = cost.saturating_add(2);
            changed = true;
        }
        // Merge enchantments from right.
        for (ek, el) in &r.enchantments {
            if let Some((_, existing_lvl)) = out.enchantments.iter_mut().find(|(k, _)| k == ek) {
                if *existing_lvl == *el {
                    *existing_lvl = (*el + 1).min(5);
                    cost = cost.saturating_add(u16::from(*existing_lvl));
                    changed = true;
                } else if *el > *existing_lvl {
                    *existing_lvl = *el;
                    cost = cost.saturating_add(u16::from(*el));
                    changed = true;
                }
            } else {
                out.enchantments.push((ek.clone(), *el));
                cost = cost.saturating_add(u16::from(*el));
                changed = true;
            }
        }
    }

    if let Some(name) = rename {
        let trimmed = name.trim();
        let target = if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        };
        if out.custom_name != target {
            out.custom_name = target;
            cost = cost.saturating_add(1);
            changed = true;
        }
    }

    if !changed {
        return None;
    }

    let max_prior = right.map_or(left.repair_cost, |r| left.repair_cost.max(r.repair_cost));
    out.repair_cost = max_prior.saturating_mul(2).saturating_add(1);
    Some((out, cost.max(1)))
}

/// Deterministic 12% anvil damage roll on use (`ANVIL -> CHIPPED -> DAMAGED -> AIR`).
pub fn anvil_damage_roll(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    rng_u64: u64,
) -> BlockStateId {
    let cur = world.get_block(pos);
    if !builtin::is_anvil(cur) {
        return cur;
    }
    if rng_u64 % 100 < 12 {
        if let Some(next) = builtin::anvil_next_damaged(cur) {
            let _ = world.set_block(pos, next, registry);
            return next;
        }
    }
    cur
}

// ---------------------------------------------------------------------------
// 4. Grindstone, Stonecutter, Loom, Cartography, Smithing
// ---------------------------------------------------------------------------

/// Uses a grindstone on one or two items: combines durability (+5% bonus) and
/// strips non-curse enchantments, returning `(result_stack, xp_returned)`.
#[must_use]
pub fn grindstone_use(
    a: Option<&BeItemStack>,
    b: Option<&BeItemStack>,
) -> Option<(BeItemStack, u32)> {
    match (a, b) {
        (Some(l), Some(r)) if l.item_key == r.item_key && l.max_damage > 0 => {
            let mut out = BeItemStack::tool(&l.item_key, l.max_damage, 0);
            let rem_l = l.max_damage.saturating_sub(l.damage);
            let rem_r = r.max_damage.saturating_sub(r.damage);
            let bonus = (l.max_damage * 5) / 100;
            let new_rem = (rem_l + rem_r + bonus).min(l.max_damage);
            out.damage = l.max_damage.saturating_sub(new_rem);
            let xp: u32 = l
                .enchantments
                .iter()
                .chain(r.enchantments.iter())
                .map(|(_, lvl)| u32::from(*lvl) * 5)
                .sum();
            Some((out, xp))
        }
        (Some(item), None) | (None, Some(item)) if !item.enchantments.is_empty() => {
            let mut out = item.clone();
            let xp: u32 = out
                .enchantments
                .iter()
                .map(|(_, lvl)| u32::from(*lvl) * 5)
                .sum();
            out.enchantments.clear();
            out.repair_cost = 0;
            Some((out, xp))
        }
        _ => None,
    }
}

/// Returns available `(output_key, count)` stonecutter recipes for `input_key`.
#[must_use]
pub fn stonecutter_recipes(input_key: &str) -> &'static [(&'static str, u8)] {
    match input_key {
        "zc:stone" => &[
            ("zc:stone_slab", 2),
            ("zc:stone_stairs", 1),
            ("zc:stone_bricks", 1),
            ("zc:chiseled_stone_bricks", 1),
        ],
        "zc:cobblestone" => &[
            ("zc:cobblestone_slab", 2),
            ("zc:cobblestone_stairs", 1),
            ("zc:cobblestone_wall", 1),
        ],
        "zc:copper_block" => &[
            ("zc:cut_copper", 4),
            ("zc:cut_copper_slab", 8),
            ("zc:cut_copper_stairs", 4),
            ("zc:chiseled_copper", 4),
            ("zc:copper_grate", 4),
        ],
        "zc:cobbled_deepslate" => &[
            ("zc:cobbled_deepslate_slab", 2),
            ("zc:cobbled_deepslate_stairs", 1),
            ("zc:cobbled_deepslate_wall", 1),
            ("zc:polished_deepslate", 1),
        ],
        _ => &[],
    }
}

/// Cuts 1 unit of `input_key` using stonecutter recipe `choice_idx`.
#[must_use]
pub fn stonecutter_craft(input_key: &str, choice_idx: usize) -> Option<BeItemStack> {
    let recipes = stonecutter_recipes(input_key);
    let &(out_key, count) = recipes.get(choice_idx)?;
    Some(BeItemStack::new(out_key, count))
}

/// Applies a banner pattern layer in a loom (max 6 survival patterns).
pub fn loom_apply_pattern(banner: &mut BlockEntity, pattern_id: &str, dye_color: u8) -> bool {
    if let BlockEntity::Banner { patterns, .. } = banner {
        if patterns.len() >= 6 {
            return false;
        }
        patterns.push((pattern_id.to_owned(), dye_color.min(15)));
        true
    } else {
        false
    }
}

/// Cartography table stub: clone (`zc:map`), zoom (`zc:paper`), or lock (`zc:glass_pane`).
#[must_use]
pub fn cartography_operate(map_item: &BeItemStack, second_key: &str) -> Option<BeItemStack> {
    if map_item.item_key != "zc:filled_map" {
        return None;
    }
    match second_key {
        "zc:map" => Some(BeItemStack::new("zc:filled_map", 2)),
        "zc:paper" => {
            let mut zoomed = map_item.clone();
            zoomed.custom_name = Some("Zoomed Map".to_owned());
            Some(zoomed)
        }
        "zc:glass_pane" => {
            let mut locked = map_item.clone();
            locked.custom_name = Some("Locked Map".to_owned());
            Some(locked)
        }
        _ => None,
    }
}

/// Smithing table upgrade (diamond -> netherite) or armor trim stub.
#[must_use]
pub fn smithing_upgrade(
    template_key: &str,
    base: &BeItemStack,
    addition_key: &str,
) -> Option<BeItemStack> {
    if template_key == "zc:netherite_upgrade_smithing_template"
        && addition_key == "zc:netherite_ingot"
    {
        let upgraded_key = match base.item_key.as_str() {
            "zc:diamond_sword" => "zc:netherite_sword",
            "zc:diamond_pickaxe" => "zc:netherite_pickaxe",
            "zc:diamond_axe" => "zc:netherite_axe",
            "zc:diamond_shovel" => "zc:netherite_shovel",
            "zc:diamond_hoe" => "zc:netherite_hoe",
            "zc:diamond_helmet" => "zc:netherite_helmet",
            "zc:diamond_chestplate" => "zc:netherite_chestplate",
            "zc:diamond_leggings" => "zc:netherite_leggings",
            "zc:diamond_boots" => "zc:netherite_boots",
            _ => return None,
        };
        let mut out = base.clone();
        upgraded_key.clone_into(&mut out.item_key);
        if out.max_damage > 0 {
            out.max_damage = out.max_damage.saturating_add(470);
        }
        return Some(out);
    }
    // Armor trim stub.
    if template_key.ends_with("_armor_trim_smithing_template") {
        let mut out = base.clone();
        out.custom_name = Some(format!("Trimmed ({addition_key})"));
        return Some(out);
    }
    None
}

// ---------------------------------------------------------------------------
// 5. Brewing Stand, Composter, Beehive, Lectern, Jukebox, Bell
// ---------------------------------------------------------------------------

fn brew_output_key(bottle_key: &str, ingredient_key: &str) -> Option<&'static str> {
    match (bottle_key, ingredient_key) {
        ("zc:water_bottle", "zc:nether_wart") => Some("zc:awkward_potion"),
        ("zc:awkward_potion", "zc:sugar") => Some("zc:swiftness_potion"),
        ("zc:awkward_potion", "zc:glistering_melon_slice") => Some("zc:healing_potion"),
        ("zc:awkward_potion", "zc:blaze_powder") => Some("zc:strength_potion"),
        ("zc:swiftness_potion", "zc:redstone") => Some("zc:swiftness_potion_long"),
        ("zc:swiftness_potion", "zc:glowstone_dust") => Some("zc:swiftness_potion_strong"),
        ("zc:healing_potion", "zc:glowstone_dust") => Some("zc:healing_potion_strong"),
        _ => None,
    }
}

/// Advances a brewing stand at `pos` by 1 tick (400-tick brew cycle, 20 charges per blaze powder).
pub fn tick_brewing_stand(world: &mut World, pos: BlockPos) {
    let Some(BlockEntity::BrewingStand {
        bottles,
        ingredient,
        blaze_powder,
        fuel,
        brew_time,
    }) = world.block_entity_mut(pos)
    else {
        return;
    };

    // Refill fuel from blaze_powder slot when empty.
    if *fuel == 0 {
        if let Some(bp) = blaze_powder.as_mut() {
            if bp.item_key == "zc:blaze_powder" {
                *fuel = 20;
                if bp.count <= 1 {
                    *blaze_powder = None;
                } else {
                    bp.count -= 1;
                }
            }
        }
    }

    let can_brew = *fuel > 0
        && ingredient.as_ref().is_some_and(|ing| {
            bottles
                .iter()
                .flatten()
                .any(|b| brew_output_key(&b.item_key, &ing.item_key).is_some())
        });

    if !can_brew {
        *brew_time = 0;
        return;
    }

    if *brew_time == 0 {
        *brew_time = 400;
        return;
    }

    *brew_time -= 1;
    if *brew_time == 0 {
        if let Some(ing) = ingredient.as_mut() {
            let ing_key = ing.item_key.clone();
            for b in bottles.iter_mut().flatten() {
                if let Some(out) = brew_output_key(&b.item_key, &ing_key) {
                    b.item_key = out.to_owned();
                }
            }
            if ing.count <= 1 {
                *ingredient = None;
            } else {
                ing.count -= 1;
            }
            *fuel = fuel.saturating_sub(1);
        }
    }
}

/// Returns compost fill chance (`0..=100`) for `item_key`.
#[must_use]
pub fn compost_chance(item_key: &str) -> Option<u8> {
    match item_key {
        "zc:wheat_seeds" | "zc:oak_sapling" | "zc:oak_leaves" | "zc:kelp" | "zc:short_grass" => {
            Some(30)
        }
        "zc:dried_kelp" | "zc:melon_slice" | "zc:sugar_cane" | "zc:vines" => Some(50),
        "zc:wheat" | "zc:carrot" | "zc:potato" | "zc:apple" | "zc:pumpkin" | "zc:cactus" => {
            Some(65)
        }
        "zc:bread" | "zc:baked_potato" | "zc:hay_block" | "zc:cookie" => Some(85),
        "zc:cake" | "zc:pumpkin_pie" => Some(100),
        _ => None,
    }
}

/// Interacts with a composter at `pos`. At level 8, harvests `zc:bone_meal` and resets to 0.
/// Below level 7, attempts to add `item_key` using `rng_u64`. Level 7 advances to 8.
pub fn use_composter(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    item_key: Option<&str>,
    rng_u64: u64,
) -> Option<BeItemStack> {
    let cur = builtin::composter_level(world.get_block(pos))?;
    if cur == 8 {
        let _ = world.set_block(pos, builtin::composter_state(0), registry);
        return Some(BeItemStack::new("zc:bone_meal", 1));
    }
    let key = item_key?;
    let chance = compost_chance(key)?;
    if rng_u64 % 100 < u64::from(chance) {
        let next = if cur >= 6 { 8 } else { cur + 1 };
        let _ = world.set_block(pos, builtin::composter_state(next), registry);
    }
    None
}

/// Advances a beehive / bee nest at `pos` by 1 tick. Every 600 ticks with at least
/// 1 housed bee increments `honey_level` up to 5 and syncs the block state.
pub fn tick_beehive(world: &mut World, registry: &Registry, pos: BlockPos) -> bool {
    let Some((is_nest, _)) = builtin::beehive_props(world.get_block(pos)) else {
        return false;
    };
    let mut new_level = None;
    if let Some(BlockEntity::Beehive {
        bee_count,
        honey_level,
        flower_ticks,
    }) = world.block_entity_mut(pos)
    {
        if *bee_count > 0 && *honey_level < 5 {
            *flower_ticks += 1;
            if *flower_ticks >= 600 {
                *flower_ticks = 0;
                *honey_level += 1;
                new_level = Some(*honey_level);
            }
        }
    }
    if let Some(lvl) = new_level {
        let target = builtin::beehive_state(is_nest, lvl);
        return world.set_block(pos, target, registry).is_ok();
    }
    false
}

/// Harvests a full (`honey_level == 5`) beehive or bee nest with shears (`3x honeycomb`)
/// or glass bottle (`1x honey_bottle`), resetting honey level to 0.
pub fn harvest_beehive(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    with_shears: bool,
) -> Option<BeItemStack> {
    let (is_nest, lvl) = builtin::beehive_props(world.get_block(pos))?;
    if lvl < 5 {
        return None;
    }
    let _ = world.set_block(pos, builtin::beehive_state(is_nest, 0), registry);
    if let Some(BlockEntity::Beehive { honey_level, .. }) = world.block_entity_mut(pos) {
        *honey_level = 0;
    }
    if with_shears {
        Some(BeItemStack::new("zc:honeycomb", 3))
    } else {
        Some(BeItemStack::new("zc:honey_bottle", 1))
    }
}

/// Places a book on a lectern at `pos` (returning `true` on success).
pub fn lectern_set_book(world: &mut World, pos: BlockPos, title: &str, pages: Vec<String>) -> bool {
    if world.get_block(pos) != builtin::LECTERN {
        return false;
    }
    world.set_block_entity(
        pos,
        BlockEntity::Lectern {
            book_title: Some(title.to_owned()),
            pages,
            current_page: 0,
        },
    );
    true
}

/// Advances the active page on a lectern at `pos` (wrapping cleanly).
pub fn lectern_set_page(world: &mut World, pos: BlockPos, page: u16) -> bool {
    if let Some(BlockEntity::Lectern {
        pages,
        current_page,
        ..
    }) = world.block_entity_mut(pos)
    {
        if pages.is_empty() {
            return false;
        }
        *current_page = page.min((pages.len() - 1) as u16);
        true
    } else {
        false
    }
}

/// Inserts a music disc into an empty jukebox or ejects the currently playing disc.
pub fn jukebox_toggle_disc(
    world: &mut World,
    pos: BlockPos,
    disc_key: Option<&str>,
) -> Option<String> {
    if world.get_block(pos) != builtin::JUKEBOX {
        return None;
    }
    if let Some(BlockEntity::Jukebox {
        record_key,
        ticks_playing,
    }) = world.block_entity_mut(pos)
    {
        if let Some(ejected) = record_key.take() {
            *ticks_playing = 0;
            return Some(ejected);
        }
        if let Some(k) = disc_key {
            *record_key = Some(k.to_owned());
            *ticks_playing = 0;
        }
        return None;
    }
    if let Some(k) = disc_key {
        world.set_block_entity(
            pos,
            BlockEntity::Jukebox {
                record_key: Some(k.to_owned()),
                ticks_playing: 0,
            },
        );
    }
    None
}

/// Rings a bell at `pos` for 50 ticks in `direction_idx`.
pub fn ring_bell(world: &mut World, pos: BlockPos, direction_idx: u8) -> bool {
    if world.get_block(pos) != builtin::BELL {
        return false;
    }
    world.set_block_entity(
        pos,
        BlockEntity::Bell {
            ringing_ticks: 50,
            ring_direction: direction_idx % 6,
        },
    );
    true
}

// ---------------------------------------------------------------------------
// 6. Signs, Beds, Respawn Anchor, Beacon, Conduit
// ---------------------------------------------------------------------------

/// Edits a single line (`0..4`) on the front or back of a sign at `pos`.
/// Returns `false` if the block is not a sign or is waxed.
pub fn sign_edit_line(
    world: &mut World,
    pos: BlockPos,
    front: bool,
    line_idx: usize,
    text: &str,
) -> bool {
    if !builtin::is_sign_any(world.get_block(pos)) || line_idx >= 4 {
        return false;
    }
    if world.block_entity(pos).is_none() {
        world.set_block_entity(pos, BlockEntity::new_sign());
    }
    if let Some(BlockEntity::Sign {
        front_lines,
        back_lines,
        waxed,
        ..
    }) = world.block_entity_mut(pos)
    {
        if *waxed {
            return false;
        }
        let target = if front {
            &mut front_lines[line_idx]
        } else {
            &mut back_lines[line_idx]
        };
        text.clone_into(target);
        true
    } else {
        false
    }
}

/// Waxes a sign at `pos` with honeycomb, preventing further text edits.
pub fn sign_wax(world: &mut World, pos: BlockPos) -> bool {
    if !builtin::is_sign_any(world.get_block(pos)) {
        return false;
    }
    if world.block_entity(pos).is_none() {
        world.set_block_entity(pos, BlockEntity::new_sign());
    }
    if let Some(BlockEntity::Sign { waxed, .. }) = world.block_entity_mut(pos) {
        if *waxed {
            return false;
        }
        *waxed = true;
        true
    } else {
        false
    }
}

/// Outcome of using a bed.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BedSleepResult {
    /// Respawn point set and night skipped (`day_ticks` in night window `12542..=23460`).
    SleptAndSetRespawn(BlockPos),
    /// Respawn point set, but it is currently daytime so player cannot sleep.
    SetRespawnDaytime(BlockPos),
    /// Non-overworld dimension: bed explodes.
    Exploded,
}

/// Attempts to sleep in / set respawn at a bed at `pos`.
#[must_use]
pub fn bed_try_sleep(
    world: &World,
    pos: BlockPos,
    day_ticks: u64,
    is_overworld: bool,
) -> Option<BedSleepResult> {
    if !builtin::is_bed_any(world.get_block(pos)) {
        return None;
    }
    if !is_overworld {
        return Some(BedSleepResult::Exploded);
    }
    let time_of_day = day_ticks % 24_000;
    if (12_542..=23_460).contains(&time_of_day) {
        Some(BedSleepResult::SleptAndSetRespawn(pos))
    } else {
        Some(BedSleepResult::SetRespawnDaytime(pos))
    }
}

/// Outcome of interacting with a respawn anchor.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AnchorUseResult {
    /// Charged by +1 (returns new charge level `1..=4`).
    Charged(u8),
    /// Respawn point bound in the Nether (returns remaining charges).
    SetRespawn(BlockPos, u8),
    /// Used outside the Nether with charges > 0: explodes.
    Exploded,
    /// Anchor has 0 charges and no glowstone was supplied.
    Empty,
}

/// Charges a respawn anchor at `pos` with glowstone (`0..=4`).
pub fn respawn_anchor_charge(world: &mut World, registry: &Registry, pos: BlockPos) -> Option<u8> {
    let cur = builtin::respawn_anchor_charges(world.get_block(pos))?;
    if cur >= 4 {
        return None;
    }
    let next = cur + 1;
    let _ = world.set_block(pos, builtin::respawn_anchor_state(next), registry);
    Some(next)
}

/// Uses a charged respawn anchor at `pos` to bind respawn (Nether) or explode (Overworld).
pub fn respawn_anchor_use(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    is_nether: bool,
) -> AnchorUseResult {
    let Some(charges) = builtin::respawn_anchor_charges(world.get_block(pos)) else {
        return AnchorUseResult::Empty;
    };
    if charges == 0 {
        return AnchorUseResult::Empty;
    }
    if !is_nether {
        let _ = world.set_block(pos, BlockStateId::AIR, registry);
        return AnchorUseResult::Exploded;
    }
    AnchorUseResult::SetRespawn(pos, charges)
}

/// Consumes 1 charge from a respawn anchor on player respawn; returns `true` if a charge was consumed.
pub fn respawn_anchor_consume_charge(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
) -> bool {
    let Some(charges) = builtin::respawn_anchor_charges(world.get_block(pos)) else {
        return false;
    };
    if charges == 0 {
        return false;
    }
    let _ = world.set_block(pos, builtin::respawn_anchor_state(charges - 1), registry);
    true
}

/// Recomputes a beacon's pyramid tier (`0..=4`) at `pos` and updates its `BlockEntity::Beacon`.
pub fn recompute_beacon(world: &mut World, pos: BlockPos) -> u8 {
    if world.get_block(pos) != builtin::BEACON {
        return 0;
    }
    // Check unobstructed sky column above beacon (allow air or glass).
    for y in (pos.y + 1)..=zc_world::MAX_Y {
        let b = world.get_block(BlockPos::new(pos.x, y, pos.z));
        if b != BlockStateId::AIR && b != builtin::GLASS {
            set_beacon_level(world, pos, 0);
            return 0;
        }
    }
    let mut level = 0u8;
    for tier in 1i32..=4 {
        let y = pos.y - tier;
        let mut ok = true;
        'ring: for dz in -tier..=tier {
            for dx in -tier..=tier {
                if !builtin::is_beacon_base_block(world.get_block(BlockPos::new(
                    pos.x + dx,
                    y,
                    pos.z + dz,
                ))) {
                    ok = false;
                    break 'ring;
                }
            }
        }
        if ok {
            level = tier as u8;
        } else {
            break;
        }
    }
    set_beacon_level(world, pos, level);
    level
}

fn set_beacon_level(world: &mut World, pos: BlockPos, level: u8) {
    if let Some(BlockEntity::Beacon { level: l, .. }) = world.block_entity_mut(pos) {
        *l = level;
    } else {
        world.set_block_entity(
            pos,
            BlockEntity::Beacon {
                level,
                primary_effect: None,
                secondary_effect: None,
            },
        );
    }
}

/// Configures a beacon's primary (and optional level-4 secondary) effect stub.
pub fn beacon_set_effects(
    world: &mut World,
    pos: BlockPos,
    primary: Option<&str>,
    secondary: Option<&str>,
) -> bool {
    let Some(BlockEntity::Beacon {
        level,
        primary_effect,
        secondary_effect,
    }) = world.block_entity_mut(pos)
    else {
        return false;
    };
    if *level == 0 {
        return false;
    }
    *primary_effect = primary.map(str::to_owned);
    *secondary_effect = if *level >= 4 {
        secondary.map(str::to_owned)
    } else {
        None
    };
    true
}

/// Recomputes a conduit's frame count and active range (`>= 16` frame blocks in
/// the 5×5×5 ring + water in the inner 3×3×3 shell).
pub fn recompute_conduit(world: &mut World, pos: BlockPos) -> (bool, u8, u8) {
    if world.get_block(pos) != builtin::CONDUIT {
        return (false, 0, 0);
    }
    // Check inner 3x3x3 around conduit is water.
    for dy in -1..=1 {
        for dz in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 && dz == 0 {
                    continue;
                }
                let b = world.get_block(BlockPos::new(pos.x + dx, pos.y + dy, pos.z + dz));
                if builtin::fluid_kind(b) != Some(builtin::FluidKind::Water) {
                    update_conduit_be(world, pos, false, 0, 0);
                    return (false, 0, 0);
                }
            }
        }
    }
    // Count valid frame blocks on the 3 orthogonal 5x5 rings at Manhattan distance 2.
    let mut frame = 0u8;
    for dy in -2i32..=2 {
        for dz in -2i32..=2 {
            for dx in -2i32..=2 {
                let on_ring = (dx == 0 && (dy.abs() == 2 || dz.abs() == 2))
                    || (dy == 0 && (dx.abs() == 2 || dz.abs() == 2))
                    || (dz == 0 && (dx.abs() == 2 || dy.abs() == 2));
                if !on_ring {
                    continue;
                }
                if builtin::is_conduit_frame_block(world.get_block(BlockPos::new(
                    pos.x + dx,
                    pos.y + dy,
                    pos.z + dz,
                ))) {
                    frame = frame.saturating_add(1);
                }
            }
        }
    }
    let active = frame >= 16;
    let range = if active {
        ((u16::from(frame) / 7) * 16).min(96) as u8
    } else {
        0
    };
    update_conduit_be(world, pos, active, frame, range);
    (active, frame, range)
}

fn update_conduit_be(world: &mut World, pos: BlockPos, active: bool, frame: u8, range: u8) {
    world.set_block_entity(
        pos,
        BlockEntity::Conduit {
            active,
            frame_blocks: frame,
            range,
        },
    );
}
