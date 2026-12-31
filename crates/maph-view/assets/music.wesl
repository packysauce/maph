// The music bench's ground: a slow 12-fold aurora well, lit by the beat.
// params = (beats per second, playing, unused, unused); time is the global
// clock, so the material only changes when the tempo or play state does.
import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
import bevy_sprite_render::mesh2d::view_bindings::globals;
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: vec4<f32>;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let uv = mesh.uv;
    let p = uv * 2.0 - 1.0;
    let r = length(p);
    let t = globals.time;
    let beat = params.y * exp(-4.5 * fract(t * params.x));
    let ang = atan2(p.y, p.x);

    // Twelve spokes, one per pitch class, breathing slowly.
    let fold = 0.5 + 0.5 * cos(12.0 * ang + 0.35 * t);
    let spoke = fold * fold * fold * fold * fold * fold;
    let rings = 0.5 + 0.5 * cos(r * 18.0 - 1.15 * t + 2.0 * fold);
    let glow = exp(-3.0 * r * r);

    let base = mix(vec3<f32>(0.010, 0.008, 0.028), vec3<f32>(0.040, 0.028, 0.115), glow);
    let violet = vec3<f32>(0.36, 0.10, 0.54);
    let teal = vec3<f32>(0.06, 0.42, 0.50);
    let gold = vec3<f32>(0.88, 0.42, 0.18);

    var col: vec3<f32> = base;
    col = col + violet * (0.10 + 0.20 * beat) * spoke * (0.30 + 0.70 * glow);
    col = col + teal * 0.045 * rings * (1.0 - 0.55 * r);
    col = col + gold * 0.04 * beat * exp(-9.0 * r * r);
    col = col * (1.0 - 0.58 * smoothstep(0.35, 1.25, r));
    return vec4<f32>(col, 1.0);
}
