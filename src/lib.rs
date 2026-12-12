use mod_api::{
    CameraDistanceEvent, CameraPoseEvent, ClientHost, Hooks, KeyConflictContext, KeyRegistration,
    Registrar, RegistrationContext,
};

mod projection;
mod runtime;

pub use projection::lens;
pub use runtime::{update_frame, with_state};

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for (name, key) in runtime::KEYS {
            registrar.register_key_mapping(
                KeyRegistration::new(name, key)
                    .label(&format!("key.orthocamera.{name}"))
                    .context(KeyConflictContext::InGame),
            );
        }
    }

    fn camera_distance(&self, _: &dyn ClientHost, event: &mut CameraDistanceEvent<'_>) {
        if with_state(|state| state.config.enabled) {
            event.distance = 0.0;
        }
    }

    fn camera_pose(&self, _: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        with_state(|state| {
            if state.config.enabled && state.config.fixed {
                event.yaw = state.config.fixed_yaw;
                event.pitch = state.config.fixed_pitch;
            }
        });
    }
}
