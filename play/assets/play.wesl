// gyroid.volume: gyroid -- Bevy Material2d volume
import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: vec4<f32>;

fn gyroid(s: vec3<f32>) -> f32 {
    let gx: f32 = (sin((6.0 * s.x)) * cos((6.0 * s.y)));
    let gy: f32 = (sin((6.0 * s.y)) * cos((6.0 * s.z)));
    let gz: f32 = (sin((6.0 * s.z)) * cos((6.0 * s.x)));
    let g: f32 = ((((gx + gy) + gz)) * ((1.0 / 3.0)));
    let r2: f32 = (((s.x * s.x) + (s.y * s.y)) + (s.z * s.z));
    let envelope: f32 = exp(((-0.45) * r2));
    let shell: f32 = exp((((-12.0) * g) * g));
    return (shell * envelope);
}

fn hsv(h: f32, s: f32, v: f32) -> vec3<f32> {
    let i: f32 = floor((h * 6.0));
    let f: f32 = ((h * 6.0) - i);
    let p: f32 = (v * ((1.0 - s)));
    let q: f32 = (v * ((1.0 - (f * s))));
    let u: f32 = (v * ((1.0 - (((1.0 - f)) * s))));
    let k: i32 = i32(i);
    if ((k == 0)) {
        return vec3<f32>(v, q, p);
    }
    if ((k == 1)) {
        return vec3<f32>(u, v, p);
    }
    if ((k == 2)) {
        return vec3<f32>(p, v, u);
    }
    if ((k == 3)) {
        return vec3<f32>(p, q, v);
    }
    if ((k == 4)) {
        return vec3<f32>(u, p, v);
    }
    return vec3<f32>(v, p, q);
}

fn march(uv: vec2<f32>, time: f32, yaw_offset: f32, pitch_offset: f32, zoom: f32) -> vec4<f32> {
    let aspect: f32 = 1.0;
    let yaw: f32 = 0.65 + 0.0 * time + yaw_offset;
    let pitch: f32 = clamp(0.32 + pitch_offset, -1.45, 1.45);
    let focus = vec3<f32>(0.0, 0.0, 0.0);
    let distance: f32 = 3.2 * clamp(zoom, 0.3, 4.0);
    let eye = focus + distance * vec3<f32>(cos(pitch) * sin(yaw), sin(pitch), cos(pitch) * cos(yaw));
    let forward = normalize(focus - eye);
    let right = normalize(cross(forward, vec3<f32>(0.0, 1.0, 0.0)));
    let up = cross(right, forward);
    let ndc = vec2<f32>(uv.x * 2.0 - 1.0, uv.y * 2.0 - 1.0);
    let half = tan(0.5 * 0.95);
    let rd = normalize(forward + half * (ndc.x * aspect * right + ndc.y * up));
    let low = vec3<f32>(-1.25, -1.25, -1.25);
    let high = vec3<f32>(1.25, 1.25, 1.25);
    let inv = 1.0 / rd;
    let t0 = (low - eye) * inv;
    let t1 = (high - eye) * inv;
    let t_near = max(max(min(t0.x, t1.x), min(t0.y, t1.y)), min(t0.z, t1.z));
    let t_far = min(min(max(t0.x, t1.x), max(t0.y, t1.y)), max(t0.z, t1.z));
    let start = max(t_near, 0.0);
    let background = mix(vec3<f32>(0.005, 0.008, 0.02), vec3<f32>(0.02, 0.015, 0.05), uv.y);
    if (t_far <= start) { return vec4<f32>(background, 1.0); }
    let dt = (t_far - start) / 160.0;
    var t = start + 0.5 * dt;
    var acc = vec3<f32>(0.0);
    var trans = 1.0;
    for (var i: i32 = 0; i < 160; i = i + 1) {
        let point = eye + rd * t;
        let v = gyroid(point);
        let raw = clamp((v - 0.0) / 1.0, 0.0, 1.0);
        let q = smoothstep(0.35, 0.85, raw);
        let density = q * q * 3.0 * dt;
        let alpha = 1.0 - exp(-density);
        let azimuth = atan2(point.z, point.x) * 0.15915494 + 0.5;
        let hue = fract(azimuth + 0.15 + 0.35 * q + 0.02 * time);
        let rgb = hsv(hue, 0.85, 0.35 + 0.65 * q);
        acc = acc + trans * alpha * rgb;
        trans = trans * (1.0 - alpha);
        t = t + dt;
        if (trans < 0.01) { break; }
    }
    return vec4<f32>(acc + trans * background, 1.0);
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    return march(mesh.uv, params.x, params.y, params.z, params.w);
}
