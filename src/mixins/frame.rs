fn orthocamera_frame(game: &mut crate::game::Game<'_>) {
    let angles = [game.view.y_rot, game.view.x_rot];
    let world = game.title.is_none();
    let instance_dir = game.instance_dir();
    if let Err(error) = mod_orthocamera::update_frame(game, &instance_dir, angles, world) {
        log::warn!("OrthoCamera settings: {error}");
    }
}
