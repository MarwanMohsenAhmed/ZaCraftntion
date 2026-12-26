//! Deterministic per-position block-entity payload store for `zc-world`.
//!
//! Covers containers (chests, trapped chests, barrels, shulker boxes, hoppers,
//! dispensers, droppers, crafters, decorated pots), furnaces/blast furnaces/smokers,
//! brewing stands, signs, banners, lecterns, jukeboxes, bells, beehives, beacons,
//! conduits, and beds.

use std::collections::BTreeMap;

use crate::{BlockPos, ChunkPos};

/// Maximum stack size for normal stackable items.
pub const MAX_STACK_SIZE: u8 = 64;

/// Plain-data item stack stored inside block entities (and player ender chests).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeItemStack {
    /// Namespaced item key (e.g. `"zc:iron_ingot"`, `"zc:oak_planks"`).
    pub item_key: String,
    /// Stack count (`1..=64`).
    pub count: u8,
    /// Accumulated durability damage (`0` = undamaged).
    pub damage: u16,
    /// Maximum durability (`0` = non-damageable item).
    pub max_damage: u16,
    /// Optional anvil custom display name.
    pub custom_name: Option<String>,
    /// Prior anvil work penalty (`repair_cost`).
    pub repair_cost: u16,
    /// Enchantments as `(id, level)` pairs (e.g. `("sharpness", 3)`).
    pub enchantments: Vec<(String, u8)>,
    /// Preserved 27-slot payload when this item is a shulker box.
    pub shulker_contents: Option<Vec<Option<BeItemStack>>>,
}

impl BeItemStack {
    /// Creates a plain item stack with the given `item_key` and `count` (clamped to `1..=64`).
    #[must_use]
    pub fn new(item_key: impl Into<String>, count: u8) -> Self {
        Self {
            item_key: item_key.into(),
            count: count.clamp(1, MAX_STACK_SIZE),
            damage: 0,
            max_damage: 0,
            custom_name: None,
            repair_cost: 0,
            enchantments: Vec::new(),
            shulker_contents: None,
        }
    }

    /// Creates a damageable tool/armor item stack (count 1).
    #[must_use]
    pub fn tool(item_key: impl Into<String>, max_damage: u16, damage: u16) -> Self {
        Self {
            item_key: item_key.into(),
            count: 1,
            damage: damage.min(max_damage),
            max_damage,
            custom_name: None,
            repair_cost: 0,
            enchantments: Vec::new(),
            shulker_contents: None,
        }
    }

    /// Returns the maximum stack size for this item (`1` for tools/shulkers, else `64`).
    #[must_use]
    pub fn max_stack(&self) -> u8 {
        if self.max_damage > 0
            || self.shulker_contents.is_some()
            || self.item_key.ends_with("shulker_box")
            || self.item_key.ends_with("_bucket")
            || self.item_key == "zc:writable_book"
            || self.item_key == "zc:written_book"
            || self.item_key.starts_with("zc:music_disc_")
        {
            1
        } else {
            MAX_STACK_SIZE
        }
    }

    /// Returns `true` if `other` can merge into this stack.
    #[must_use]
    pub fn can_stack_with(&self, other: &Self) -> bool {
        self.max_stack() > 1
            && self.item_key == other.item_key
            && self.damage == other.damage
            && self.max_damage == other.max_damage
            && self.custom_name == other.custom_name
            && self.repair_cost == other.repair_cost
            && self.enchantments == other.enchantments
            && self.shulker_contents.is_none()
            && other.shulker_contents.is_none()
    }
}

/// Kind of inventory container block entity.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ContainerKind {
    /// Standard 27-slot chest (supports double-chest merge).
    Chest = 0,
    /// Trapped 27-slot chest (emits redstone signal equal to viewer count).
    TrappedChest = 1,
    /// 27-slot barrel.
    Barrel = 2,
    /// 27-slot shulker box (retains contents as item when broken).
    ShulkerBox = 3,
    /// 5-slot hopper (8-tick transfer cooldown, redstone lockable).
    Hopper = 4,
    /// 9-slot dispenser (executes special dispense behaviors).
    Dispenser = 5,
    /// 9-slot dropper (pushes into front container or drops item).
    Dropper = 6,
    /// 9-slot auto-crafter (3x3 crafting grid with toggleable disabled slots).
    Crafter = 7,
    /// Single-slot decorated pot (up to 64 of one stackable item).
    DecoratedPot = 8,
}

