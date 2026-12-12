use mod_api::{CameraType, ClientHost};
use serde::{Deserialize, Serialize};
use std::{
    path::Path,
    sync::{Mutex, OnceLock},
};

use crate::projection::{self, Lens};

const ID: &str = "orthocamera";
/// Action id and the installed Java mapping's default.
pub const KEYS: [(&str, &str); 8] = [
    ("toggle", "key.keyboard.keypad.4"),
    ("scale_increase", "key.keyboard.keypad.subtract"),
    ("scale_decrease", "key.keyboard.keypad.add"),
    ("fix_camera", "key.keyboard.keypad.multiply"),
    ("fixed_camera_rotate_up", "key.keyboard.unknown"),
    ("fixed_camera_rotate_down", "key.keyboard.unknown"),
    ("fixed_camera_rotate_left", "key.keyboard.unknown"),
    ("fixed_camera_rotate_right", "key.keyboard.unknown"),
];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub enabled: bool,
    pub save_enabled_state: bool,
    pub hide_world_border: bool,
    pub scale_x: f32,
    pub scale_y: f32,
    pub min_distance: f32,
    pub max_distance: f32,
    pub fixed: bool,
    pub fixed_yaw: f32,
    pub fixed_pitch: f32,
    pub fixed_rotate_speed_y: f32,
    pub fixed_rotate_speed_x: f32,
    pub auto_third_person: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: false,
            save_enabled_state: false,
            hide_world_border: false,
            scale_x: 3.0,
            scale_y: 3.0,
            min_distance: -1000.0,
            max_distance: 1000.0,
            fixed: false,
            fixed_yaw: 0.0,
            fixed_pitch: 0.0,
            fixed_rotate_speed_y: 3.0,
            fixed_rotate_speed_x: 3.0,
            auto_third_person: true,
        }
    }
}

impl Config {
    pub fn valid(mut self) -> Self {
        let defaults = Self::default();
        for (value, fallback) in [
            (&mut self.scale_x, defaults.scale_x),
            (&mut self.scale_y, defaults.scale_y),
        ] {
            *value = if value.is_finite() {
                value.clamp(0.01, 10_000.0)
            } else {
                fallback
            };
        }
        if !self.min_distance.is_finite()
            || !self.max_distance.is_finite()
            || !(self.max_distance - self.min_distance).is_finite()
            || self.max_distance - self.min_distance < 1.0
        {
            self.min_distance = defaults.min_distance;
            self.max_distance = defaults.max_distance;
        }
        if !self.fixed_yaw.is_finite() {
            self.fixed_yaw = 0.0;
        }
        if !self.fixed_pitch.is_finite() {
            self.fixed_pitch = 0.0;
        }
        self.fixed_yaw = self.fixed_yaw.rem_euclid(360.0);
        self.fixed_pitch = self.fixed_pitch.clamp(-90.0, 90.0);
        if !self.fixed_rotate_speed_x.is_finite() {
            self.fixed_rotate_speed_x = 3.0;
        }
        if !self.fixed_rotate_speed_y.is_finite() {
            self.fixed_rotate_speed_y = 3.0;
        }
        self.enabled &= self.save_enabled_state;
        self
    }

    pub fn zoom(&mut self, factor: f32) {
        self.scale_x = (self.scale_x * factor).clamp(0.01, 10_000.0);
        self.scale_y = (self.scale_y * factor).clamp(0.01, 10_000.0);
    }

    pub fn rotate(&mut self, yaw: f32, pitch: f32) {
        self.fixed_yaw = (self.fixed_yaw + yaw).rem_euclid(360.0);
        self.fixed_pitch = (self.fixed_pitch + pitch).clamp(-90.0, 90.0);
    }
}

#[derive(Default)]
pub struct State {
    pub config: Config,
    pub loaded: bool,
    pub dirty: bool,
    pub previous_camera: Option<CameraType>,
}

static STATE: OnceLock<Mutex<State>> = OnceLock::new();
pub fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut state = STATE
        .get_or_init(|| Mutex::new(State::default()))
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    f(&mut state)
}

