fn orthocamera_border() -> std::ops::ControlFlow<Option<horizon_client::gfx::BorderDraw>> {
    let hide =
        mod_orthocamera::with_state(|state| state.config.enabled && state.config.hide_world_border);
    if hide {
        std::ops::ControlFlow::Break(None)
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
