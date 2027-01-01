// Summary of a shadow map: the greatest depth (nearest to the light) of 8x8 texels, then of the squares around.
// Written as a depth: every graphics chip can draw into one, and read it back with the "nearest" sampler.
@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var nearest: sampler;

@vertex fn full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}
fn greatest(first: vec2<i32>, count: i32) -> f32 {
    let size = vec2<i32>(textureDimensions(source));
    var d = 0.0;
    for (var j = 0; j < count; j++) {
        for (var i = 0; i < count; i++) {
            let q = clamp(first + vec2<i32>(i, j), vec2<i32>(0), size - 1);
            d = max(d, textureSampleLevel(source, nearest, (vec2<f32>(q) + 0.5) / vec2<f32>(size), 0.0).r);
        }
    }
    return d;
}
// The same, four texels per read (absent from OpenGL ES 3.0).
@fragment fn squares_gather(@builtin(position) p: vec4<f32>) -> @builtin(frag_depth) f32 {
    let size = vec2<f32>(textureDimensions(source));
    let first = floor(p.xy) * 8.0 + 1.0;
    var d = vec4<f32>(0.0);
    for (var i = 0; i < 16; i++) { d = max(d, textureGather(0, source, nearest, (first + vec2<f32>(f32(i & 3), f32(i >> 2)) * 2.0) / size)); }
    return max(max(d.x, d.y), max(d.z, d.w));
}
@fragment fn squares(@builtin(position) p: vec4<f32>) -> @builtin(frag_depth) f32 { return greatest(vec2<i32>(p.xy) * 8, 8); }
// A blur of 13 texels reaches two squares away; the light version, one.
@fragment fn around(@builtin(position) p: vec4<f32>) -> @builtin(frag_depth) f32 { return greatest(vec2<i32>(p.xy) - 2, 5); }
@fragment fn around_light(@builtin(position) p: vec4<f32>) -> @builtin(frag_depth) f32 { return greatest(vec2<i32>(p.xy) - 1, 3); }