impl ContainerKind {
    /// Default slot count for this container kind.
    #[must_use]
    pub const fn default_slots(self) -> usize {
        match self {
            Self::Chest | Self::TrappedChest | Self::Barrel | Self::ShulkerBox => 27,
            Self::Hopper => 5,
            Self::Dispenser | Self::Dropper | Self::Crafter => 9,
            Self::DecoratedPot => 1,
        }
    }

    /// Converts a raw `u8` tag into a [`ContainerKind`].
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Chest),
            1 => Some(Self::TrappedChest),
            2 => Some(Self::Barrel),
            3 => Some(Self::ShulkerBox),
            4 => Some(Self::Hopper),
            5 => Some(Self::Dispenser),
            6 => Some(Self::Dropper),
            7 => Some(Self::Crafter),
            8 => Some(Self::DecoratedPot),
            _ => None,
        }
    }
}

/// Kind of smelting furnace block entity.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FurnaceBeKind {
    /// Regular furnace (200 ticks per item).
    Furnace = 0,
    /// Blast furnace (100 ticks per item, ores & metals).
    BlastFurnace = 1,
    /// Smoker (100 ticks per item, foods).
    Smoker = 2,
}

impl FurnaceBeKind {
    /// Default cook duration in ticks (`200` for furnace, `100` for blast furnace / smoker).
    #[must_use]
    pub const fn cook_ticks(self) -> u16 {
        match self {
            Self::Furnace => 200,
            Self::BlastFurnace | Self::Smoker => 100,
        }
    }

    /// Converts a raw `u8` tag into a [`FurnaceBeKind`].
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Furnace),
            1 => Some(Self::BlastFurnace),
            2 => Some(Self::Smoker),
            _ => None,
        }
    }
}

