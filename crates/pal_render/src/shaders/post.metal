// Temporal fallback upscaler, bloom, final grade, UI.
struct TaaU { float4 a; };   // x = reset
inline half3 tm_ycc(half3 c) { c = c / (1 + max3(c.r, c.g, c.b)); return half3(dot(c, half3(0.25, 0.5, 0.25)), dot(c, half3(0.5, 0, -0.5)), dot(c, half3(-0.25, 0.5, -0.25))); }
inline half3 ycc_inv(half3 c) { half3 r = max(half3(c.x + c.y - c.z, c.x + c.z, c.x - c.y - c.z), 0.0h); return r / max(1 - max3(r.r, r.g, r.b), 0.004h); }
// Temporal upscaler: jittered samples gathered around each output pixel, history read with a sharp five-tap Catmull-Rom filter and clipped to the
// colours seen this frame. A pixel takes more of the new frame when a sample landed close to it, when it moves, and where the reactive mask asks.
kernel void taa_cs(uint2 id [[thread_position_in_grid]], constant Frame& F [[buffer(0)]], constant TaaU& U [[buffer(1)]], texture2d<half> col [[texture(0)]], texture2d<float> mot [[texture(1)]], texture2d<float> dt [[texture(2)]], texture2d<half> hist [[texture(3)]], texture2d<half, access::write> out [[texture(4)]], texture2d<half> react [[texture(5)]]) {
    if (any(float2(id) >= F.out_size.xy)) return; float2 uv = (float2(id) + 0.5) * F.out_size.zw; float2 px = uv * F.size.xy + float2(F.jit.x, -F.jit.y) * 0.5 * F.size.xy; int2 b = int2(floor(px)), mx = int2(F.size.xy) - 1; half3 s = 0, m1 = 0, m2 = 0; half w = 0, mw = 0; float bd = -1; int2 bi = b;
    float sharp = 1.5 + 1.4 * F.out_size.x * F.size.z; // narrower kernel the more output pixels share one sample
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { int2 q = clamp(b + int2(x, y), 0, mx); half3 c = tm_ycc(col.read(uint2(q)).rgb); float2 d = float2(b + int2(x, y)) + 0.5 - px; half k = half(exp(-dot(d, d) * sharp)); s += c * k; w += k; mw = max(mw, k); m1 += c; m2 += c * c; float z = dt.read(uint2(q)).r; if (z > bd) { bd = z; bi = q; } }
    s /= w; m1 /= 9; m2 /= 9; float2 mv = mot.read(uint2(bi)).rg; float2 hu = uv + mv; half3 o = s;
    if (U.a.x < 0.5 && all(hu > 0) && all(hu < 1)) {
        float2 P = hu * F.out_size.xy, c0 = floor(P - 0.5) + 0.5, f = P - c0; float2 w0 = f * (-0.5 + f * (1.0 - 0.5 * f)), w1 = 1 + f * f * (-2.5 + 1.5 * f), w2 = f * (0.5 + f * (2.0 - 1.5 * f)), w3 = f * f * (-0.5 + 0.5 * f), w12 = w1 + w2; float2 k = F.out_size.zw, p0 = (c0 - 1) * k, p3 = (c0 + 2) * k, p12 = (c0 + w2 / w12) * k;
        half a0 = half(w12.x * w0.y), a1 = half(w0.x * w12.y), a2 = half(w12.x * w12.y), a3 = half(w3.x * w12.y), a4 = half(w12.x * w3.y);
        half3 h = tm_ycc(hist.sample(s_lin, float2(p12.x, p0.y)).rgb) * a0 + tm_ycc(hist.sample(s_lin, float2(p0.x, p12.y)).rgb) * a1 + tm_ycc(hist.sample(s_lin, p12).rgb) * a2 + tm_ycc(hist.sample(s_lin, float2(p3.x, p12.y)).rgb) * a3 + tm_ycc(hist.sample(s_lin, float2(p12.x, p3.y)).rgb) * a4; h /= a0 + a1 + a2 + a3 + a4;
        half sp = half(length(mv * F.size.xy)); half3 sd = sqrt(max(m2 - m1 * m1, 0.0h)) * mix(1.6h, 1.05h, saturate(sp * 0.25h)) + 0.002h; half3 dl = h - m1, u = abs(dl / sd); h = m1 + dl / max(1.0h, max3(u.x, u.y, u.z)); // clip along the line to the mean: keeps hue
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
struct ExpoU { float4 a; };   // blend, -, -, -
kernel void expo_cs(uint2 id [[thread_position_in_grid]], constant ExpoU& U [[buffer(0)]], device float4& E [[buffer(1)]], texture2d<float> col [[texture(0)]]) {
    if (any(id > 0)) return; float s = 0, w = 0; for (int y = 0; y < 16; y++) for (int x = 0; x < 24; x++) { float2 uv = (float2(x, y) + 0.5) / float2(24, 16); float2 q = uv - 0.5; float k = exp(-dot(q, q) * 3.0); float l = luma(col.sample(s_lin, uv, level(0)).rgb); s += log2(clamp(l, 0.01, 6.0)) * k; w += k; }
    float avg = exp2(s / w); if (!(avg > 0)) avg = 0.6; float lo = pow(0.34 / avg, 0.62), hi = pow(1.05 / avg, 0.60); float want = avg < 0.34 ? min(lo, 1.75) : avg > 1.05 ? max(hi, 0.72) : 1.0; if (U.a.y > 0) want = 1; float e = E.x; if (!(e > 0.1 && e < 10)) e = 1; E = float4(mix(e, want, U.a.x), avg, want, 0);
}
struct PostU { float4 fx; float4 m; };        // hurt, heal, scope, saturation loss ; time, storm outside, sharpen, bloom
vertex FsQ fs_vs(uint v [[vertex_id]]) { FsQ o; o.uv = float2((v << 1) & 2, v & 2); o.pos = float4(o.uv.x * 2 - 1, 1 - o.uv.y * 2, 0, 1); return o; }
// Filmic curve fitted for a gentle toe, long shoulder; applied mostly per channel with hue kept from the luminance-preserving version.
inline float3 curve(float3 x) { return saturate((x * (2.43 * x + 0.055)) / (x * (2.36 * x + 0.60) + 0.125)); }
inline float3 tonemap(float3 c) { float p = max(max3(c.r, c.g, c.b), 1e-5); float3 a = curve(c); float tp = curve(float3(p)).x; float3 b = c / p * tp; b = mix(b, float3(tp), smoothstep(0.80, 1.0, tp) * 0.55); return mix(b, a, 0.62); }
inline float3 to_srgb(float3 c) { return select(1.055 * pow(max(c, 1e-6), 1 / 2.4) - 0.055, c * 12.92, c < 0.0031308); }
fragment float4 final_fs(FsQ in [[stage_in]], constant PostU& U [[buffer(0)]], const device float4& E [[buffer(1)]], texture2d<float> col [[texture(0)]], texture2d<half> bloom [[texture(1)]]) {
    float2 uv = in.uv; float2 sz = float2(col.get_width(), col.get_height()); uint2 p = min(uint2(in.pos.xy), uint2(sz) - 1); float3 c = col.read(p).rgb; if (U.m.x < 0) return float4(c, 1);
    if (U.m.z > 0) { uint2 m = uint2(sz) - 1; float3 n = col.read(uint2(p.x, max(p.y, 1u) - 1)).rgb, s = col.read(min(p + uint2(0, 1), m)).rgb, e = col.read(min(p + uint2(1, 0), m)).rgb, w = col.read(uint2(max(p.x, 1u) - 1, p.y)).rgb; float3 mn = min(min(n, s), min(e, w)), mxx = max(max(n, s), max(e, w)); float3 k = (n + s + e + w) * 0.25; float3 sh = c + (c - k) * U.m.z; c = clamp(sh, min(mn, c), max(mxx, c)); }
    c += float3(bloom.sample(s_lin, uv).rgb) * U.m.w; c *= 0.62 * E.x; float2 q = (uv - 0.5) * float2(sz.x / sz.y, 1); float r2 = dot(q, q);
    c *= 1 - 0.16 * smoothstep(0.18, 1.05, r2); float o = U.m.y; if (o > 0) { float l = luma(c); c = mix(c, mix(float3(l), c, 0.65) * float3(0.93, 1.0, 1.08), o); c *= 1 - 0.38 * o * smoothstep(0.20, 0.95, r2); }
    float3 t = tonemap(c); float l = luma(t); t = mix(float3(l), t, 0.96 - 0.94 * U.fx.w); t = saturate(t); t = mix(t, t * t * (3 - 2 * t), 0.14); 
    float ed = smoothstep(0.16, 0.95, r2); t = mix(t, float3(0.80, 0.06, 0.05), U.fx.x * ed * 0.75); t = mix(t, t + float3(0.05, 0.42, 0.30) * (1 - t), U.fx.y * ed * 0.6);
    // Scope: pal_ui draws the surround and reticle; only the glass falloff belongs to the world image.
    if (U.fx.z > 0) t *= 1 - U.fx.z * 0.45 * smoothstep(0.80, 1.0, length(uv * sz - sz * 0.5) / (sz.y * 0.46));
    float3 s = to_srgb(t); uint sd = uint(p.x) * 1973u + uint(p.y) * 9277u + uint(U.m.x * 60) * 26699u; s += (hash01(sd) + hash01(sd) - 1) / 255.0; return float4(s, 1);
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
fragment float4 ui_fs(UO in [[stage_in]], texture2d<float> tex [[texture(0)]]) {
    float4 c = in.col;
    if (in.mode == 0) {
        float d = ui_box(in.rect.xy, in.rect.zw, in.extra.x, in.extra.w); if (in.extra.y > 0) d = abs(d + in.extra.y * 0.5) - in.extra.y * 0.5;
        c.a *= ui_cover(d, in.extra.z); return c;
    }
    float4 t = tex.sample(s_lin, in.uv);
    if (in.mode == 1) {
        float range = max(in.rect.z, 1e-3), fill = saturate((t.r - 0.5) * range + 0.5) * c.a, o = 0;
        if (in.extra.w > 0) o = smoothstep(0.5 - in.rect.x - max(in.rect.w, 1 / range), 0.5 - in.rect.x + 0.5 / range, t.r) * in.extra.w;
        float a = fill + (1 - fill) * o; return float4((c.rgb * fill + in.extra.rgb * (1 - fill) * o) / max(a, 1e-4), a);
    }
    c *= t; if (in.rect.z > 0) c.a *= ui_cover(ui_box(in.rect.xy, in.rect.zw, in.extra.x, in.extra.w), 1); return c;
}
// END pal_ui::FRAGMENT_MSL
