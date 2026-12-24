pub const TILE_SHADER: &str = r#"
struct InstanceIn {
    @location(0) pos: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) border: vec4<f32>,
    @location(4) tile_meta: vec4<f32>,
    @location(5) px_norm: vec2<f32>,
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) border: vec4<f32>,
    @location(3) tile_meta: vec4<f32>,
    @location(4) px_norm: vec2<f32>,
    @location(5) size: vec2<f32>,
    @location(6) aspect: f32,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32, inst: InstanceIn) -> VertexOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0)
    );
    let c = corners[vi];
    let p = inst.pos + c * inst.size;
    var out: VertexOut;
    out.clip = vec4<f32>(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
    out.uv = c;
    out.color = inst.color;
    out.border = inst.border;
    out.tile_meta = inst.tile_meta;
    out.px_norm = inst.px_norm;
    out.size = inst.size;
    out.aspect = max(inst.size.x, 0.0001) / max(inst.size.y, 0.0001);
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let dir_flag = in.tile_meta.z;
    let diag = fract((in.uv.x * in.aspect + in.uv.y) * 22.0);
    let hatch = step(0.90, diag) * dir_flag;
    var col = mix(in.color.rgb, vec3<f32>(0.090, 0.098, 0.125), hatch * 0.65);
    let ex = min(in.uv.x, 1.0 - in.uv.x) * in.size.x;
    let ey = min(in.uv.y, 1.0 - in.uv.y) * in.size.y;
    let bx = 1.0 - step(in.px_norm.x, ex);
    let by = 1.0 - step(in.px_norm.y, ey);
    let border = max(bx, by);
    col = mix(col, in.border.rgb, border);
    let base_a = clamp(in.color.a, 0.0, 1.0);
    let alpha = mix(base_a, in.border.a, border);
    return vec4<f32>(col, alpha);
}
"#;

pub const GLYPH_SHADER: &str = r#"
@group(0) @binding(0) var glyph_tex: texture_2d<f32>;
@group(0) @binding(1) var glyph_sampler: sampler;

struct GlyphIn {
    @location(0) world_pos: vec2<f32>,
    @location(1) world_size: vec2<f32>,
    @location(2) uv_min: vec2<f32>,
    @location(3) uv_max: vec2<f32>,
    @location(4) color: vec4<f32>,
};

struct GlyphOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32, inst: GlyphIn) -> GlyphOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0)
    );
    let c = corners[vi];
    let p = inst.world_pos + c * inst.world_size;
    var out: GlyphOut;
    out.clip = vec4<f32>(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
    out.uv = mix(inst.uv_min, inst.uv_max, c);
    out.color = inst.color;
    return out;
}

@fragment
fn fs_main(in: GlyphOut) -> @location(0) vec4<f32> {
    let coverage = textureSample(glyph_tex, glyph_sampler, in.uv).r;
    return vec4<f32>(in.color.rgb, in.color.a * coverage);
}
"#;
