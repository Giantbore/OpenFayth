// Full-screen post-processing: scene (internal texture) -> final target, in one pass.
// Game formulas: GS fade ((A-B)*C>>7)+D,
// cross-fade (photo*FIX + new*(128-FIX))>>7 (applique_enchaine),
// deformation (shifted image - image)*alpha + image (applique_deforme).
// Game codes: 128 = 1.0 (alpha and GS FIX divided by 128 below).

struct Parameters {
    rect: vec4<f32>,                     // rectangle of the scene in the target, uv 0..1 (y downwards)
    scene_size: vec2<f32>,             // pixels of the scene texture
    target_size: vec2<f32>,             // pixels of the final target (reserved for the callers)
    strips: vec2<f32>,                   // top, bottom: fraction of the height of the scene
    blur: vec2<f32>,                     // weight of the previous image, active (1 + share of the one before it)
    fades_color: array<vec4<f32>, 4>, // rgb = byte/255, a = alpha of the quad (code/128)
    fades_a: array<vec4<f32>, 4>,       // fix (code/128), A, B, C (0 = alpha, 2 = fix)
    fades_b: array<vec4<f32>, 4>,       // D, active (1 if the fade applies); [0].z: 1 = displayed target (output alpha forced to 1)
    chain_on: vec4<f32>,                 // x: weight FIX/128, y: active, z: deformation source (0 = scene, 1 = photo), w: 1 = target flipped (OpenGL screen)
    plans: vec4<f32>,                    // z of the two focus planes (0..1)
};

@group(0) @binding(0) var<uniform> p: Parameters;
@group(1) @binding(0) var scene: texture_2d<f32>;
@group(1) @binding(1) var photo: texture_2d<f32>;
@group(1) @binding(2) var filter_v: sampler;
@group(1) @binding(3) var previous: texture_2d<f32>;
@group(1) @binding(4) var older: texture_2d<f32>;

struct Output {
    @builtin(position) position: vec4<f32>,
    @location(0) uv_scene: vec2<f32>,
};

