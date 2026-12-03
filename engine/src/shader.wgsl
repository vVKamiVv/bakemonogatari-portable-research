// Unlit: vertex colour x texture, optional alpha test and linear fog (material flags, docs/model-format.md).
struct Globals {
    view_proj: mat4x4<f32>,
    fog: vec4<f32>,        // start, end, enabled
    fog_color: vec4<f32>,
};
struct Draw {
    flags: vec4<u32>,      // alpha test, textured, fog, blended
};
@group(0) @binding(0) var<uniform> g: Globals;
@group(1) @binding(0) var tex: texture_2d<f32>;
@group(1) @binding(1) var samp: sampler;
@group(2) @binding(0) var<uniform> d: Draw;

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) col: vec4<f32>,
    @location(2) depth: f32,
};

@vertex
fn vs(@location(0) pos: vec3<f32>, @location(1) nrm: vec3<f32>, @location(2) uv: vec2<f32>, @location(3) col: vec4<f32>) -> VOut {
    var o: VOut;
    o.clip = g.view_proj * vec4<f32>(pos, 1.0);
    o.uv = uv;
    o.col = col;
    o.depth = o.clip.w;
    return o;
}

@fragment
fn fs(i: VOut) -> @location(0) vec4<f32> {
    let t = textureSample(tex, samp, i.uv);
    var c = i.col;
    if (d.flags.y != 0u) {
        c = c * t;
    }
    if (d.flags.x != 0u && c.a < 0.25) {
        discard;
    }
    if (d.flags.z != 0u && g.fog.z != 0.0) {
        let f = clamp((g.fog.y - i.depth) / (g.fog.y - g.fog.x), 0.0, 1.0);
        c = vec4<f32>(mix(g.fog_color.rgb, c.rgb, f), c.a);
    }
    // faces and bodies carry junk alpha: keep it only where the material blends
    return vec4<f32>(c.rgb, select(1.0, c.a, d.flags.w != 0u));
}
