// zeta.domain: zeta -- Bevy Material2d
import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: vec4<f32>;

fn cexp(z: vec2<f32>) -> vec2<f32> {
    let e: f32 = exp(z.x);
    return vec2<f32>((e * cos(z.y)), (e * sin(z.y)));
}

fn cmul(a: vec2<f32>, b: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(((a.x * b.x) - (a.y * b.y)), ((a.x * b.y) + (a.y * b.x)));
}

fn cdiv(a: vec2<f32>, b: vec2<f32>) -> vec2<f32> {
    let d: f32 = dot(b, b);
    return vec2<f32>(((((a.x * b.x) + (a.y * b.y))) / d), ((((a.y * b.x) - (a.x * b.y))) / d));
}

const SERIES_TERMS: f32 = 48.0;
const SERIES_SLOPE: f32 = 3.0;
const SERIES_TERM_LIMIT: f32 = 200.0;
const SERIES_TERM_CEILING: i32 = 200;
fn zeta_series(s: vec2<f32>) -> vec2<f32> {
    let terms: i32 = i32(clamp((SERIES_TERMS + (SERIES_SLOPE * abs(s.y))), SERIES_TERMS, SERIES_TERM_LIMIT));
    var sum: vec2<f32> = vec2<f32>(0.0, 0.0);
    for (var n: i32 = 1; n < SERIES_TERM_CEILING; n = n + 1) {
        if ((n >= terms)) {
            break;
        }
        let ln: f32 = log(f32(n));
        let mag: f32 = exp(((-s.x) * ln));
        sum = (sum + (mag * vec2<f32>(cos(((-s.y) * ln)), sin(((-s.y) * ln)))));
    }
    let nf: f32 = f32(terms);
    let nms: vec2<f32> = cexp(cmul(vec2<f32>((-log(nf)), 0.0), s));
    let n1ms: vec2<f32> = (nms * nf);
    let t1: vec2<f32> = cdiv(n1ms, vec2<f32>((s.x - 1.0), s.y));
    let t2: vec2<f32> = (0.5 * nms);
    let nms1: vec2<f32> = (nms / nf);
    let t3: vec2<f32> = cmul((s * ((1.0 / 12.0))), nms1);
    let p: vec2<f32> = cmul(cmul(s, vec2<f32>((s.x + 1.0), s.y)), vec2<f32>((s.x + 2.0), s.y));
    let t4: vec2<f32> = cmul(vec2<f32>(((-p.x) / 720.0), ((-p.y) / 720.0)), (nms1 / ((nf * nf))));
    let q: vec2<f32> = cmul(p, cmul(vec2<f32>((s.x + 3.0), s.y), vec2<f32>((s.x + 4.0), s.y)));
    let t5: vec2<f32> = cmul(vec2<f32>((q.x / 30240.0), (q.y / 30240.0)), (nms1 / ((((nf * nf) * nf) * nf))));
    return (((((sum + t1) + t2) + t3) + t4) + t5);
}

fn cpowr(base: f32, z: vec2<f32>) -> vec2<f32> {
    return cexp(cmul(vec2<f32>(log(base), 0.0), z));
}

fn csin(z: vec2<f32>) -> vec2<f32> {
    let eb: f32 = exp(z.y);
    let ch: f32 = (0.5 * ((eb + (1.0 / eb))));
    let sh: f32 = (0.5 * ((eb - (1.0 / eb))));
    return vec2<f32>((sin(z.x) * ch), (cos(z.x) * sh));
}

fn clog(z: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(log(length(z)), atan2(z.y, z.x));
}

const PI: f32 = 3.141592653589793;
fn cgamma_lanczos(z: vec2<f32>) -> vec2<f32> {
    let zz: vec2<f32> = vec2<f32>((z.x - 1.0), z.y);
    var x: vec2<f32> = vec2<f32>(0.99999999999980993, 0.0);
    x = (x + cdiv(vec2<f32>(676.5203681218851, 0.0), vec2<f32>((zz.x + 1.0), zz.y)));
    x = (x + cdiv(vec2<f32>((-1259.1392167224028), 0.0), vec2<f32>((zz.x + 2.0), zz.y)));
    x = (x + cdiv(vec2<f32>(771.32342877765313, 0.0), vec2<f32>((zz.x + 3.0), zz.y)));
    x = (x + cdiv(vec2<f32>((-176.61502916214059), 0.0), vec2<f32>((zz.x + 4.0), zz.y)));
    x = (x + cdiv(vec2<f32>(12.507343278686905, 0.0), vec2<f32>((zz.x + 5.0), zz.y)));
    x = (x + cdiv(vec2<f32>((-0.13857109526572012), 0.0), vec2<f32>((zz.x + 6.0), zz.y)));
    x = (x + cdiv(vec2<f32>(9.9843695780195716e-6, 0.0), vec2<f32>((zz.x + 7.0), zz.y)));
    x = (x + cdiv(vec2<f32>(1.5056327351493116e-7, 0.0), vec2<f32>((zz.x + 8.0), zz.y)));
    let t: vec2<f32> = vec2<f32>((zz.x + 7.5), zz.y);
    let halfway: vec2<f32> = vec2<f32>((zz.x + 0.5), zz.y);
    let w: vec2<f32> = cexp((cmul(halfway, clog(t)) - t));
    return cmul(vec2<f32>(sqrt((2.0 * PI)), 0.0), cmul(w, x));
}

fn cgamma(z: vec2<f32>) -> vec2<f32> {
    if ((z.x < 0.5)) {
        let s: vec2<f32> = csin(cmul(vec2<f32>(PI, 0.0), z));
        return cdiv(vec2<f32>(PI, 0.0), cmul(s, cgamma_lanczos(vec2<f32>((1.0 - z.x), (-z.y)))));
    }
    return cgamma_lanczos(z);
}

fn chi(s: vec2<f32>) -> vec2<f32> {
    let one: vec2<f32> = vec2<f32>(1.0, 0.0);
    let halfway: vec2<f32> = vec2<f32>(0.5, 0.0);
    return cmul(cpowr(PI, (s - halfway)), cdiv(cgamma((((one - s)) * 0.5)), cgamma((s * 0.5))));
}

const SERIES_BOUNDARY: f32 = 1.0;
const CRITICAL_LINE: f32 = 0.5;
fn zeta(s: vec2<f32>) -> vec2<f32> {
    if ((s.x >= SERIES_BOUNDARY)) {
        return zeta_series(s);
    }
    let reflected: vec2<f32> = cmul(chi(s), zeta_series(vec2<f32>((1.0 - s.x), (-s.y))));
    if ((s.x < CRITICAL_LINE)) {
        return reflected;
    }
    let w: f32 = smoothstep(CRITICAL_LINE, SERIES_BOUNDARY, s.x);
    return mix(reflected, zeta_series(s), w);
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

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let uv = mesh.uv;
    let s = vec2<f32>(mix(-2.0, 4.0, uv.x), mix(-8.0, 8.0, uv.y));
    let z = zeta(s);
    let hue = fract(atan2(z.y, z.x) / 6.2831855 + 0.5 + 0.32 + 0.02 * params.x);
    let ring = 0.82 + 0.18 * cos(6.2831855 * log(length(z) + 1.0e-12) * 1.5);
    let rgb = hsv(hue, 0.86, ring);
    return vec4<f32>(rgb, 1.0);
}
