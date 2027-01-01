// Hyperspace: the synthwave grid world. A sunset and a perspective grid that
// scrolls toward the viewer; time comes from Bevy's globals so the material
// is static. params.x scales time (1.0 = live).
import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
import bevy_sprite_render::mesh2d::view_bindings::globals;
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: vec4<f32>;

fn hash21(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let uv = mesh.uv;
    let t = globals.time * params.x;
    let horizon = 0.52;
    let x = uv.x - 0.5;

    // Sky: deep navy to violet, a hot magenta band at the horizon.
    let top = vec3<f32>(0.012, 0.008, 0.060);
    let mid = vec3<f32>(0.16, 0.025, 0.28);
    let low = vec3<f32>(0.76, 0.12, 0.44);
    var col: vec3<f32> = mix(top, mid, smoothstep(0.0, horizon, uv.y));
    col = mix(col, low, smoothstep(horizon - 0.30, horizon, uv.y));

    // Stars in the upper sky.
    let cell = floor(vec2<f32>(uv.x * 96.0, uv.y * 64.0));
    let h = hash21(cell);
    let tw = 0.55 + 0.45 * sin(t * 1.7 + h * 40.0);
    if (h > 0.986 && uv.y < horizon - 0.02) {
        col = col + vec3<f32>(0.9, 0.95, 1.0) * (h - 0.986) * 42.0 * tw;
    }

    // The striped sun.
    let sun_centre = vec2<f32>(0.5, horizon - 0.105);
    let d = length((uv - sun_centre) * vec2<f32>(1.0, 1.25));
    let sun = 1.0 - smoothstep(0.13, 0.155, d);
    let band = step(0.42, fract((horizon - uv.y) * 27.0 - t * 0.06));
    let sun_col = mix(vec3<f32>(1.0, 0.84, 0.36), vec3<f32>(1.0, 0.24, 0.48), smoothstep(0.0, 0.17, horizon - uv.y));
    col = mix(col, sun_col * (0.62 + 0.38 * band), sun * 0.96);
    col = col + vec3<f32>(1.0, 0.26, 0.44) * 0.34 * exp(-d * d * 26.0);

    // The ground: a perspective neon grid rolling toward the viewer.
    if (uv.y > horizon) {
        let depth = uv.y - horizon + 0.004;
        let z = 0.12 / depth;
        let sx = x * z * 2.1;
        let sz = z * 1.5 + t * 1.3;
        let gx = min(fract(sx), 1.0 - fract(sx));
        let gz = min(fract(sz), 1.0 - fract(sz));
        let line_x = 1.0 - smoothstep(0.0, 0.09, gx);
        let line_z = 1.0 - smoothstep(0.0, 0.09, gz);
        let grid = max(line_x, line_z);
        let fade = smoothstep(0.0, 0.09, depth);
        let ground = vec3<f32>(0.025, 0.010, 0.070) + vec3<f32>(0.07, 0.015, 0.13) * (1.0 - depth * 1.2);
        let neon = mix(vec3<f32>(0.12, 0.86, 0.98), vec3<f32>(1.0, 0.24, 0.74), 0.5 + 0.5 * sin(uv.x * 18.0 + t * 0.7));
        col = mix(ground, neon * 1.35, grid * fade * 0.95);
        col = col + vec3<f32>(1.0, 0.30, 0.62) * 0.5 * exp(-abs(uv.y - horizon) * 80.0);
    }

    // Vignette and a subtle scanline.
    let vig = 1.0 - 0.42 * smoothstep(0.45, 1.1, length((uv - 0.5) * vec2<f32>(1.2, 1.0)));
    col = col * vig;
    col = col * (0.965 + 0.035 * sin(uv.y * 1400.0));
    return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
