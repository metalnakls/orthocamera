# OrthoCamera local port

Read README.md and horizon-mod.toml before editing. Keep the source bundle
separate from Horizon's build checkout and player data.

Keep camera policy and config handling testable in src/runtime.rs. The
native mixins in src/mixins/ handle frame settings, the world projection,
and the optional border override.

Format and test the mod, then check its mixins against the pinned game. Use a
fresh scratch game with no linked player saves for visual verification.
Record unsupported camera behavior in README.md.

## MCR pushes

W authorizes automatic fast-forward pushes after each commit and a sync
check at the end of each turn for this project, including all its mods.
This covers metalnakls-owned public and private repositories and forks.
Verify the outgoing commits and the live destination before pushing, then
verify the remote tip. Use the existing named branch on the owned remote.
If HEAD is detached, the destination is unclear, or earlier unpublished
work lacks approval, keep the commits local and report the blocker.
Never push to third-party upstreams or force-push. Branch creation, tags,
PRs, Pages deployments and releases require separate approval.
