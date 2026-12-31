// Sphere grid: textured shapes and flat models instanced, link lines. Colours: 128 = 1.0.
struct View {
    clip: mat4x4<f32>,               // grid -> clipping space
    screen: vec4<f32>,                // game width, height, grid scroll
    palette: array<vec4<f32>, 5>,    // visited links: edge, core, glow, accent; then the link being travelled (rank, part covered)
    traversed_v: array<vec4<u32>, 8>,  // one bit per link, for the displayed character
};
@group(0) @binding(0) var<uniform> view: View;
@group(1) @binding(0) var image: texture_2d<f32>;
@group(1) @binding(1) var filter_v: sampler;

struct Output {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) tint: vec4<f32>,
};

@vertex fn vertex_v(@location(0) p: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) c: vec4<f32>,
                  @location(3) place: vec2<f32>, @location(4) scale: f32, @location(5) t: vec4<f32>) -> Output {
    var s: Output;
    s.position = view.clip * vec4<f32>(p * scale + vec3<f32>(place, 0.0), 1.0);
    s.uv = uv;
    s.color = c;
    s.tint = t;
    return s;
}

@fragment fn fragment_image(s: Output) -> @location(0) vec4<f32> {
    let t = textureSample(image, filter_v, s.uv);
    let k = 255.0 / 128.0;
    let c = min(t.rgb * s.color.rgb * s.tint.rgb * k * k, vec3<f32>(1.0));
    let a = min(t.a * s.color.a * s.tint.a * k * k * k, 1.0);
    return vec4<f32>(c, a);
}

// ALPHA register 0x68: modulated texture added whole (FIX = 128).
@fragment fn fragment_grid(s: Output) -> @location(0) vec4<f32> {
    let t = textureSample(image, filter_v, s.uv);
    return vec4<f32>(min(t.rgb * s.tint.rgb * (255.0 / 128.0), vec3<f32>(1.0)), 1.0);
}

@fragment fn fragment_flat_area(s: Output) -> @location(0) vec4<f32> {
    let k = 255.0 / 128.0;
    return vec4<f32>(min(s.color.rgb * s.tint.rgb * k, vec3<f32>(1.0)), min(s.color.a * s.tint.a * k * k, 1.0));
}

@vertex fn link_vertex(@location(0) center: vec2<f32>, @location(1) normal_v: vec2<f32>, @location(2) offset: f32,
                       @location(3) link: u32, @location(4) rank: u32) -> Output {
    var s: Output;
    var p = view.clip * vec4<f32>(center, 0.0, 1.0);
    let traversed = (view.traversed_v[link / 128u][(link / 32u) % 4u] & (1u << (link % 32u))) != 0u;
    // The lines keep their width in game pixels whatever the zoom: 512 / w.
    let pixels = offset * 512.0 / p.w;
    p.x += normal_v.x * pixels * 2.0 / view.screen.x * p.w;
    p.y -= normal_v.y * pixels * 2.0 / view.screen.y * p.w;
    s.position = p;
    var c = vec3<f32>(9.0 / 255.0);
    if (rank < 2u) { c = vec3<f32>(19.0 / 255.0); } else if (rank < 4u) { c = vec3<f32>(24.0 / 255.0); }
    var strength = 1.0;
    if (traversed) {
        var i = 3u;
        if (rank < 2u) { i = 0u; } else if (rank < 4u) { i = 1u; } else if (rank < 6u) { i = 2u; }
        // First journey on this link: from its resting colour to the character's; the glow comes from nothing.
        var part = 1.0;
        if (f32(link) == view.palette[4].x) { part = view.palette[4].y; }
        if (i == 2u) { strength = part; c = view.palette[i].rgb; } else { c = mix(c, view.palette[i].rgb, part); }
    } else if (rank == 4u || rank == 5u) {
        s.position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    }
    // fragment_aplat doubles the colour and the alpha: they are given in "128 = 1" units.
    s.color = vec4<f32>(c * (128.0 / 255.0), 0.51 * strength);
    s.tint = vec4<f32>(1.0, 1.0, 1.0, 0.51);
    return s;
}

// Animated grid on the core of the links (ranks 0, 1 and 6): two layers sliding in opposite directions (AbmapDrawGridMarks).
@vertex fn vertex_glow_link(@location(0) center: vec2<f32>, @location(1) normal_v: vec2<f32>, @location(2) offset: f32,
                             @location(3) link: u32, @location(4) rank: u32, @builtin(instance_index) layer: u32) -> Output {
    var s: Output;
    var p = view.clip * vec4<f32>(center, 0.0, 1.0);
    let pixels = offset * 512.0 / p.w;
    p.x += normal_v.x * pixels * 2.0 / view.screen.x * p.w;
    p.y -= normal_v.y * pixels * 2.0 / view.screen.y * p.w;
    if (rank >= 2u && rank != 6u) { p = vec4<f32>(2.0, 2.0, 2.0, 1.0); }
    s.position = p;
    let a = view.screen.z;
    var start = vec2<f32>(a, a);
    if (layer == 1u) { start = vec2<f32>(1.0 - a, 1.5 - a); }
    // A 256-unit square covers two repetitions of the texture.
    s.uv = start + (center - vec2<f32>(-2560.0, -2336.0)) / 128.0;
    s.color = vec4<f32>(1.0);
    s.tint = vec4<f32>(64.0 / 255.0);
    return s;
}
