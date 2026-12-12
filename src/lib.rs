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
        registrar.register_setting(mod_api::SettingSpec::toggle("enabled", "orthocamera.setting.enabled", false)).expect("enabled");
        registrar.register_setting(mod_api::SettingSpec::toggle("save_enabled_state", "orthocamera.setting.save_enabled_state", false)).expect("save_enabled_state");
        registrar.register_setting(mod_api::SettingSpec::toggle("hide_world_border", "orthocamera.setting.hide_world_border", false)).expect("hide_world_border");
        registrar.register_setting(mod_api::SettingSpec::toggle("auto_third_person", "orthocamera.setting.auto_third_person", true)).expect("auto_third_person");
        registrar.register_setting(mod_api::SettingSpec::toggle("fixed", "orthocamera.setting.fixed", false)).expect("fixed");
        registrar.register_setting(mod_api::SettingSpec::range("scale_x", "orthocamera.setting.scale_x", 0.01, 10000.0, 0.01, 3.0)).expect("scale_x");
        registrar.register_setting(mod_api::SettingSpec::range("scale_y", "orthocamera.setting.scale_y", 0.01, 10000.0, 0.01, 3.0)).expect("scale_y");
        registrar.register_setting(mod_api::SettingSpec::range("fixed_yaw", "orthocamera.setting.fixed_yaw", 0.0, 360.0, 1.0, 0.0)).expect("fixed_yaw");
        registrar.register_setting(mod_api::SettingSpec::range("fixed_pitch", "orthocamera.setting.fixed_pitch", -90.0, 90.0, 1.0, 0.0)).expect("fixed_pitch");
        registrar.register_setting(mod_api::SettingSpec::range("fixed_rotate_speed_y", "orthocamera.setting.fixed_rotate_speed_y", 0.0, 90.0, 0.5, 3.0)).expect("fixed_rotate_speed_y");
        registrar.register_setting(mod_api::SettingSpec::range("fixed_rotate_speed_x", "orthocamera.setting.fixed_rotate_speed_x", 0.0, 90.0, 0.5, 3.0)).expect("fixed_rotate_speed_x");
        registrar.register_setting(mod_api::SettingSpec::range("min_distance", "orthocamera.setting.min_distance", -10000.0, 0.0, 1.0, -1000.0)).expect("min_distance");
        registrar.register_setting(mod_api::SettingSpec::range("max_distance", "orthocamera.setting.max_distance", 1.0, 10000.0, 1.0, 1000.0)).expect("max_distance");

        for (name, key) in runtime::KEYS {
            registrar.register_key_mapping(
                KeyRegistration::new(name, key)
                    .label(&format!("key.orthocamera.{name}"))
                    .context(KeyConflictContext::InGame),
            );
        }
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut mod_api::SettingChangedEvent<'_>) {
        runtime::change(host, event.key);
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
