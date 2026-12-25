// Temporal fallback upscaler, bloom, final grade, UI.
struct TaaU { float4 a; };   // x = reset
inline half3 tm_ycc(half3 c) { c = c / (1 + max3(c.r, c.g, c.b)); return half3(dot(c, half3(0.25, 0.5, 0.25)), dot(c, half3(0.5, 0, -0.5)), dot(c, half3(-0.25, 0.5, -0.25))); }
inline half3 ycc_inv(half3 c) { half3 r = max(half3(c.x + c.y - c.z, c.x + c.z, c.x - c.y - c.z), 0.0h); return r / max(1 - max3(r.r, r.g, r.b), 0.004h); }
// Temporal upscaler: jittered samples gathered around each output pixel, history read with a sharp five-tap Catmull-Rom filter and clipped to the
// colours seen this frame. A pixel takes more of the new frame when a sample landed close to it, when it moves, and where the reactive mask asks.
kernel void taa_cs(uint2 id [[thread_position_in_grid]], constant Frame& F [[buffer(0)]], constant TaaU& U [[buffer(1)]], texture2d<half> col [[texture(0)]], texture2d<float> mot [[texture(1)]], texture2d<float> dt [[texture(2)]], texture2d<half> hist [[texture(3)]], texture2d<half, access::write> out [[texture(4)]], texture2d<half> react [[texture(5)]]) {
    if (any(float2(id) >= F.out_size.xy)) return; float2 uv = (float2(id) + 0.5) * F.out_size.zw; float2 px = uv * F.size.xy + float2(F.jit.x, -F.jit.y) * 0.5 * F.size.xy; int2 b = int2(floor(px)), mx = int2(F.size.xy) - 1; half3 s = 0, m1 = 0, m2 = 0; half w = 0, mw = 0; float bd = -1; int2 bi = b;
    half3 mid = tm_ycc(col.read(uint2(clamp(b, 0, mx))).rgb); // spread measured from here: as a difference of large numbers half is too coarse for it, and on even walls old pictures of a runner stayed
    float sharp = 1.5 + 1.4 * F.out_size.x * F.size.z; // narrower kernel the more output pixels share one sample
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { int2 q = clamp(b + int2(x, y), 0, mx); half3 c = tm_ycc(col.read(uint2(q)).rgb); float2 d = float2(b + int2(x, y)) + 0.5 - px; half k = half(exp(-dot(d, d) * sharp)); s += c * k; w += k; mw = max(mw, k); c -= mid; m1 += c; m2 += c * c; float z = dt.read(uint2(q)).r; if (z > bd) { bd = z; bi = q; } }
    s /= w; m1 /= 9; m2 = m2 / 9 - m1 * m1; m1 += mid; float2 mv = mot.read(uint2(bi)).rg; float2 hu = uv + mv; half3 o = s;
    if (U.a.x < 0.5 && all(hu > 0) && all(hu < 1)) {
        float2 P = hu * F.out_size.xy, c0 = floor(P - 0.5) + 0.5, f = P - c0; float2 w0 = f * (-0.5 + f * (1.0 - 0.5 * f)), w1 = 1 + f * f * (-2.5 + 1.5 * f), w2 = f * (0.5 + f * (2.0 - 1.5 * f)), w3 = f * f * (-0.5 + 0.5 * f), w12 = w1 + w2; float2 k = F.out_size.zw, p0 = (c0 - 1) * k, p3 = (c0 + 2) * k, p12 = (c0 + w2 / w12) * k;
        half a0 = half(w12.x * w0.y), a1 = half(w0.x * w12.y), a2 = half(w12.x * w12.y), a3 = half(w3.x * w12.y), a4 = half(w12.x * w3.y);
        half3 h = tm_ycc(hist.sample(s_lin, float2(p12.x, p0.y)).rgb) * a0 + tm_ycc(hist.sample(s_lin, float2(p0.x, p12.y)).rgb) * a1 + tm_ycc(hist.sample(s_lin, p12).rgb) * a2 + tm_ycc(hist.sample(s_lin, float2(p3.x, p12.y)).rgb) * a3 + tm_ycc(hist.sample(s_lin, float2(p12.x, p3.y)).rgb) * a4; h /= a0 + a1 + a2 + a3 + a4;
        half sp = half(length(mv * F.size.xy)); half3 sd = sqrt(max(m2, 0.0h)) * mix(1.6h, 1.05h, saturate(sp * 0.25h)) + 0.002h; half3 dl = h - m1, u = abs(dl / sd); h = m1 + dl / max(1.0h, max3(u.x, u.y, u.z)); // clip along the line to the mean: keeps hue
        half al = mix(0.035h, 0.13h, mw) + saturate(sp * 0.02h) * 0.08h; al = max(al, react.read(uint2(bi)).r * 0.6h); o = mix(h, s, al); }
    out.write(half4(ycc_inv(o), 1), id);
}
struct BloomU { float4 a; };  // dst w,h, 1/w,1/h ; first flag in separate slot
kernel void bloom_down_cs(uint2 id [[thread_position_in_grid]], constant BloomU& U [[buffer(0)]], constant uint& first [[buffer(1)]], texture2d<half> src [[texture(0)]], texture2d<half, access::write> out [[texture(1)]]) {
    if (any(float2(id) >= U.a.xy)) return; float2 uv = (float2(id) + 0.5) * U.a.zw; float2 t = 1.0 / float2(src.get_width(), src.get_height()); float k = first ? 1.5 : 1.0; half3 c = src.sample(s_lin, uv).rgb * 4.0h; half3 q[4]; q[0] = src.sample(s_lin, uv + t * float2(-k, -k)).rgb; q[1] = src.sample(s_lin, uv + t * float2(k, -k)).rgb; q[2] = src.sample(s_lin, uv + t * float2(-k, k)).rgb; q[3] = src.sample(s_lin, uv + t * float2(k, k)).rgb;
    if (first) { half3 s = 0; half w = 0; c *= 0.25h; for (int i = 0; i < 4; i++) { half k2 = 1.0h / (1.0h + max3(q[i].r, q[i].g, q[i].b)); s += q[i] * k2; w += k2; } half k0 = 1.0h / (1.0h + max3(c.r, c.g, c.b)); s += c * k0; w += k0; s /= w; half b = max3(s.r, s.g, s.b); half kn = max(b - 1.25h, 0.0h); s *= kn / max(b, 1e-3h) ; out.write(half4(min(s, 24.0h), 1), id); return; }
    c += (q[0] + q[1] + q[2] + q[3]); out.write(half4(c / 8.0h, 1), id); }
