// SPDX-License-Identifier: MPL-2.0
// Vertex colour x texture, optional alpha test and linear fog (material flags, docs/model-format.md).
// Lighting is done on the CPU (the vertex colour); the characters' shade map is the second pass here.
struct Globals {
    view_proj: mat4x4<f32>,
    fog: vec4<f32>,        // start, end, enabled
    fog_color: vec4<f32>,
    light: vec4<f32>,      // GE light 0 vector (towards the viewer), for the shade map
};
struct Draw {
    flags: vec4<u32>,      // alpha test, textured, fog, blended
    mode: vec4<u32>,       // shade map, sprite (position already in clip space)
    flash: vec4<f32>,      // sprites: GE fog colour and factor
    rect: vec4<f32>,       // the texture coordinates to stay inside (render.rs, inside)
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
    @location(3) nrm: vec3<f32>,
};

@vertex
fn vs(@location(0) pos: vec3<f32>, @location(1) nrm: vec3<f32>, @location(2) uv: vec2<f32>, @location(3) col: vec4<f32>) -> VOut {
    var o: VOut;
    o.clip = select(g.view_proj * vec4<f32>(pos, 1.0), vec4<f32>(pos, 1.0), d.mode.y != 0u);
    o.uv = uv;
    o.col = col;
    o.depth = o.clip.w;
    o.nrm = nrm;
    return o;
}

@fragment
fn fs(i: VOut) -> @location(0) vec4<f32> {
    if (d.mode.x != 0u) {
        // GE texture-map mode 2 with both U and V from light 0: u = v = (1 + n . L) / 2, texture clamped
        let t = clamp((1.0 + dot(normalize(i.nrm), g.light.xyz)) * 0.5, 0.0, 1.0);
        let s = textureSample(tex, samp, clamp(vec2<f32>(t, t), vec2<f32>(0.004), vec2<f32>(0.996)));
        return vec4<f32>(s.rgb, 1.0);
    }
    let t = textureSample(tex, samp, clamp(i.uv, d.rect.xy, d.rect.zw));
    var c = i.col;
    if (d.flags.y != 0u) {
        c = c * t;
    }
    // the GE's alpha test: passes above 0 (command 0xDBFF0006, set once at 0x158B68)
    if (d.flags.x != 0u && c.a < 1.0 / 255.0) {
        discard;
    }
    if (d.flags.z != 0u && g.fog.z != 0.0) {
        let f = clamp((g.fog.y - i.depth) / (g.fog.y - g.fog.x), 0.0, 1.0);
        c = vec4<f32>(mix(g.fog_color.rgb, c.rgb, f), c.a);
    }
    c = vec4<f32>(mix(c.rgb, d.flash.rgb, d.flash.a), c.a);
    // faces and bodies carry junk alpha: keep it only where the material blends
    return vec4<f32>(c.rgb, select(1.0, c.a, d.flags.w != 0u));
}