// Quad (strip of 4 vertices) laid on `rect`: around it, clearing the pass to black is enough.
@vertex fn frame_vertex(@builtin(vertex_index) i: u32) -> Output {
    let corner = vec2<f32>(f32(i & 1u), f32(i >> 1u));
    let c = p.rect.xy + corner * p.rect.zw;
    let y = mix(c.y, 1.0 - c.y, p.chain_on.w);
    var s: Output;
    s.position = vec4<f32>(c.x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
    s.uv_scene = corner;
    return s;
}

// On screen, a compositor may take the alpha into account (transparent window): opaque. Internal target: alpha kept.
fn alpha_output(a: f32) -> f32 { return max(a, p.fades_b[0].z); }

// Without any effect (presentation on screen): a single read per pixel.
@fragment fn fragment_copy(s: Output) -> @location(0) vec4<f32> {
    let c = textureSampleLevel(scene, filter_v, s.uv_scene, 0.0);
    return vec4<f32>(c.rgb, alpha_output(c.a));
}

// Smooth edges (FXAA): along an edge, blended with the neighbours in its direction. Flat areas do not change.
fn read(uv: vec2<f32>) -> vec3<f32> { return textureSampleLevel(scene, filter_v, uv, 0.0).rgb; }
fn brightness(c: vec3<f32>) -> f32 { return dot(c, vec3<f32>(0.299, 0.587, 0.114)); }
@fragment fn fragment_smooth(s: Output) -> @location(0) vec4<f32> {
    let step_v = 1.0 / p.scene_size;
    let here = textureSampleLevel(scene, filter_v, s.uv_scene, 0.0);
    let m = brightness(here.rgb);
    let hg = brightness(read(s.uv_scene + step_v * vec2<f32>(-1.0, -1.0)));
    let hd = brightness(read(s.uv_scene + step_v * vec2<f32>(1.0, -1.0)));
    let bg = brightness(read(s.uv_scene + step_v * vec2<f32>(-1.0, 1.0)));
    let bd = brightness(read(s.uv_scene + step_v * vec2<f32>(1.0, 1.0)));
    let bottom = min(m, min(min(hg, hd), min(bg, bd)));
    let top = max(m, max(max(hg, hd), max(bg, bd)));
    if (top - bottom < max(0.04, top * 0.125)) { return vec4<f32>(here.rgb, alpha_output(here.a)); }
    var direction = vec2<f32>((bg + bd) - (hg + hd), (hg + bg) - (hd + bd));
    let guard = max((hg + hd + bg + bd) * 0.03125, 0.0078125);
    direction = clamp(direction / (min(abs(direction.x), abs(direction.y)) + guard), vec2<f32>(-8.0), vec2<f32>(8.0)) * step_v;
    let pres = 0.5 * (read(s.uv_scene - direction / 6.0) + read(s.uv_scene + direction / 6.0));
    let far = 0.5 * pres + 0.25 * (read(s.uv_scene - direction * 0.5) + read(s.uv_scene + direction * 0.5));
    let l = brightness(far);
    if (l < bottom || l > top) { return vec4<f32>(pres, alpha_output(here.a)); }
    return vec4<f32>(far, alpha_output(here.a));
}

// GS choice: 0 = Cs (colour of the fade), 1 = Cd (destination), 2 = 0.
fn choose(code: f32, cs: vec3<f32>, cd: vec3<f32>) -> vec3<f32> {
    if (code < 0.5) { return cs; }
    if (code < 1.5) { return cd; }
    return vec3<f32>(0.0);
}

fn apply_fade(color: vec4<f32>, ra: vec4<f32>, rb: vec4<f32>, cd: vec3<f32>) -> vec3<f32> {
    var c = ra.x;
    if (ra.w < 0.5) { c = color.a; }
    let a = choose(ra.y, color.rgb, cd);
    let b = choose(ra.z, color.rgb, cd);
    let d = choose(rb.x, color.rgb, cd);
    return clamp((a - b) * c + d, vec3<f32>(0.0), vec3<f32>(1.0));
}

// Upscaling FSR 1 (EASU, AMD FidelityFX, MIT licence): 12 neighbours, stretched along the edge found.
fn easu_analyse(d: ptr<function, vec2<f32>>, l: ptr<function, f32>, w: f32, a: f32, b: f32, c: f32, e: f32, f: f32) {
    let g = vec2<f32>(e - b, f - a);
    let m = max(vec2<f32>(max(abs(e - c), abs(c - b)), max(abs(f - c), abs(c - a))), vec2<f32>(1e-5));
    let n = clamp(abs(g) / m, vec2<f32>(0.0), vec2<f32>(1.0));
    *d += g * w;
    *l += dot(n, n) * w;
}
fn easu(uv: vec2<f32>) -> vec4<f32> {
    let place = uv * p.scene_size - 0.5;
    let base = floor(place);
    let q = place - base;
    let end = vec2<i32>(p.scene_size) - 1;
    var gap_v = array<vec2<i32>, 12>(vec2<i32>(0, -1), vec2<i32>(1, -1), vec2<i32>(-1, 0), vec2<i32>(0, 0), vec2<i32>(1, 0), vec2<i32>(2, 0),
        vec2<i32>(-1, 1), vec2<i32>(0, 1), vec2<i32>(1, 1), vec2<i32>(2, 1), vec2<i32>(0, 2), vec2<i32>(1, 2));
    var c: array<vec3<f32>, 12>;
    var l: array<f32, 12>;
    for (var i = 0; i < 12; i++) {
        c[i] = textureLoad(scene, clamp(vec2<i32>(base) + gap_v[i], vec2<i32>(0), end), 0).rgb;
        l[i] = dot(c[i], vec3<f32>(0.5, 1.0, 0.5));
    }
    var dir = vec2<f32>(0.0);
    var force = 0.0;
    easu_analyse(&dir, &force, (1.0 - q.x) * (1.0 - q.y), l[0], l[2], l[3], l[4], l[7]);
    easu_analyse(&dir, &force, q.x * (1.0 - q.y), l[1], l[3], l[4], l[5], l[8]);
    easu_analyse(&dir, &force, (1.0 - q.x) * q.y, l[3], l[6], l[7], l[8], l[10]);
    easu_analyse(&dir, &force, q.x * q.y, l[4], l[7], l[8], l[9], l[11]);
    let norm = dot(dir, dir);
    if (norm < 1.0 / 32768.0) { dir = vec2<f32>(1.0, 0.0); } else { dir = dir / sqrt(norm); }
    force = force * 0.5;
    force = force * force;
    let stretch = 1.0 / max(abs(dir.x), abs(dir.y));
    let scale = vec2<f32>(1.0 + (stretch - 1.0) * force, 1.0 - 0.5 * force);
    let lobe = 0.5 - 0.29 * force;
    var sum_v = vec3<f32>(0.0);
    var weight = 0.0;
    for (var i = 0; i < 12; i++) {
        let o = vec2<f32>(gap_v[i]) - q;
        let v = vec2<f32>(dot(o, dir), dot(o, vec2<f32>(-dir.y, dir.x))) * scale;
        let d = min(dot(v, v), 1.0 / lobe);
        let b = 0.4 * d - 1.0;
        let a = lobe * d - 1.0;
        let w = (1.5625 * b * b - 0.5625) * a * a;
        sum_v += c[i] * w;
        weight += w;
    }
    let bottom = min(min(c[3], c[4]), min(c[7], c[8]));
    let top = max(max(c[3], c[4]), max(c[7], c[8]));
    return vec4<f32>(clamp(sum_v / weight, bottom, top), textureSampleLevel(scene, filter_v, uv, 0.0).a);
}
@fragment fn fragment_enlarged(s: Output) -> @location(0) vec4<f32> {
    let c = easu(s.uv_scene);
    return vec4<f32>(c.rgb, alpha_output(c.a));
}
// Sharpening FSR 1 (RCAS): reinforces details without exceeding the neighbouring colours.
@fragment fn fragment_sharpness(s: Output) -> @location(0) vec4<f32> {
    let end = vec2<i32>(p.scene_size) - 1;
    let i = clamp(vec2<i32>(s.uv_scene * p.scene_size), vec2<i32>(0), end);
    let e = textureLoad(scene, i, 0);
    let b = textureLoad(scene, max(i - vec2<i32>(0, 1), vec2<i32>(0)), 0).rgb;
    let d = textureLoad(scene, max(i - vec2<i32>(1, 0), vec2<i32>(0)), 0).rgb;
    let f = textureLoad(scene, min(i + vec2<i32>(1, 0), end), 0).rgb;
    let h = textureLoad(scene, min(i + vec2<i32>(0, 1), end), 0).rgb;
    let bottom = min(min(b, d), min(f, h));
    let top = max(max(b, d), max(f, h));
    let creux = min(bottom, e.rgb) / max(4.0 * top, vec3<f32>(1e-5));
    let cretes = (1.0 - max(top, e.rgb)) / min(4.0 * bottom - 4.0, vec3<f32>(-1e-5));
    let l = max(-creux, cretes);
    let lobe = clamp(max(l.r, max(l.g, l.b)), -0.1875, 0.0) * 0.8;
    return vec4<f32>((lobe * (b + d + f + h) + e.rgb) / (4.0 * lobe + 1.0), alpha_output(e.a));
}

@fragment fn fragment_full(s: Output) -> @location(0) vec4<f32> { return full(s, false); }
@fragment fn fragment_full_enlarged(s: Output) -> @location(0) vec4<f32> { return full(s, true); }
fn full(s: Output, fsr: bool) -> vec4<f32> {
    let uv_scene = s.uv_scene;
    if (uv_scene.y < p.strips.x || uv_scene.y > 1.0 - p.strips.y) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    // Textures without mipmap; explicit level 0: reading allowed (and skipped) under a condition.
    var c: vec4<f32>;
    if (fsr) { c = easu(uv_scene); } else { c = textureSampleLevel(scene, filter_v, uv_scene, 0.0); }
    if (p.chain_on.y > 0.5) {
        let ph = textureSampleLevel(photo, filter_v, uv_scene, 0.0);
        c = vec4<f32>(mix(c.rgb, ph.rgb, clamp(p.chain_on.x, 0.0, 1.0)), c.a);
    }
    // Game blur: same pixel of the previous image, (Cs - Cd)*FIX + Cd.
    if (p.blur.y > 0.5) {
        var before = textureSampleLevel(previous, filter_v, uv_scene, 0.0);
        if (p.blur.y > 1.0) { before = mix(before, textureSampleLevel(older, filter_v, uv_scene, 0.0), p.blur.y - 1.0); }
        c = vec4<f32>(clamp(mix(c.rgb, before.rgb, p.blur.x), vec3<f32>(0.0), vec3<f32>(1.0)), c.a);
    }
    // The destination alpha is kept.
    if (p.fades_b[0].y > 0.5) { c = vec4<f32>(apply_fade(p.fades_color[0], p.fades_a[0], p.fades_b[0], c.rgb), c.a); }
    if (p.fades_b[1].y > 0.5) { c = vec4<f32>(apply_fade(p.fades_color[1], p.fades_a[1], p.fades_b[1], c.rgb), c.a); }
    if (p.fades_b[2].y > 0.5) { c = vec4<f32>(apply_fade(p.fades_color[2], p.fades_a[2], p.fades_b[2], c.rgb), c.a); }
    if (p.fades_b[3].y > 0.5) { c = vec4<f32>(apply_fade(p.fades_color[3], p.fades_a[3], p.fades_b[3], c.rgb), c.a); }
    return vec4<f32>(c.rgb, alpha_output(c.a));
}

// --- Screen deformation (title screen): same textures, drawn in the SAME pass,
// after the full screen. Vertex: xy = screen position in pixels of the scene, uv = texel
// (pixels) to sample, alpha = weight (code/128 capped, see retire_enchaine dl.rs).
struct DistortVertex {
    @location(0) xy: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) alpha: f32,
};