/// Per-position block-entity payload stored in [`World`](crate::World).
#[derive(Clone, Debug, PartialEq)]
pub enum BlockEntity {
    /// Inventory container (chest, barrel, shulker box, hopper, dispenser, dropper, crafter, pot).
    Container {
        /// Container kind.
        kind: ContainerKind,
        /// Fixed-length slot vector.
        slots: Vec<Option<BeItemStack>>,
        /// Optional custom name.
        custom_name: Option<String>,
        /// Optional container lock key string.
        lock_key: Option<String>,
        /// Partner position when merged into a double chest.
        double_partner: Option<BlockPos>,
        /// Remaining transfer cooldown ticks (hopper: 8 ticks).
        cooldown_ticks: u16,
        /// Bitmask of disabled crafter slots (bits `0..9`).
        disabled_slots: u16,
        /// Number of players currently viewing this container (drives trapped chest signal).
        open_count: u16,
    },
    /// Smelting furnace, blast furnace, or smoker.
    Furnace {
        /// Furnace variant.
        kind: FurnaceBeKind,
        /// Input slot (index 0).
        input: Option<BeItemStack>,
        /// Fuel slot (index 1).
        fuel: Option<BeItemStack>,
        /// Output slot (index 2).
        output: Option<BeItemStack>,
        /// Remaining burn ticks from current fuel.
        burn_time: u16,
        /// Total burn ticks of the fuel that ignited this cycle.
        burn_duration: u16,
        /// Elapsed cook ticks for the current input item.
        cook_time: u16,
        /// Total cook ticks required (`200` or `100`).
        cook_total: u16,
        /// Accumulated XP awaiting player collection.
        stored_xp: f32,
    },
    /// Brewing stand with 3 bottle slots, ingredient slot, blaze powder slot, and fuel gauge.
    BrewingStand {
        /// Three potion bottle slots.
        bottles: [Option<BeItemStack>; 3],
        /// Top ingredient slot.
        ingredient: Option<BeItemStack>,
        /// Blaze powder fuel slot.
        blaze_powder: Option<BeItemStack>,
        /// Remaining brew charges (`0..=20`).
        fuel: u8,
        /// Remaining ticks in active 400-tick brew cycle (`0` = idle).
        brew_time: u16,
    },
    /// Standing, wall, or hanging sign with front and back 4-line text.
    Sign {
        /// Front 4 text lines.
        front_lines: [String; 4],
        /// Back 4 text lines.
        back_lines: [String; 4],
        /// Glow ink sac applied.
        glowing: bool,
        /// Honeycomb waxed (prevents further editing).
        waxed: bool,
        /// Dye color index (`0..=15`, default `15` = black).
        color: u8,
    },
    /// Banner with base color and ordered `(pattern_id, dye_color)` layers.
    Banner {
        /// Base dye color (`0..=15`).
        base_color: u8,
        /// Applied banner patterns (up to 6 in survival).
        patterns: Vec<(String, u8)>,
    },
    /// Lectern holding a book and active page index.
    Lectern {
        /// Optional held book title.
        book_title: Option<String>,
        /// Pages of the held book.
        pages: Vec<String>,
        /// Zero-based active page index.
        current_page: u16,
    },
    /// Jukebox holding a music disc and playback tick counter.
    Jukebox {
        /// Inserted disc item key (e.g. `"zc:music_disc_cat"`).
        record_key: Option<String>,
        /// Elapsed playback ticks since insertion.
        ticks_playing: u64,
    },
    /// Bell with active ring animation countdown.
    Bell {
        /// Remaining ticks of ringing (`0` = silent, `50` on trigger).
        ringing_ticks: u8,
        /// Direction index struck (`0..=5`).
        ring_direction: u8,
    },
    /// Beehive or bee nest with bee occupants and honey accumulation.
    Beehive {
        /// Number of bees housed (`0..=3`).
        bee_count: u8,
        /// Current honey level (`0..=5`).
        honey_level: u8,
        /// Progress ticks toward next honey level.
        flower_ticks: u32,
    },
    /// Beacon with computed pyramid tier (`0..=4`) and active status effect stubs.
    Beacon {
        /// Validated pyramid tier (`0..=4`).
        level: u8,
        /// Primary status effect key (e.g. `"speed"`, `"haste"`).
        primary_effect: Option<String>,
        /// Secondary status effect key (requires `level == 4`).
        secondary_effect: Option<String>,
    },
    /// Conduit with computed frame count and activation range.
    Conduit {
        /// Whether the conduit is active (`frame_blocks >= 16` and submerged).
        active: bool,
        /// Valid prismarine/sea-lantern frame blocks in the 5×5×5 ring.
        frame_blocks: u8,
        /// Effect radius in blocks (`0` when inactive, up to `96`).
        range: u8,
    },
    /// Bed block entity tracking dye color and occupancy.
    Bed {
        /// Dye color index (`0..=15`).
        color: u8,
        /// Whether a player or villager currently occupies the bed.
        occupied: bool,
    },
}

impl BlockEntity {
    /// Constructs an empty container of `kind`.
    #[must_use]
    pub fn new_container(kind: ContainerKind) -> Self {
        Self::Container {
            kind,
            slots: vec![None; kind.default_slots()],
            custom_name: None,
            lock_key: None,
            double_partner: None,
            cooldown_ticks: 0,
            disabled_slots: 0,
            open_count: 0,
        }
    }

    /// Constructs an idle furnace of `kind`.
    #[must_use]
    pub fn new_furnace(kind: FurnaceBeKind) -> Self {
        Self::Furnace {
            kind,
            input: None,
            fuel: None,
            output: None,
            burn_time: 0,
            burn_duration: 0,
            cook_time: 0,
            cook_total: kind.cook_ticks(),
            stored_xp: 0.0,
        }
    }

