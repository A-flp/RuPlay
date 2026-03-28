struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) tex_coords: vec2<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VertexOutput {
    let x = f32(i32(vertex_index) << 1u & 2i) * 2.0 - 1.0;
    let y = f32(i32(vertex_index) & 2i) * 2.0 - 1.0;
    
    var out: VertexOutput;
    out.position = vec4<f32>(x, y, 0.0, 1.0);
    out.tex_coords = vec2<f32>((x + 1.0) / 2.0, 1.0 - (y + 1.0) / 2.0);
    return out;
}

@group(0) @binding(0) var t_y: texture_2d<f32>;
@group(0) @binding(1) var s_y: sampler;
@group(0) @binding(2) var t_u: texture_2d<f32>;
@group(0) @binding(3) var s_u: sampler;
@group(0) @binding(4) var t_v: texture_2d<f32>;
@group(0) @binding(5) var s_v: sampler;

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let y = textureSample(t_y, s_y, in.tex_coords).r;
    let u = textureSample(t_u, s_u, in.tex_coords).r - 0.5;
    let v = textureSample(t_v, s_v, in.tex_coords).r - 0.5;
    
    // BT.601 conversion
    let r = y + 1.402 * v;
    let g = y - 0.3441 * u - 0.7141 * v;
    let b = y + 1.772 * u;
    
    return vec4<f32>(r, g, b, 1.0);
}