fn publish_settings(host: &dyn ClientHost, c: &Config) {
    host.set_setting(ID, "enabled", &c.enabled.to_string());
    host.set_setting(ID, "save_enabled_state", &c.save_enabled_state.to_string());
    host.set_setting(ID, "hide_world_border", &c.hide_world_border.to_string());
    host.set_setting(ID, "auto_third_person", &c.auto_third_person.to_string());
    host.set_setting(ID, "fixed", &c.fixed.to_string());
    host.set_setting(ID, "scale_x", &c.scale_x.to_string());
    host.set_setting(ID, "scale_y", &c.scale_y.to_string());
    host.set_setting(ID, "fixed_yaw", &c.fixed_yaw.to_string());
    host.set_setting(ID, "fixed_pitch", &c.fixed_pitch.to_string());
    host.set_setting(ID, "fixed_rotate_speed_y", &c.fixed_rotate_speed_y.to_string());
    host.set_setting(ID, "fixed_rotate_speed_x", &c.fixed_rotate_speed_x.to_string());
    host.set_setting(ID, "min_distance", &c.min_distance.to_string());
    host.set_setting(ID, "max_distance", &c.max_distance.to_string());
}
pub fn change(host: &dyn ClientHost, key: &str) {
    with_state(|state| {
        if !state.loaded {
            state.config = load(&host.instance_dir().join("config/orthocamera.json"));
            state.loaded = true;
        }
        let c = &mut state.config;
        match key {
            "enabled" => c.enabled = host.setting_bool(key).unwrap_or(c.enabled),
            "save_enabled_state" => c.save_enabled_state = host.setting_bool(key).unwrap_or(c.save_enabled_state),
            "hide_world_border" => c.hide_world_border = host.setting_bool(key).unwrap_or(c.hide_world_border),
            "auto_third_person" => c.auto_third_person = host.setting_bool(key).unwrap_or(c.auto_third_person),
            "fixed" => c.fixed = host.setting_bool(key).unwrap_or(c.fixed),
            "scale_x" => c.scale_x = host.setting_f64(key).map(|v| v as f32).unwrap_or(c.scale_x),
            "scale_y" => c.scale_y = host.setting_f64(key).map(|v| v as f32).unwrap_or(c.scale_y),
            "fixed_yaw" => c.fixed_yaw = host.setting_f64(key).map(|v| v as f32).unwrap_or(c.fixed_yaw),
            "fixed_pitch" => c.fixed_pitch = host.setting_f64(key).map(|v| v as f32).unwrap_or(c.fixed_pitch),
            "fixed_rotate_speed_y" => c.fixed_rotate_speed_y = host.setting_f64(key).map(|v| v as f32).unwrap_or(c.fixed_rotate_speed_y),
            "fixed_rotate_speed_x" => c.fixed_rotate_speed_x = host.setting_f64(key).map(|v| v as f32).unwrap_or(c.fixed_rotate_speed_x),
            "min_distance" => c.min_distance = host.setting_f64(key).map(|v| v as f32).unwrap_or(c.min_distance),
            "max_distance" => c.max_distance = host.setting_f64(key).map(|v| v as f32).unwrap_or(c.max_distance),
            _ => return,
        }
        state.dirty = true;
    });
}

pub fn update_frame(
    host: &mut dyn ClientHost,
    instance_dir: &Path,
    [yaw, pitch]: [f32; 2],
    world: bool,
) -> std::io::Result<()> {
    let path = instance_dir.join("config/orthocamera.json");
    with_state(|state| {
        if !state.loaded {
            state.config = load(&path);
            publish_settings(host, &state.config);
            state.loaded = true;
        }
        if world && host.playing() {
            for (action, _) in KEYS {
                while host.consume_click(ID, action) {
                    state.apply_key(action, yaw, pitch);
                }
            }
        }
        if let Some(request) = state.camera_request(world, host.camera_type()) {
            host.set_camera_type(request);
        }
        let c = &state.config;
        projection::publish((world && c.enabled).then_some(Lens {
            width: c.scale_x,
            height: c.scale_y,
            near: c.min_distance,
            far: c.max_distance,
        }));
        if state.dirty {
            save(&path, &state.config)?;
            publish_settings(host, &state.config);
            state.dirty = false;
        }
        Ok(())
    })
}