    /// Constructs an empty brewing stand.
    #[must_use]
    pub fn new_brewing_stand() -> Self {
        Self::BrewingStand {
            bottles: [None, None, None],
            ingredient: None,
            blaze_powder: None,
            fuel: 0,
            brew_time: 0,
        }
    }

    /// Constructs a blank sign.
    #[must_use]
    pub fn new_sign() -> Self {
        Self::Sign {
            front_lines: [String::new(), String::new(), String::new(), String::new()],
            back_lines: [String::new(), String::new(), String::new(), String::new()],
            glowing: false,
            waxed: false,
            color: 15,
        }
    }

    /// Computes the Java-parity redstone comparator output (`0..=15`) for this block entity.
    #[must_use]
    pub fn comparator_signal(&self) -> u8 {
        match self {
            Self::Container {
                kind: ContainerKind::Crafter,
                slots,
                disabled_slots,
                ..
            } => {
                // Crafter comparator signal = count of occupied OR disabled slots (0..=9).
                let mut count = 0u8;
                for (i, slot) in slots.iter().enumerate().take(9) {
                    if slot.is_some() || (disabled_slots & (1 << i)) != 0 {
                        count += 1;
                    }
                }
                count
            }
            Self::Container { slots, .. } => container_slots_comparator(slots),
            Self::Furnace {
                input,
                fuel,
                output,
                ..
            } => {
                let slots = [input.clone(), fuel.clone(), output.clone()];
                container_slots_comparator(&slots)
            }
            Self::BrewingStand {
                bottles,
                ingredient,
                blaze_powder,
                ..
            } => {
                let slots = [
                    bottles[0].clone(),
                    bottles[1].clone(),
                    bottles[2].clone(),
                    ingredient.clone(),
                    blaze_powder.clone(),
                ];
                container_slots_comparator(&slots)
            }
            Self::Lectern {
                book_title,
                pages,
                current_page,
            } => {
                if book_title.is_none() || pages.is_empty() {
                    return 0;
                }
                if pages.len() == 1 {
                    return 15;
                }
                let p = f64::from(*current_page);
                #[allow(clippy::cast_precision_loss)]
                let max_p = (pages.len() - 1) as f64;
                ((1.0 + (p / max_p) * 14.0).floor() as u8).min(15)
            }
            Self::Jukebox { record_key, .. } => record_key.as_deref().map_or(0, disc_comparator_id),
            Self::Beehive { honey_level, .. } => (*honey_level).min(5),
            Self::Sign { .. }
            | Self::Banner { .. }
            | Self::Bell { .. }
            | Self::Beacon { .. }
            | Self::Conduit { .. }
            | Self::Bed { .. } => 0,
        }
    }

    /// Attempts to insert `stack` into a `Container` block entity.
    /// Returns any leftover stack that did not fit (or `None` if fully inserted).
    pub fn container_insert(&mut self, mut stack: BeItemStack) -> Option<BeItemStack> {
        let Self::Container {
            kind,
            slots,
            disabled_slots,
            ..
        } = self
        else {
            return Some(stack);
        };
        // Shulker boxes cannot contain other shulker boxes.
        if *kind == ContainerKind::ShulkerBox
            && (stack.shulker_contents.is_some() || stack.item_key.ends_with("shulker_box"))
        {
            return Some(stack);
        }
        // Pass 1: merge into existing matching stacks.
        for (idx, slot) in slots.iter_mut().enumerate() {
            if *kind == ContainerKind::Crafter && (*disabled_slots & (1 << idx)) != 0 {
                continue;
            }
            if let Some(existing) = slot.as_mut() {
                if existing.can_stack_with(&stack) {
                    let room = existing.max_stack().saturating_sub(existing.count);
                    if room > 0 {
                        let move_n = room.min(stack.count);
                        existing.count += move_n;
                        stack.count -= move_n;
                        if stack.count == 0 {
                            return None;
                        }
                    }
                }
            }
        }
        // Pass 2: place into first empty enabled slot.
        for (idx, slot) in slots.iter_mut().enumerate() {
            if *kind == ContainerKind::Crafter && (*disabled_slots & (1 << idx)) != 0 {
                continue;
            }
            if slot.is_none() {
                let cap = stack.max_stack();
                if stack.count <= cap {
                    *slot = Some(stack);
                    return None;
                }
                let mut part = stack.clone();
                part.count = cap;
                *slot = Some(part);
                stack.count -= cap;
            }
        }
        Some(stack)
    }

