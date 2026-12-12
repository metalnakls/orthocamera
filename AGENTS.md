# OrthoCamera local port

Read README.md and horizon-mod.toml before editing. Keep the source bundle
separate from Horizon's build checkout and player data.

Keep camera policy and config handling testable in src/runtime.rs. The
native mixins in src/mixins/ handle frame settings, the world projection,
and the optional border override.

Format and test the mod, then check its mixins against the pinned game. Use a
fresh scratch game with no linked player saves for visual verification.
Record unsupported camera behavior in README.md.