impl State {
    // Apply this transition once, regardless of whether a key or the saved
    // config enabled the lens. F5 remains free to change the view afterward.
    fn camera_request(&mut self, world: bool, current: CameraType) -> Option<CameraType> {
        if world && self.config.enabled && self.config.auto_third_person {
            if self.previous_camera.is_none() {
                self.previous_camera = Some(current);
                return Some(CameraType::ThirdPersonBack);
            }
            None
        } else {
            self.previous_camera.take()
        }
    }

    fn apply_key(&mut self, action: &str, yaw: f32, pitch: f32) {
        let c = &mut self.config;
        match action {
            "toggle" => c.enabled = !c.enabled,
            "scale_increase" if c.enabled => c.zoom(1.1),
            "scale_decrease" if c.enabled => c.zoom(1.0 / 1.1),
            "fix_camera" if c.enabled => {
                c.fixed = !c.fixed;
                if c.fixed {
                    c.fixed_yaw = yaw;
                    c.fixed_pitch = pitch;
                }
            }
            "fixed_camera_rotate_left" if c.enabled && c.fixed => {
                c.rotate(c.fixed_rotate_speed_y, 0.0)
            }
            "fixed_camera_rotate_right" if c.enabled && c.fixed => {
                c.rotate(-c.fixed_rotate_speed_y, 0.0)
            }
            "fixed_camera_rotate_up" if c.enabled && c.fixed => {
                c.rotate(0.0, c.fixed_rotate_speed_x)
            }
            "fixed_camera_rotate_down" if c.enabled && c.fixed => {
                c.rotate(0.0, -c.fixed_rotate_speed_x)
            }
            _ => return,
        }
        self.dirty = true;
    }
}

pub fn load(path: &Path) -> Config {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|json| serde_json::from_str::<Config>(&json).ok())
        .unwrap_or_default()
        .valid()
}

pub fn save(path: &Path, config: &Config) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_vec_pretty(config)?;
    std::fs::write(path, json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_defaults_and_scale_limits() {
        let mut c = Config::default();
        c.zoom(1.1);
        assert!((c.scale_x - 3.3).abs() < 0.0001);
        c.zoom(1.0e10);
        assert_eq!(c.scale_x, 10_000.0);
        c.rotate(-5.0, 100.0);
        assert_eq!((c.fixed_yaw, c.fixed_pitch), (355.0, 90.0));
    }

    #[test]
    fn restored_ortho_enters_once_and_restores_the_original_camera() {
        use CameraType::*;
        let mut state = State::default();
        state.config.enabled = true;
        state.config.save_enabled_state = true;
        assert_eq!(state.camera_request(false, FirstPerson), None);
        assert_eq!(state.camera_request(true, FirstPerson), Some(ThirdPersonBack));
        assert_eq!(state.camera_request(true, ThirdPersonFront), None);
        state.apply_key("toggle", 0.0, 0.0);
        assert_eq!(state.camera_request(true, ThirdPersonFront), Some(FirstPerson));
        assert_eq!(state.camera_request(true, FirstPerson), None);
    }

    #[test]
    fn leaving_the_world_releases_the_camera_and_reentry_recaptures_it() {
        use CameraType::*;
        let mut state = State::default();
        state.apply_key("toggle", 0.0, 0.0);
        assert_eq!(state.camera_request(true, ThirdPersonFront), Some(ThirdPersonBack));
        assert_eq!(state.camera_request(false, ThirdPersonBack), Some(ThirdPersonFront));
        assert_eq!(state.camera_request(true, FirstPerson), Some(ThirdPersonBack));
    }

    #[test]
    fn an_overflowing_depth_span_falls_back_to_the_default_lens() {
        let lens = Config {
            min_distance: -f32::MAX,
            max_distance: f32::MAX,
            ..Default::default()
        }.valid();
        assert_eq!((lens.min_distance, lens.max_distance), (-1000., 1000.));
    }

    #[test]
    fn enabled_state_is_only_restored_when_requested() {
        let mut c = Config {
            enabled: true,
            ..Default::default()
        };
        assert!(!c.clone().valid().enabled);
        c.save_enabled_state = true;
        assert!(c.valid().enabled);
    }
}
