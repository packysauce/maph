// The SDF skin: one shape from the distance atlas, drawn as fill + rim + halo.
//
// The material's vertex stage is Bevy's default UI-material vertex (`ui_material.wesl`),
// which fills this exact `UiVertexOutput`; this module only adds the fragment stage.
// Bind group 1 is the material's (bind group 0 is the view/globals).

struct UiVertexOutput {
    @location(0) uv: vec2<f32>,
    @location(1) border_widths: vec4<f32>,
    @location(2) border_radius_x: vec4<f32>,
    @location(3) border_radius_y: vec4<f32>,
    @location(4) @interpolate(flat) size: vec2<f32>,
    @builtin(position) position: vec4<f32>,
};

struct SkinParams {
    rect: vec4<f32>,
    fill: vec4<f32>,
    rim: vec4<f32>,
    glow: vec4<f32>,
    shape: vec4<f32>,
    state: vec4<f32>,
};

@group(1) @binding(0) var<uniform> params: SkinParams;
@group(1) @binding(1) var atlas: texture_2d<f32>;
@group(1) @binding(2) var atlas_sampler: sampler;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    // The atlas cell: the node's 0..1 maps onto the shape's cell rect.
    let auv = mix(params.rect.xy, params.rect.zw, in.uv);
    let r = textureSample(atlas, atlas_sampler, auv).r;
    // The decoded signed distance, in atlas texels: negative inside.
    let spread = params.shape.w;
    let sd = (r * 2.0 - 1.0) * spread;

    let rim_w = max(params.shape.x, 0.0001);
    let rim_inset = params.shape.y;
    let glow_r = max(params.shape.z, 0.0001);
    let heat = params.state.x;
    let time = params.state.y;

    // Anti-aliasing from the screen-space derivative of the sampled distance:
    // one pixel wide at any zoom, in the same texel units as `sd`.
    let aa = max(fwidth(sd), 0.03);
    let inside = 1.0 - smoothstep(-aa, aa, sd);

    // The rim: a band `rim_w` wide whose centre sits `rim_inset + rim_w/2`
    // inside the outline. A slow wave runs along the node's own x and heats
    // with hover; the wave fades to a flat rim when `heat` is up.
    let d_rim = sd + rim_inset + rim_w * 0.5;
    let band = 1.0 - smoothstep(rim_w * 0.5 - aa, rim_w * 0.5 + aa, abs(d_rim));
    let wave = 0.72 + 0.28 * sin(in.uv.x * 9.0 - time * 2.4);
    let rim_a = clamp(
        params.rim.a * band * inside * mix(wave, 1.0, clamp(heat, 0.0, 1.0)) * (1.0 + 0.5 * heat),
        0.0,
        1.0,
    );

    // The fill: a touch of vertical sheen (brighter toward the top) so big
    // cards read as glass; hover lifts its opacity a little.
    let sheen = 1.0 + 0.22 * (1.0 - in.uv.y);
    let fill_a = clamp(params.fill.a * inside * (1.0 + 0.3 * heat), 0.0, 1.0);

    // The halo, outside the outline only, faded to zero at the atlas clamp so
    // adjacent cells cannot bleed.
    let halo = exp(-max(sd, 0.0) / glow_r) * (1.0 - smoothstep(spread - 1.5, spread, sd));
    let glow_a = clamp(params.glow.a * halo * (0.5 + 0.9 * heat), 0.0, 1.0);

    // Composite back to front: halo, fill, rim (straight-alpha, over).
    var color = params.glow.rgb * glow_a;
    var alpha = glow_a;
    color = params.fill.rgb * sheen * fill_a + color * (1.0 - fill_a);
    alpha = fill_a + alpha * (1.0 - fill_a);
    color = params.rim.rgb * rim_a + color * (1.0 - rim_a);
    alpha = rim_a + alpha * (1.0 - rim_a);

    if alpha < 0.002 {
        discard;
    }
    return vec4<f32>(color / max(alpha, 0.0001), alpha);
}
