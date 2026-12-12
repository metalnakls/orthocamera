# OrthoCamera for Horizon (local source port)

This local native SDK mod ports the installed `OrthoCamera-0.1.11+26.3.jar` (DimasKama, MIT). The original license is in `LICENSE_ORTHOCAMERA`.

Implemented: a true reversed-depth orthographic world projection, the matching world frustum, fixed yaw/pitch, zoom scaling, automatic third-person switch with previous view restoration, optional world-border hiding, and the Java config defaults and file format. `config/orthocamera.json` is read from the game folder and saved after a change. The saved enabled state also applies automatic third person on world entry. Leaving the world or toggling the lens off restores the original perspective. While active, the lens lets the player cycle views normally.

The port lists its keys in Horizon’s Controls under OrthoCamera. Keypad 4 toggles the orthographic view, keypad minus and plus change scale by a factor of 1.1, and keypad multiply fixes the camera. The four rotation directions are unbound by default. Horizon’s ordinary perspective binding remains separate. OrthoCamera settings are edited in its config file. Shader-pack assumptions about perspective still need visual checking.

The native build and mixins revisions are pinned in `horizon-mod.toml`. The pinned engine exposes its world projection as a replaceable function so rendering and culling use the same orthographic lens. With a matching SDK available, run `cargo horizon-mod check` and `cargo test --lib`. Run `cargo horizon-mod build` to package the source, then use the Horizon launcher’s native build to compile the mixins for the pinned game.

## In-game settings

The thirteen options and shortcuts update the same camera state. The first frame reads orthocamera.json and mirrors it to the SDK. Changes save at frame time. Test keypad zoom and the Config page together. Restart with Remember camera mode on and off.
