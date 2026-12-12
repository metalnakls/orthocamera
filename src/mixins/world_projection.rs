fn orthographic_projection(value: Mat4, aspect: f32) -> Mat4 {
    let Some(lens) = mod_orthocamera::lens() else {
        return value;
    };
    let width = lens.width * aspect;
    // Reverse the near and far arguments for Horizon's reversed-Z depth.
    Mat4::orthographic_rh(
        -width,
        width,
        -lens.height,
        lens.height,
        lens.far,
        lens.near,
    )
}
