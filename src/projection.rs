use std::sync::RwLock;

#[derive(Clone, Copy)]
pub struct Lens {
    pub width: f32,
    pub height: f32,
    pub near: f32,
    pub far: f32,
}

// Camera settings are published together for all projection reads in a frame.
static LENS: RwLock<Option<Lens>> = RwLock::new(None);

pub fn publish(lens: Option<Lens>) {
    *LENS.write().unwrap_or_else(|poison| poison.into_inner()) = lens;
}

pub fn lens() -> Option<Lens> {
    *LENS.read().unwrap_or_else(|poison| poison.into_inner())
}
