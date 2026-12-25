//! Hands-on probe for `zc-registry`: prints what the block catalog
//! contains and exercises lookup, helpers, and builder validation.
//!
//! Run: `cargo run -p zc-registry --example registry_probe`
//! List every state: `cargo run -p zc-registry --example registry_probe -- --all`

#![forbid(unsafe_code)]

use zc_registry::builtin;
use zc_registry::{BlockDef, BlockShape, Registry, RegistryBuilder, RenderLayer, ToolTag};

fn describe(registry: &Registry, key: &str) {
    match registry.get_by_key(key) {
        Some((id, def)) => println!(
            "{key:<38} id={:<4} opacity={:<3} emission={:<3} layer={:?} shape={:?} \
             collision={:<6} hardness={} tool={:?} breakable={}",
            id.get(),
            def.opacity,
            def.emission,
            def.render_layer,
            def.shape,
            def.has_collision,
            def.hardness,
            def.tool,
            def.is_breakable()
        ),
        None => println!("{key:<38} NOT FOUND"),
    }
}

#[allow(clippy::too_many_lines)] // one linear demo script
fn main() {
    let registry = Registry::builtin();
    println!("== zc-registry probe ==");
    println!(
        "registered states: {} (air + {} blocks)",
        registry.len(),
        registry.len() - 1
    );
    println!("BUILTIN_COUNT constant: {}", builtin::BUILTIN_COUNT);
    println!();

    if std::env::args().any(|arg| arg == "--all") {
        println!("-- every state, in id order --");
        for (id, def) in registry.iter() {
            println!("{:>4}  {}", id.get(), def.key);
        }
        println!();
    }

    println!("-- lookup by key (name -> id + properties) --");
    for key in [
        "zc:air",
        "zc:stone",
        "zc:grass_block",
        "zc:water",
        "zc:water_level_3",
        "zc:lava",
        "zc:obsidian",
        "zc:bedrock",
        "zc:glowstone",
        "zc:redstone_wire_15",
        "zc:tnt",
        "zc:command_block_north",
        "zc:does_not_exist",
    ] {
        describe(&registry, key);
    }
    println!();

    println!("-- state-family helpers (id arithmetic, no string parsing) --");
    println!(
        "fluid_level(water)={:?} fluid_level(water_level_3)={:?} fluid_level(stone)={:?}",
        builtin::fluid_level(builtin::WATER),
        builtin::fluid_level(builtin::WATER_LEVEL_3),
        builtin::fluid_level(builtin::STONE)
    );
    if let Some(wire) = builtin::redstone_wire_state(9) {
        println!(
            "redstone_wire_state(9) -> id {} power {:?}",
            wire.get(),
            builtin::redstone_wire_power(wire)
        );
    }
    if let Some(cb) = builtin::command_block_state(builtin::COMMAND_KIND_REPEAT, true, 3) {
        println!(
            "command_block_state(repeat, powered, facing=3) -> id {} kind={:?} \
             powered={} facing={:?} key={:?}",
            cb.get(),
            builtin::command_block_kind(cb),
            builtin::command_block_powered(cb),
            builtin::command_block_facing(cb),
            registry.get(cb).map(|def| def.key)
        );
    }
    println!();

    println!("-- builder validation (bad registrations are rejected) --");
    let mut builder = RegistryBuilder::new();
    let good = BlockDef {
        key: "test:ruby_block",
        opacity: 15,
        emission: 0,
        face_occlusion: zc_registry::face_mask::ALL,
        render_layer: RenderLayer::Opaque,
        shape: BlockShape::FullCube,
        has_collision: true,
        hardness: 3.0,
        tool: ToolTag::Pickaxe,
        props: zc_registry::BlockProps::DEFAULT,
    };
    println!(
        "register test:ruby_block      -> {:?}",
        builder.register(good)
    );
    println!(
        "register same key again       -> {:?}",
        builder.register(good)
    );
    let bad_key = BlockDef {
        key: "NoNamespace",
        ..good
    };
    println!(
        "register invalid key          -> {:?}",
        builder.register(bad_key)
    );
    let bad_opacity = BlockDef {
        key: "test:too_dark",
        opacity: 99,
        ..good
    };
    println!(
        "register opacity=99           -> {:?}",
        builder.register(bad_opacity)
    );
    let custom = builder.build();
    println!(
        "custom registry: {} states, ruby id = {:?}",
        custom.len(),
        custom
            .id_by_key("test:ruby_block")
            .map(zc_registry::BlockStateId::get)
    );
}
