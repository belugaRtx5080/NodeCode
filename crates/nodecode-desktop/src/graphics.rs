use glow::HasContext;

pub fn detect_gpu(gl: Option<&std::sync::Arc<glow::Context>>) -> String {
    match gl {
        Some(ctx) => unsafe {
            let vendor = ctx.get_parameter_string(glow::VENDOR);
            let renderer = ctx.get_parameter_string(glow::RENDERER);
            let vendor_clean = vendor.trim();
            let renderer_clean = renderer.trim();
            let vendor_text = if vendor_clean.is_empty() {
                "Unknown vendor"
            } else {
                vendor_clean
            };
            let renderer_text = if renderer_clean.is_empty() {
                "Unknown renderer"
            } else {
                renderer_clean
            };
            format!("OpenGL | {} | {}", vendor_text, renderer_text)
        },
        None => "OpenGL | context unavailable".to_string(),
    }
}