    /// Removes and returns 1 item from the first non-empty slot of a `Container`.
    pub fn container_take_one(&mut self) -> Option<BeItemStack> {
        let Self::Container { slots, .. } = self else {
            return None;
        };
        for slot in slots.iter_mut() {
            if let Some(st) = slot.as_mut() {
                let mut one = st.clone();
                one.count = 1;
                if st.count <= 1 {
                    *slot = None;
                } else {
                    st.count -= 1;
                }
                return Some(one);
            }
        }
        None
    }
}

/// Computes standard Java comparator signal (`0..=15`) from container slots:
/// `floor(1 + (sum(count / max_stack) / slots.len()) * 14)` when non-empty, else `0`.
#[must_use]
pub fn container_slots_comparator(slots: &[Option<BeItemStack>]) -> u8 {
    if slots.is_empty() {
        return 0;
    }
    let mut sum = 0.0f64;
    let mut non_empty = false;
    for s in slots.iter().flatten() {
        non_empty = true;
        sum += f64::from(s.count) / f64::from(s.max_stack().max(1));
    }
    if !non_empty {
        return 0;
    }
    #[allow(clippy::cast_precision_loss)]
    let frac = (sum / slots.len() as f64).clamp(0.0, 1.0);
    ((1.0 + frac * 14.0).floor() as u8).min(15)
}

/// Maps a music disc key to its Java comparator output (`1..=15`).
#[must_use]
pub fn disc_comparator_id(key: &str) -> u8 {
    match key {
        "zc:music_disc_13" => 1,
        "zc:music_disc_cat" => 2,
        "zc:music_disc_blocks" => 3,
        "zc:music_disc_chirp" => 4,
        "zc:music_disc_far" => 5,
        "zc:music_disc_mall" => 6,
        "zc:music_disc_mellohi" => 7,
        "zc:music_disc_stal" => 8,
        "zc:music_disc_strad" => 9,
        "zc:music_disc_ward" => 10,
        "zc:music_disc_11" => 11,
        "zc:music_disc_wait" => 12,
        "zc:music_disc_pigstep" => 13,
        "zc:music_disc_otherside" => 14,
        _ => 15,
    }
}

/// Deterministic ordered map of per-position block entities owned by [`World`](crate::World).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockEntityStore {
    entries: BTreeMap<BlockPos, BlockEntity>,
}

impl BlockEntityStore {
    /// Creates an empty block-entity store.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }

    /// Returns a reference to the block entity at `pos`, if present.
    #[must_use]
    pub fn get(&self, pos: BlockPos) -> Option<&BlockEntity> {
        self.entries.get(&pos)
    }

    /// Returns a mutable reference to the block entity at `pos`, if present.
    #[must_use]
    pub fn get_mut(&mut self, pos: BlockPos) -> Option<&mut BlockEntity> {
        self.entries.get_mut(&pos)
    }

    /// Inserts or replaces the block entity at `pos`, returning any previous entry.
    pub fn insert(&mut self, pos: BlockPos, entity: BlockEntity) -> Option<BlockEntity> {
        self.entries.insert(pos, entity)
    }

    /// Removes and returns the block entity at `pos`, if present.
    pub fn remove(&mut self, pos: BlockPos) -> Option<BlockEntity> {
        self.entries.remove(&pos)
    }

    /// Removes all block entities residing inside `chunk_pos`.
    pub fn remove_chunk(&mut self, chunk_pos: ChunkPos) {
        self.entries.retain(|pos, _| pos.chunk_pos() != chunk_pos);
    }