kernel void bloom_up_cs(uint2 id [[thread_position_in_grid]], constant BloomU& U [[buffer(0)]], texture2d<half> lo [[texture(0)]], texture2d<half> hi [[texture(1)]], texture2d<half, access::write> out [[texture(2)]]) {
    if (any(float2(id) >= U.a.xy)) return; float2 uv = (float2(id) + 0.5) * U.a.zw; float2 t = 1.0 / float2(lo.get_width(), lo.get_height()); half3 c = 0; const float2 o[8] = { {-1,0}, {1,0}, {0,-1}, {0,1}, {-0.5,-0.5}, {0.5,-0.5}, {-0.5,0.5}, {0.5,0.5} }; for (int i = 0; i < 8; i++) c += lo.sample(s_lin, uv + o[i] * t).rgb * (i < 4 ? 1.0h : 2.0h); out.write(half4(hi.read(id).rgb + c / 12.0h * 0.85h, 1), id); }

// Eye adaptation from a 24 x 16 tap log average, centre weighted. Outdoors stays at 1; rooms open up, snow closes down. Settles in under 0.5 s.
struct ExpoU { float4 a; };   // blend, studio (no adaptation), fixed exposure (0 = adapt), -
kernel void expo_cs(uint2 id [[thread_position_in_grid]], constant ExpoU& U [[buffer(0)]], device float4& E [[buffer(1)]], texture2d<float> col [[texture(0)]]) {
    if (any(id > 0)) return; float s = 0, w = 0; for (int y = 0; y < 16; y++) for (int x = 0; x < 24; x++) { float2 uv = (float2(x, y) + 0.5) / float2(24, 16); float2 q = uv - 0.5; float k = exp(-dot(q, q) * 3.0); float l = luma(col.sample(s_lin, uv, level(0)).rgb); s += log2(clamp(l, 0.01, 6.0)) * k; w += k; }
    float avg = exp2(s / w); if (!(avg > 0)) avg = 0.6; float lo = pow(0.34 / avg, 0.62), hi = pow(1.05 / avg, 0.60); float want = avg < 0.34 ? min(lo, 1.75) : avg > 1.05 ? max(hi, 0.72) : 1.0; if (U.a.y > 0) want = 1; else if (U.a.z > 0) want = U.a.z; float e = E.x; if (!(e > 0.1 && e < 10)) e = 1; E = float4(mix(e, want, U.a.x), avg, want, 0);
}
struct PostU { float4 fx; float4 m; float4 q; }; /* q: dark corners, exponent for brightness */        // hurt, heal, scope, saturation loss ; time, storm outside, sharpen, bloom
vertex FsQ fs_vs(uint v [[vertex_id]]) { FsQ o; o.uv = float2((v << 1) & 2, v & 2); o.pos = float4(o.uv.x * 2 - 1, 1 - o.uv.y * 2, 0, 1); return o; }
// Filmic curve fitted for a gentle toe, long shoulder; applied mostly per channel with hue kept from the luminance-preserving version.
inline float3 curve(float3 x) { return saturate((x * (2.43 * x + 0.055)) / (x * (2.36 * x + 0.60) + 0.125)); }
inline float3 tonemap(float3 c) { float p = max(max3(c.r, c.g, c.b), 1e-5); float3 a = curve(c); float tp = curve(float3(p)).x; float3 b = c / p * tp; b = mix(b, float3(tp), smoothstep(0.80, 1.0, tp) * 0.55); return mix(b, a, 0.62); }
inline float3 to_srgb(float3 c) { return select(1.055 * pow(max(c, 1e-6), 1 / 2.4) - 0.055, c * 12.92, c < 0.0031308); }
// Glass of a scope: towards its edge the picture gets softer and red and blue part. Radius as `GLASS` in pal_ui/src/scope.rs.
constant float SCOPE_R = 0.40;
// Red and blue part by this share of the picture's height at the very rim, and only outside FRINGE_FROM (share of the radius): the marks for
// 100 to 300 m lie inside it. Three times as much from 0.60 on turned white road lines into rainbows (24 Dec).
constant float FRINGE = 0.0009, FRINGE_FROM = 0.80;
inline float3 lens(texture2d<float> col, float3 c, float2 uv, float2 sz, float on) {
    float2 d = uv * sz - sz * 0.5; float r = length(d) / (sz.y * SCOPE_R), k = smoothstep(0.60, 1.0, r) * on; if (k <= 0 || r > 1.05) return c;
    float2 part = d / max(length(d), 1.0) * (smoothstep(FRINGE_FROM, 1.0, r) * on * FRINGE) * sz.y / sz, blur = k * 0.0040 * sz.y / sz; float3 s = 0;
    for (int i = 0; i < 8; i++) { float a = i * 2.39996; float2 q = uv + float2(cos(a), sin(a)) * sqrt((i + 0.5) / 8) * blur; s += float3(col.sample(s_lin, q + part).r, col.sample(s_lin, q).g, col.sample(s_lin, q - part).b); }
    return mix(c, s / 8, saturate(k * 4));
}
fragment float4 final_fs(FsQ in [[stage_in]], constant PostU& U [[buffer(0)]], const device float4& E [[buffer(1)]], texture2d<float> col [[texture(0)]], texture2d<half> bloom [[texture(1)]]) {
    float2 uv = in.uv; float2 sz = float2(col.get_width(), col.get_height()); uint2 p = min(uint2(in.pos.xy), uint2(sz) - 1); float3 c = col.read(p).rgb; if (U.m.x < 0) return float4(c, 1);
    if (U.m.z > 0) { uint2 m = uint2(sz) - 1; float3 n = col.read(uint2(p.x, max(p.y, 1u) - 1)).rgb, s = col.read(min(p + uint2(0, 1), m)).rgb, e = col.read(min(p + uint2(1, 0), m)).rgb, w = col.read(uint2(max(p.x, 1u) - 1, p.y)).rgb; float3 mn = min(min(n, s), min(e, w)), mxx = max(max(n, s), max(e, w)); float3 k = (n + s + e + w) * 0.25; float3 sh = c + (c - k) * U.m.z; c = clamp(sh, min(mn, c), max(mxx, c)); }
    if (U.fx.z > 0) c = lens(col, c, uv, sz, U.fx.z);
    if (U.m.w > 0) c += float3(bloom.sample(s_lin, uv).rgb) * U.m.w; c *= 0.62 * E.x; float2 q = (uv - 0.5) * float2(sz.x / sz.y, 1); float r2 = dot(q, q);
    if (U.q.x == 1) c *= 1 - 0.16 * smoothstep(0.18, 1.05, r2); else c *= 1 - 0.16 * U.q.x * smoothstep(0.18, 1.05, r2); float o = U.m.y; if (o > 0) { float l = luma(c); c = mix(c, mix(float3(l), c, 0.65) * float3(0.93, 1.0, 1.08), o); c *= 1 - 0.38 * o * smoothstep(0.20, 0.95, r2); }
    float3 t = tonemap(c); float l = luma(t); t = mix(float3(l), t, 0.96 - 0.94 * U.fx.w); t = saturate(t); t = mix(t, t * t * (3 - 2 * t), 0.14); if (U.q.y != 1) t = pow(t, float3(U.q.y));
    float ed = smoothstep(0.16, 0.95, r2); t = mix(t, float3(0.80, 0.06, 0.05), U.fx.x * ed * 0.75); t = mix(t, t + float3(0.05, 0.42, 0.30) * (1 - t), U.fx.y * ed * 0.6);
    // Scope: pal_ui draws housing, shadow and reticle; softness, colour and falloff of the glass belong to the world image.
    if (U.fx.z > 0) t *= 1 - U.fx.z * 0.22 * smoothstep(0.70, 1.0, length(uv * sz - sz * 0.5) / (sz.y * SCOPE_R));
    float3 s = to_srgb(t); uint sd = uint(p.x) * 1973u + uint(p.y) * 9277u + uint(U.m.x * 60) * 26699u; s += (hash01(sd) + hash01(sd) - 1) / 255.0; return float4(s, 1);
}
// `final_fs` for the usual frame: nobody hurt or healed, no scope, outside the squall. Same picture, without the work for those effects; colours are read as half.
fragment float4 final_calm_fs(FsQ in [[stage_in]], constant PostU& U [[buffer(0)]], constant float4& E [[buffer(1)]], texture2d<half> col [[texture(0)]], texture2d<half> bloom [[texture(1)]]) {
    float2 uv = in.uv; float2 sz = float2(col.get_width(), col.get_height()); uint2 m = uint2(sz) - 1, p = min(uint2(in.pos.xy), m); half3 h = col.read(p).rgb, n = col.read(uint2(p.x, max(p.y, 1u) - 1)).rgb, s = col.read(uint2(p.x, min(p.y + 1, m.y))).rgb, e = col.read(uint2(min(p.x + 1, m.x), p.y)).rgb, w = col.read(uint2(max(p.x, 1u) - 1, p.y)).rgb;
    half3 mn = min(min(min(n, s), min(e, w)), h), mxx = max(max(max(n, s), max(e, w)), h); h = clamp(h + (h - (n + s + e + w) * 0.25h) * half(U.m.z), mn, mxx);
    float2 q = (uv - 0.5) * float2(sz.x / sz.y, 1); float dark = 0.16 * smoothstep(0.18, 1.05, dot(q, q)); if (U.q.x != 1) dark *= U.q.x; float3 c = float3(h); if (U.m.w > 0) c += float3(bloom.sample(s_lin, uv).rgb) * U.m.w; c *= 0.62 * E.x * (1 - dark);
    float3 t = tonemap(c); t = saturate(mix(float3(luma(t)), t, 0.96)); t = mix(t, t * t * (3 - 2 * t), 0.14); if (U.q.y != 1) t = pow(t, float3(U.q.y)); float3 o = to_srgb(t); uint sd = uint(p.x) * 1973u + uint(p.y) * 9277u + uint(U.m.x * 60) * 26699u; o += (hash01(sd) + hash01(sd) - 1) / 255.0; return float4(o, 1);
}
// ---- UI ----
struct UiV { packed_float2 pos; packed_float2 uv; uchar4 col; uint mode; packed_float4 rect; packed_float4 extra; };
struct UO { float4 pos [[position]]; float2 uv; float4 col; float4 rect; float4 extra [[flat]]; uint mode [[flat]]; };
vertex UO ui_vs(uint vid [[vertex_id]], const device UiV* V [[buffer(0)]], constant float4& vp [[buffer(1)]]) { const device UiV& v = V[vid]; UO o; o.pos = float4(v.pos[0] * vp.x * 2 - 1, 1 - v.pos[1] * vp.y * 2, 0, 1); o.uv = float2(v.uv); o.col = float4(v.col) / 255.0; o.rect = float4(v.rect); o.extra = float4(v.extra); o.mode = v.mode; return o; }
// Verbatim copy of pal_ui::FRAGMENT_MSL (crates/pal_ui/src/lib.rs, which also documents the vertex contract). Do not edit here;
// tests/ui_shader.rs fails when the two differ.
// BEGIN pal_ui::FRAGMENT_MSL
static float ui_box(float2 p, float2 h, float r, float cut) {
    r = min(r, min(h.x, h.y)); float2 q = abs(p) - h + r; float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
    return cut > 0 ? max(d, (p.x - p.y - (h.x + h.y - cut)) * 0.70710678) : d;
}
static float ui_cover(float d, float soft) { float t = saturate(0.5 - d / max(soft, 1.0)); return soft > 1.5 ? t * t * (3 - 2 * t) : t; }
// value noise on whole-number hashes, so the processor reference gives the same picture
static float ui_h(int2 p) { uint n = uint(p.x) * 374761393u + uint(p.y) * 668265263u; n = (n ^ (n >> 13)) * 1274126177u; return float((n ^ (n >> 16)) & 0xffffu) / 65535.0; }
static float ui_n(float2 p) { float2 i = floor(p), f = p - i; f = f * f * (3 - 2 * f); int2 k = int2(i); return mix(mix(ui_h(k), ui_h(k + int2(1, 0)), f.x), mix(ui_h(k + int2(0, 1)), ui_h(k + int2(1, 1)), f.x), f.y); }
// the same with straight sides: chips of enamel have corners
static float ui_c(float2 p) { float2 i = floor(p), f = p - i; int2 k = int2(i); return mix(mix(ui_h(k), ui_h(k + int2(1, 0)), f.x), mix(ui_h(k + int2(0, 1)), ui_h(k + int2(1, 1)), f.x), f.y); }
// mode 3, the moment face (display.rs): rect = place in cap heights, pixels per field range, paint front; extra = ink line, streak of light, wear (-1 side, -2 shadow), seed
static float4 ui_type(UO in, texture2d<float> tex, float v) {
    float4 c = in.col; float2 p = in.rect.xy; float d = v - 0.5, lean = p.x + p.y * 0.22, front = in.rect.w >= 1.5 ? 1 : smoothstep(0.0, 0.07, in.rect.w - ui_n(float2(3, p.y * 5)) * 0.35 - ui_n(float2(lean * 0.7, p.y * 34)) * 0.62);
    if (in.extra.z < -1.5) return float4(c.rgb, c.a * smoothstep(-0.48, 0.10, d) * front);
    if (in.extra.z < 0) return float4(c.rgb, c.a * saturate((d + in.extra.x) * in.rect.z + 0.5) * front);
    float2 o = 3.0 / float2(tex.get_width(), tex.get_height()); float2 g = float2(tex.sample(s_lin, in.uv + float2(o.x, 0)).r - tex.sample(s_lin, in.uv - float2(o.x, 0)).r, tex.sample(s_lin, in.uv + float2(0, o.y)).r - tex.sample(s_lin, in.uv - float2(0, o.y)).r);
    float lit = dot(g / max(length(g), 0.02), float2(0.447, 0.894)), rim = 1 - smoothstep(0.150, 0.185, d), big = smoothstep(8.0, 26.0, in.rect.z);
    float3 k = c.rgb * (1 + big * ((ui_n(float2(lean * 58, p.y * 9 + lean * 4)) - 0.5) * 0.055 + (ui_n(p * 2.3) - 0.5) * 0.09));
    k = lit > 0 ? mix(k, float3(1), rim * lit * 0.80) : mix(k, c.rgb * float3(0.56, 0.47, 0.50), -rim * lit * 0.85);
    float2 cp = float2(lean * 15, p.y * 11); float chip = ui_c(cp) * 0.62 + ui_c(float2(cp.x * 2.3 + cp.y, cp.y * 2.9 - cp.x)) * 0.38, at = 1.0 - in.extra.z * (0.02 + 0.52 * (1 - smoothstep(0.0, 0.24, d))); float under = smoothstep(at - 0.045, at - 0.03, chip) * big * step(0.01, in.extra.z); chip = smoothstep(at, at + 0.02, chip) * big * step(0.01, in.extra.z); k = mix(k, k + (1 - k) * 0.55, under * (1 - chip));
    k = mix(k, c.rgb * float3(0.34, 0.30, 0.36), chip * 0.85); float s = (lean - in.extra.y) / 0.17; k += (1 - k) * exp(-s * s) * 0.65;
    return float4(saturate(k), c.a * saturate(d * in.rect.z + 0.5) * front);
}
// mode 5, a stroke of marking paint: rect = along (in half widths), across -1..1, how far the brush is past this point, seed; extra = length, dryness of the end, opacity of the body
static float4 ui_brush(UO in) {
    float2 p = in.rect.xy; float z = in.rect.w, side = p.y < 0 ? 3.0 : 11.0, k = p.x / in.extra.x, hair = ui_n(float2(p.x * 0.16 + z, p.y * 9)) * 0.62 + ui_n(float2(p.x * 0.45, p.y * 23 + z)) * 0.38;
    float edge = 0.97 - 0.20 * ui_n(float2(p.x * 0.55 + z, side)) - 0.09 * ui_n(float2(p.x * 2.6, side + z)), body = 1 - smoothstep(edge - 0.05, edge, abs(p.y));
    float dry = max(smoothstep(0.45, 1.0, k) * in.extra.y, (1 - smoothstep(0.0, 1.1, p.x)) * 0.75), a = body * smoothstep(dry * 0.95 - 0.10, dry * 0.95 + 0.04, hair) * smoothstep(0.0, 0.30, in.rect.z - hair * 1.6) * smoothstep(0.0, 0.25, p.x + (hair - 0.5)) * (1 - smoothstep(0.985, 1.0, k));
    float3 c = in.col.rgb * (0.84 + 0.34 * hair); c = mix(c, float3(1), 0.22 * smoothstep(edge - 0.30, edge - 0.10, -p.y)); c *= 1 - 0.30 * smoothstep(edge - 0.34, edge, p.y); return float4(saturate(c), in.col.a * a * mix(in.extra.z, 1.0, smoothstep(0.55, 0.8, hair)));
}
// mode 4, a blow from one side (moments.rs): rect = place on the ring (+y = where it came from, 1 = the ring), strength, age 0..1; extra = half angle, thickness, seed, kind
static float4 ui_over(float4 d, float3 c, float a) { a = saturate(a); float o = a + d.a * (1 - a); return float4((c * a + d.rgb * d.a * (1 - a)) / max(o, 1e-4), o); }
// broken glass: x = how near the crack between two pieces, y = what this piece is like
static float2 ui_glass(float2 p) {
    float2 i = floor(p); float a = 9, b = 9, id = 0; for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { int2 k = int2(i) + int2(x, y); float2 q = i + float2(x, y) + 0.12 + 0.76 * float2(ui_h(k), ui_h(k + int2(57, 113))) - p; float d = abs(q.x) * 0.55 + length(q); if (d < a) { b = a; a = d; id = ui_h(k + int2(211, 37)); } else b = min(b, d); }
    return float2(b - a, id);
}
static float4 ui_blow(UO in) {
    float2 q = in.rect.xy; float r = length(q), ang = atan2(q.x, q.y), s = abs(ang) / in.extra.x, st = in.rect.z, age = in.rect.w, z = in.extra.z; if (s > 1.0) return float4(0);
    float x = (r - 1) / in.extra.y, wide = 1 - s * s, away = max(x, 0.0); bool gust = in.extra.w > 2.5 && in.extra.w < 3.5; if (gust) { float2 d = q / max(r, 0.001); wide = smoothstep(0.42, 0.74, ui_n(d * 2.6 + z + age * float2(1.3, -0.9)) * 0.7 + ui_n(d.yx * 5.7 + z) * 0.3) * smoothstep(0.02, 0.35, 3.14159 - abs(ang)); s = sqrt(max(1 - wide, 0.0)); } float3 c = in.col.rgb, deep = c * float3(0.46, 0.24, 0.34), hot = mix(c, float3(1, 0.96, 0.86), 0.90); float grain = ui_n(float2(ang * 26 + z, r * 21));
    // heat in the air, wide and without an edge
    float4 o = ui_over(float4(0), mix(deep, c, wide * 0.7), 0.62 * st * wide * wide * (x < 0 ? exp(-x * x * 16) : exp(-x * 0.85)) * (1 - age) * (0.80 + 0.4 * grain));
    if (in.extra.w > 0.5 && in.extra.w < 2.5) {
        bool gone = in.extra.w > 1.5; float2 g = ui_glass(float2(ang * (gone ? 9.5 : 13.0) + z, x * (gone ? 1.55 : 2.1) - age * (gone ? 1.5 : 0.35))); float gap = 0.05 + age * (gone ? 0.45 : 0.22), on = step(away * (gone ? 0.26 : 0.42) + s * s * 0.55 + age * 0.62, 0.25 + g.y * 0.85) * smoothstep(gap, gap + 0.05, g.x) * smoothstep(-0.20, -0.06, x);
        o = ui_over(o, c * float3(0.06, 0.20, 0.34), 0.58 * wide * wide * st * smoothstep(-0.10, 0.10, x) * exp(-away * (gone ? 0.9 : 1.1)) * (1 - age)); o = ui_over(o, mix(c * float3(0.40, 0.66, 0.84), hot, 0.10 + 0.55 * g.y * wide), on * (0.66 + 0.30 * g.y) * wide); o = ui_over(o, hot, on * (1 - smoothstep(gap + 0.05, gap + 0.15, g.x)) * wide * (1 - age * 0.6));
    } else {
        // a broad soft body, whole in the middle; towards the ends it frays into strands that run along the blow
        float torn = smoothstep(0.22, 0.92, s + age * 0.35), n = ui_n(float2(ang * 7.0 + z, age * 1.6)), reach = (0.75 + 1.5 * n) * (0.35 + 0.65 * wide) * (0.70 + 0.40 * st), far = away / max(reach, 0.02);
        float strand = ui_n(float2(x * 7.5 + z, ang * 3.2 + z)) * 0.55 + ui_n(float2(x * 19 + z * 2, ang * 6.5)) * 0.45, hold = smoothstep(torn * 0.82 - 0.10, torn * 0.82 + 0.10, strand + 0.02);
        float a = exp(-far * far * 1.7) * smoothstep(-0.34, 0.06, x + (grain - 0.5) * 0.10) * hold * smoothstep(0.0, 0.34, wide) * (0.86 + 0.28 * (grain - 0.5)) * (1 - age * 0.55); float3 lit = mix(c, hot, 0.55 * (1 - smoothstep(0.0, 0.45, far)) * wide * (1 - age));
        o = ui_over(o, mix(lit, deep, smoothstep(0.35, 1.5, far + 0.35 * s)), a * 0.95);
        // sparks of it leave outwards, few and quick
        float lean = ang * 34 + z * 3, tip = ui_n(float2(lean, 7)); tip = smoothstep(0.66, 0.92, tip); float fly = away - reach * (0.55 + 1.5 * age); o = ui_over(o, mix(c, hot, 0.35), tip * smoothstep(-0.55, -0.10, fly) * (1 - smoothstep(0.0, 0.16, fly)) * wide * wide * st * (1 - age) * 0.75);
    }
    // the edge itself: a hair at the ends, white hot only along its middle line
    float w = (0.05 + 0.24 * wide * wide * st) * (0.80 + 0.4 * ui_n(float2(ang * 5 + z * 5, 3))), y = x - w * 0.45, b = abs(y) / w, e = (1 - smoothstep(0.15, 1.0, b)) * smoothstep(0.10, 0.62, wide) * (in.extra.w > 3.5 ? 0.12 : gust ? 0.38 : 1.0);
    o = ui_over(o, mix(c, hot, saturate(1.25 - b * 1.5) * saturate(wide * 1.35 - age * 1.7 - 0.12 + st * 0.2)), e * (1 - age * 0.9));
    o.a *= in.col.a; return o;
}
fragment float4 ui_fs(UO in [[stage_in]], texture2d<float> tex [[texture(0)]]) {
    float4 c = in.col;
    if (in.mode == 0) {
        float d = ui_box(in.rect.xy, in.rect.zw, in.extra.x, in.extra.w); if (in.extra.y > 0) d = abs(d + in.extra.y * 0.5) - in.extra.y * 0.5;
        c.a *= ui_cover(d, in.extra.z); return c;
    }
    if (in.mode == 4) return ui_blow(in);
    if (in.mode == 5) return ui_brush(in);
    float4 t = tex.sample(s_lin, in.uv);
    if (in.mode == 3) return ui_type(in, tex, t.r);
    if (in.mode == 1) {
        float range = max(in.rect.z, 1e-3), fill = saturate((t.r - 0.5) * range + 0.5) * c.a, o = 0;
        if (in.extra.w > 0) o = smoothstep(0.5 - in.rect.x - max(in.rect.w, 1 / range), 0.5 - in.rect.x + 0.5 / range, t.r) * in.extra.w;
        float a = fill + (1 - fill) * o; return float4((c.rgb * fill + in.extra.rgb * (1 - fill) * o) / max(a, 1e-4), a);
    }
    c *= t; if (in.rect.z > 0) c.a *= ui_cover(ui_box(in.rect.xy, in.rect.zw, in.extra.x, in.extra.w), 1); return c;
}
// END pal_ui::FRAGMENT_MSL