struct DistortOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) alpha: f32,
};

@vertex fn distort_vertex(v: DistortVertex) -> DistortOutput {
    var s: DistortOutput;
    let uv_scene = v.xy / p.scene_size;
    let uv_target = p.rect.xy + uv_scene * p.rect.zw;
    s.position = vec4<f32>(uv_target.x * 2.0 - 1.0, (1.0 - uv_target.y) * 2.0 - 1.0, 0.0, 1.0);
    s.uv = v.uv / p.scene_size;
    s.alpha = v.alpha;
    return s;
}

@fragment fn fragment_distort(s: DistortOutput) -> @location(0) vec4<f32> {
    let from_scene = textureSample(scene, filter_v, s.uv);
    let from_photo = textureSample(photo, filter_v, s.uv);
    let src = mix(from_scene.rgb, from_photo.rgb, step(0.5, p.chain_on.z));
    // Hardware blend SrcAlpha / OneMinusSrcAlpha: src*alpha + dst*(1-alpha), as applique_deforme.
    return vec4<f32>(src, clamp(s.alpha, 0.0, 1.0));
}

// --- Focus (Sg_DrawFilterQuad): full-screen triangle at the depth of the plane;
// the pass's z >= test only keeps the farther pixels.
@vertex fn plan_vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    var corners = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
    var z = p.plans.x;
    if (i >= 3u) { z = p.plans.y; }
    return vec4<f32>(corners[i % 3u], z, 1.0);
}

@fragment fn fragment_plan(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let screen = vec2<f32>(select(512.0, 684.0, p.scene_size.x > 1.5 * p.scene_size.y), 416.0); // wider in 16:9
    let game = position.xy * screen / p.scene_size; // game pixels
    // The game rereads the image with a 2-pixel offset (UV (2,2) on XY (0,0)): softened on a television, but doubled
    // diagonally as soon as the image is enlarged. Same weight and same extent, but centred: the distance is blurred, not doubled.
    if (p.scene_size.x < 1.5 * screen.x) {
        return vec4<f32>(textureSampleLevel(scene, filter_v, (game + 0.5) / screen, 0.0).rgb, 0.5);
    }
    var c = textureSampleLevel(scene, filter_v, game / screen, 0.0).rgb * 0.2;
    for (var i = 0u; i < 8u; i++) {
        let angle = f32(i) * 0.78539816;
        let radius = select(1.5, 0.8, (i & 1u) == 0u);
        c += textureSampleLevel(scene, filter_v, (game + radius * vec2<f32>(cos(angle), sin(angle))) / screen, 0.0).rgb * 0.1;
    }
    return vec4<f32>(c, 0.5); // FIX = 64/128
}