    /// Iterates over all `(BlockPos, &BlockEntity)` pairs in canonical sorted `BlockPos` order.
    pub fn iter(&self) -> impl Iterator<Item = (BlockPos, &BlockEntity)> {
        self.entries.iter().map(|(&pos, be)| (pos, be))
    }

    /// Returns all stored positions in canonical sorted order.
    #[must_use]
    pub fn positions(&self) -> Vec<BlockPos> {
        self.entries.keys().copied().collect()
    }

    /// Number of stored block entities.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if no block entities are stored.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Folds the entire store into an FNV-1a `hash` deterministically.
    #[allow(
        clippy::too_many_lines,
        clippy::items_after_statements,
        clippy::ref_option
    )]
    pub(crate) fn hash_into(&self, hash: &mut u64) {
        if self.entries.is_empty() {
            return;
        }
        fn mix_bytes(h: &mut u64, bytes: &[u8]) {
            for &b in bytes {
                *h = (*h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
            }
        }
        fn mix_str(h: &mut u64, s: &str) {
            mix_bytes(h, &(s.len() as u32).to_le_bytes());
            mix_bytes(h, s.as_bytes());
        }
        fn mix_opt_str(h: &mut u64, s: &Option<String>) {
            match s {
                Some(v) => {
                    mix_bytes(h, &[1]);
                    mix_str(h, v);
                }
                None => mix_bytes(h, &[0]),
            }
        }
        fn mix_item(h: &mut u64, item: &Option<BeItemStack>) {
            match item {
                None => mix_bytes(h, &[0]),
                Some(st) => {
                    mix_bytes(h, &[1]);
                    mix_str(h, &st.item_key);
                    mix_bytes(h, &[st.count]);
                    mix_bytes(h, &st.damage.to_le_bytes());
                    mix_bytes(h, &st.max_damage.to_le_bytes());
                    mix_opt_str(h, &st.custom_name);
                    mix_bytes(h, &st.repair_cost.to_le_bytes());
                    mix_bytes(h, &(st.enchantments.len() as u32).to_le_bytes());
                    for (ek, el) in &st.enchantments {
                        mix_str(h, ek);
                        mix_bytes(h, &[*el]);
                    }
                    match &st.shulker_contents {
                        None => mix_bytes(h, &[0]),
                        Some(sub) => {
                            mix_bytes(h, &[1]);
                            mix_bytes(h, &(sub.len() as u32).to_le_bytes());
                            for s in sub {
                                mix_item(h, s);
                            }
                        }
                    }
                }
            }
        }

        mix_bytes(hash, b"ZCBE");
        mix_bytes(hash, &(self.entries.len() as u32).to_le_bytes());
        for (&pos, be) in &self.entries {
            mix_bytes(hash, &pos.x.to_le_bytes());
            mix_bytes(hash, &pos.y.to_le_bytes());
            mix_bytes(hash, &pos.z.to_le_bytes());
            match be {
                BlockEntity::Container {
                    kind,
                    slots,
                    custom_name,
                    lock_key,
                    double_partner,
                    cooldown_ticks,
                    disabled_slots,
                    open_count,
                } => {
                    mix_bytes(hash, &[0, *kind as u8]);
                    mix_bytes(hash, &(slots.len() as u32).to_le_bytes());
                    for s in slots {
                        mix_item(hash, s);
                    }
                    mix_opt_str(hash, custom_name);
                    mix_opt_str(hash, lock_key);
                    if let Some(p) = double_partner {
                        mix_bytes(hash, &[1]);
                        mix_bytes(hash, &p.x.to_le_bytes());
                        mix_bytes(hash, &p.y.to_le_bytes());
                        mix_bytes(hash, &p.z.to_le_bytes());
                    } else {
                        mix_bytes(hash, &[0]);
                    }
                    mix_bytes(hash, &cooldown_ticks.to_le_bytes());
                    mix_bytes(hash, &disabled_slots.to_le_bytes());
                    mix_bytes(hash, &open_count.to_le_bytes());
                }
                BlockEntity::Furnace {
                    kind,
                    input,
                    fuel,
                    output,
                    burn_time,
                    burn_duration,
                    cook_time,
                    cook_total,
                    stored_xp,
                } => {
                    mix_bytes(hash, &[1, *kind as u8]);
                    mix_item(hash, input);
                    mix_item(hash, fuel);
                    mix_item(hash, output);
                    mix_bytes(hash, &burn_time.to_le_bytes());
                    mix_bytes(hash, &burn_duration.to_le_bytes());
                    mix_bytes(hash, &cook_time.to_le_bytes());
                    mix_bytes(hash, &cook_total.to_le_bytes());
                    let xp_bits = if *stored_xp == 0.0 {
                        0.0f32.to_bits()
                    } else {
                        stored_xp.to_bits()
                    };
                    mix_bytes(hash, &xp_bits.to_le_bytes());
                }
                BlockEntity::BrewingStand {
                    bottles,
                    ingredient,
                    blaze_powder,
                    fuel,
                    brew_time,
                } => {
                    mix_bytes(hash, &[2]);
                    for b in bottles {
                        mix_item(hash, b);
                    }
                    mix_item(hash, ingredient);
                    mix_item(hash, blaze_powder);
                    mix_bytes(hash, &[*fuel]);
                    mix_bytes(hash, &brew_time.to_le_bytes());
                }
                BlockEntity::Sign {
                    front_lines,
                    back_lines,
                    glowing,
                    waxed,
                    color,
                } => {
                    mix_bytes(hash, &[3]);
                    for l in front_lines {
                        mix_str(hash, l);
                    }
                    for l in back_lines {
                        mix_str(hash, l);
                    }
                    mix_bytes(hash, &[u8::from(*glowing), u8::from(*waxed), *color]);
                }
                BlockEntity::Banner {
                    base_color,
                    patterns,
                } => {
                    mix_bytes(hash, &[4, *base_color]);
                    mix_bytes(hash, &(patterns.len() as u32).to_le_bytes());
                    for (pk, pc) in patterns {
                        mix_str(hash, pk);
                        mix_bytes(hash, &[*pc]);
                    }
                }
                BlockEntity::Lectern {
                    book_title,
                    pages,
                    current_page,
                } => {
                    mix_bytes(hash, &[5]);
                    mix_opt_str(hash, book_title);
                    mix_bytes(hash, &(pages.len() as u32).to_le_bytes());
                    for p in pages {
                        mix_str(hash, p);
                    }
                    mix_bytes(hash, &current_page.to_le_bytes());
                }
                BlockEntity::Jukebox {
                    record_key,
                    ticks_playing,
                } => {
                    mix_bytes(hash, &[6]);
                    mix_opt_str(hash, record_key);
                    mix_bytes(hash, &ticks_playing.to_le_bytes());
                }
                BlockEntity::Bell {
                    ringing_ticks,
                    ring_direction,
                } => {
                    mix_bytes(hash, &[7, *ringing_ticks, *ring_direction]);
                }
                BlockEntity::Beehive {
                    bee_count,
                    honey_level,
                    flower_ticks,
                } => {
                    mix_bytes(hash, &[8, *bee_count, *honey_level]);
                    mix_bytes(hash, &flower_ticks.to_le_bytes());
                }
                BlockEntity::Beacon {
                    level,
                    primary_effect,
                    secondary_effect,
                } => {
                    mix_bytes(hash, &[9, *level]);
                    mix_opt_str(hash, primary_effect);
                    mix_opt_str(hash, secondary_effect);
                }
                BlockEntity::Conduit {
                    active,
                    frame_blocks,
                    range,
                } => {
                    mix_bytes(hash, &[10, u8::from(*active), *frame_blocks, *range]);
                }
                BlockEntity::Bed { color, occupied } => {
                    mix_bytes(hash, &[11, *color, u8::from(*occupied)]);
                }
            }
        }
    }
}
