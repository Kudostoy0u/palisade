// The finished picture: sharpening, bloom, grade and film curve (`final_fs`, `final_calm_fs`), and the interface drawn over it (`ui_vs`, `ui_fs`).
// Neither uses the frame uniforms: slot 0 belongs to their own data here.
#include "common.slang"

float max3(float a, float b, float c) { return max(a, max(b, c)); }

// ---- final grade ----
struct PostU
{
    float4 fx; // hurt, heal, scope, saturation loss
    float4 m;  // time (below 0: show the scene as it is), storm outside, sharpen, bloom
    float4 q;  // dark corners, exponent for brightness
};
BUFFER(0) ConstantBuffer<PostU> U AT_B(0);
BUFFER(1) StructuredBuffer<float4> expo AT_T(1); // x = eye adaptation
BUFFER(1) ConstantBuffer<float4> expo_calm AT_B(1); // the same for final_calm_fs
TEXTURE(0) Texture2D<float4> col AT_T(0);
TEXTURE(0) Texture2D<half4> col_calm AT_T(0);
TEXTURE(1) Texture2D<half4> bloom AT_T(1);

// Filmic curve fitted for a gentle toe, long shoulder; applied mostly per channel with hue kept from the luminance-preserving version.
float3 curve(float3 x) { return saturate((x * (2.43 * x + 0.055)) / (x * (2.36 * x + 0.60) + 0.125)); }
float3 tonemap(float3 c)
{
    float p = max(max3(c.r, c.g, c.b), 1e-5);
    float3 a = curve(c);
    float tp = curve(float3(p)).x;
    float3 b = c / p * tp;
    b = lerp(b, float3(tp), smoothstep(0.80, 1.0, tp) * 0.55);
    return lerp(b, a, 0.62);
}
float3 to_srgb(float3 c) { return select(c < 0.0031308, c * 12.92, 1.055 * pow(max(c, 1e-6), float3(1 / 2.4)) - 0.055); }

// Noise of one step of eight bits, so that slow gradients show no bands.
float3 dithered(float3 c, uint2 p)
{
    uint sd = p.x * 1973u + p.y * 9277u + uint(U.m.x * 60) * 26699u;
    float a = hash01(sd);
    float b = hash01(sd);
    return c + (a + b - 1) / 255.0;
}

float3 scene_at(uint2 p) { return col.Load(int3(int2(p), 0)).rgb; }

// Contrast against the four neighbours, never beyond what they and the pixel itself span.
float3 sharpen(float3 c, uint2 p, uint2 m, float amount)
{
    float3 n = scene_at(uint2(p.x, max(p.y, 1u) - 1));
    float3 s = scene_at(min(p + uint2(0, 1), m));
    float3 e = scene_at(min(p + uint2(1, 0), m));
    float3 w = scene_at(uint2(max(p.x, 1u) - 1, p.y));
    float3 mn = min(min(n, s), min(e, w)), mxx = max(max(n, s), max(e, w));
    float3 k = (n + s + e + w) * 0.25;
    float3 sh = c + (c - k) * amount;
    return clamp(sh, min(mn, c), max(mxx, c));
}

// Glass of a scope: towards its edge the picture gets softer and red and blue part. Radius as `GLASS` in pal_ui/src/scope.rs.
static const float SCOPE_R = 0.40;
// Red and blue part by this share of the picture's height at the very rim, and only outside FRINGE_FROM (share of the radius): the marks for
// 100 to 300 m lie inside it. Three times as much from 0.60 on turned white road lines into rainbows (24 Dec).
static const float FRINGE = 0.0009, FRINGE_FROM = 0.80;
float3 lens(float3 c, float2 uv, float2 sz, float on)
{
    float2 d = uv * sz - sz * 0.5;
    float r = length(d) / (sz.y * SCOPE_R), k = smoothstep(0.60, 1.0, r) * on;
    if (k <= 0 || r > 1.05)
        return c;
    float2 part = d / max(length(d), 1.0) * (smoothstep(FRINGE_FROM, 1.0, r) * on * FRINGE) * sz.y / sz, blur = k * 0.0040 * sz.y / sz;
    float3 s = 0;
    for (int i = 0; i < 8; i++)
    {
        float a = i * 2.39996;
        float2 q = uv + float2(cos(a), sin(a)) * sqrt((i + 0.5) / 8) * blur;
        s += float3(col.SampleLevel(s_lin, q + part, 0).r, col.SampleLevel(s_lin, q, 0).g, col.SampleLevel(s_lin, q - part, 0).b);
    }
    return lerp(c, s / 8, saturate(k * 4));
}

[shader("fragment")]
float4 final_fs(Quad i) : SV_Target0
{
    float2 uv = i.uv;
    uint wide, high;
    col.GetDimensions(wide, high);
    float2 sz = float2(wide, high);
    uint2 p = min(uint2(i.pos.xy), uint2(sz) - 1);
    float3 c = scene_at(p);
    if (U.m.x < 0)
        return float4(c, 1);
    if (U.m.z > 0)
        c = sharpen(c, p, uint2(sz) - 1, U.m.z);
    if (U.fx.z > 0)
        c = lens(c, uv, sz, U.fx.z);
    if (U.m.w > 0)
        c += float3(bloom.Sample(s_lin, uv).rgb) * U.m.w;
    c *= 0.62 * expo[0].x;
    float2 q = (uv - 0.5) * float2(sz.x / sz.y, 1);
    float r2 = dot(q, q);
    if (U.q.x == 1)
        c *= 1 - 0.16 * smoothstep(0.18, 1.05, r2);
    else
        c *= 1 - 0.16 * U.q.x * smoothstep(0.18, 1.05, r2);
    float o = U.m.y;
    if (o > 0)
    {
        float lo = luma(c);
        c = lerp(c, lerp(float3(lo), c, 0.65) * float3(0.93, 1.0, 1.08), o);
        c *= 1 - 0.38 * o * smoothstep(0.20, 0.95, r2);
    }
    float3 t = tonemap(c);
    float l = luma(t);
    t = lerp(float3(l), t, 0.96 - 0.94 * U.fx.w);
    t = saturate(t);
    t = lerp(t, t * t * (3 - 2 * t), 0.14);
    if (U.q.y != 1)
        t = pow(t, float3(U.q.y));
    float ed = smoothstep(0.16, 0.95, r2);
    t = lerp(t, float3(0.80, 0.06, 0.05), U.fx.x * ed * 0.75);
    t = lerp(t, t + float3(0.05, 0.42, 0.30) * (1 - t), U.fx.y * ed * 0.6);
    // Scope: pal_ui draws housing, shadow and reticle; softness, colour and falloff of the glass belong to the world image.
    if (U.fx.z > 0)
        t *= 1 - U.fx.z * 0.22 * smoothstep(0.70, 1.0, length(uv * sz - sz * 0.5) / (sz.y * SCOPE_R));
    return float4(dithered(to_srgb(t), p), 1);
}

half3 calm_at(uint2 p) { return col_calm.Load(int3(int2(p), 0)).rgb; }

// `final_fs` for the usual frame: nobody hurt or healed, no scope, outside the squall. Same picture, without the work for those effects; colours are read as
// half.
[shader("fragment")]
float4 final_calm_fs(Quad i) : SV_Target0
{
    float2 uv = i.uv;
    uint wide, high;
    col_calm.GetDimensions(wide, high);
    float2 sz = float2(wide, high);
    uint2 m = uint2(sz) - 1, p = min(uint2(i.pos.xy), m);
    half3 h = calm_at(p);
    half3 n = calm_at(uint2(p.x, max(p.y, 1u) - 1)), s = calm_at(uint2(p.x, min(p.y + 1, m.y)));
    half3 e = calm_at(uint2(min(p.x + 1, m.x), p.y)), w = calm_at(uint2(max(p.x, 1u) - 1, p.y));
    half3 mn = min(min(min(n, s), min(e, w)), h), mxx = max(max(max(n, s), max(e, w)), h);
    h = clamp(h + (h - (n + s + e + w) * 0.25h) * half(U.m.z), mn, mxx);

    float2 q = (uv - 0.5) * float2(sz.x / sz.y, 1);
    float dark = 0.16 * smoothstep(0.18, 1.05, dot(q, q));
    if (U.q.x != 1)
        dark *= U.q.x;
    float3 c = float3(h);
    if (U.m.w > 0)
        c += float3(bloom.Sample(s_lin, uv).rgb) * U.m.w;
    c *= 0.62 * expo_calm.x * (1 - dark);
    float3 t = tonemap(c);
    t = saturate(lerp(float3(luma(t)), t, 0.96));
    t = lerp(t, t * t * (3 - 2 * t), 0.14);
    if (U.q.y != 1)
        t = pow(t, float3(U.q.y));
    return float4(dithered(to_srgb(t), p), 1);
}

// ---- UI ----
// Mirrors `UiVertex` in pal_core/src/scene.rs, 56 bytes. Plain floats: a float4 would start on a multiple of 16 in Metal.
struct UiV
{
    float2 pos, uv;
    uint col; // sRGB bytes
    uint mode;
    float rect[4];
    float extra[4];
};
BUFFER(0) StructuredBuffer<UiV> ui_verts AT_T(0);
BUFFER(1) ConstantBuffer<float4> vp AT_B(1); // 1 / width, 1 / height
TEXTURE(0) Texture2D<float4> tex AT_T(0);

struct UO
{
    float4 pos : SV_Position;
    float2 uv : UV;
    float4 col : COL;
    float4 rect : RECT;
    nointerpolation float4 extra : EXTRA;
    nointerpolation uint mode : MODE;
};

[shader("vertex")]
UO ui_vs(uint vid: SV_VulkanVertexID)
{
    UiV v = ui_verts[vid];
    UO o;
    o.pos = float4(v.pos.x * vp.x * 2 - 1, 1 - v.pos.y * vp.y * 2, 0, 1);
    o.uv = v.uv;
    o.col = float4(bytes(v.col)) / 255.0;
    o.rect = float4(v.rect[0], v.rect[1], v.rect[2], v.rect[3]);
    o.extra = float4(v.extra[0], v.extra[1], v.extra[2], v.extra[3]);
    o.mode = v.mode;
    return o;
}

// Same arithmetic as pal_ui::FRAGMENT_MSL (crates/pal_ui/src/lib.rs, which also documents the vertex contract): a change there is made here too.
float ui_box(float2 p, float2 h, float r, float cut)
{
    r = min(r, min(h.x, h.y));
    float2 q = abs(p) - h + r;
    float d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
    return cut > 0 ? max(d, (p.x - p.y - (h.x + h.y - cut)) * 0.70710678) : d;
}
float ui_cover(float d, float soft)
{
    float t = saturate(0.5 - d / max(soft, 1.0));
    return soft > 1.5 ? t * t * (3 - 2 * t) : t;
}
// value noise on whole-number hashes, so the processor reference gives the same picture
float ui_h(int2 p)
{
    uint n = uint(p.x) * 374761393u + uint(p.y) * 668265263u;
    n = (n ^ (n >> 13)) * 1274126177u;
    return float((n ^ (n >> 16)) & 0xffffu) / 65535.0;
}
float ui_mix4(int2 k, float2 f)
{
    return lerp(lerp(ui_h(k), ui_h(k + int2(1, 0)), f.x), lerp(ui_h(k + int2(0, 1)), ui_h(k + int2(1, 1)), f.x), f.y);
}
float ui_n(float2 p)
{
    float2 i = floor(p), f = p - i;
    f = f * f * (3 - 2 * f);
    return ui_mix4(int2(i), f);
}
// the same with straight sides: chips of enamel have corners
float ui_c(float2 p)
{
    float2 i = floor(p), f = p - i;
    return ui_mix4(int2(i), f);
}

// mode 3, the moment face (display.rs): rect = place in cap heights, pixels per field range, paint front; extra = ink line, streak of light,
// wear (-1 side, -2 shadow), seed
float4 ui_type(UO i, float v)
{
    float4 c = i.col;
    float2 p = i.rect.xy;
    float d = v - 0.5, lean = p.x + p.y * 0.22;
    float front = 1;
    if (i.rect.w < 1.5)
        front = smoothstep(0.0, 0.07, i.rect.w - ui_n(float2(3, p.y * 5)) * 0.35 - ui_n(float2(lean * 0.7, p.y * 34)) * 0.62);
    if (i.extra.z < -1.5)
        return float4(c.rgb, c.a * smoothstep(-0.48, 0.10, d) * front);
    if (i.extra.z < 0)
        return float4(c.rgb, c.a * saturate((d + i.extra.x) * i.rect.z + 0.5) * front);
    uint wide, high;
    tex.GetDimensions(wide, high);
    float2 o = 3.0 / float2(wide, high);
    float gx = tex.Sample(s_lin, i.uv + float2(o.x, 0)).r - tex.Sample(s_lin, i.uv - float2(o.x, 0)).r;
    float gy = tex.Sample(s_lin, i.uv + float2(0, o.y)).r - tex.Sample(s_lin, i.uv - float2(0, o.y)).r;
    float2 g = float2(gx, gy);
    float lit = dot(g / max(length(g), 0.02), float2(0.447, 0.894));
    float rim = 1 - smoothstep(0.150, 0.185, d);
    float big = smoothstep(8.0, 26.0, i.rect.z);
    float3 k = c.rgb * (1 + big * ((ui_n(float2(lean * 58, p.y * 9 + lean * 4)) - 0.5) * 0.055 + (ui_n(p * 2.3) - 0.5) * 0.09));
    if (lit > 0)
        k = lerp(k, float3(1), rim * lit * 0.80);
    else
        k = lerp(k, c.rgb * float3(0.56, 0.47, 0.50), -rim * lit * 0.85);
    float2 cp = float2(lean * 15, p.y * 11);
    float chip = ui_c(cp) * 0.62 + ui_c(float2(cp.x * 2.3 + cp.y, cp.y * 2.9 - cp.x)) * 0.38;
    float at = 1.0 - i.extra.z * (0.02 + 0.52 * (1 - smoothstep(0.0, 0.24, d)));
    float under = smoothstep(at - 0.045, at - 0.03, chip) * big * step(0.01, i.extra.z);
    chip = smoothstep(at, at + 0.02, chip) * big * step(0.01, i.extra.z);
    k = lerp(k, k + (1 - k) * 0.55, under * (1 - chip));
    k = lerp(k, c.rgb * float3(0.34, 0.30, 0.36), chip * 0.85);
    float s = (lean - i.extra.y) / 0.17;
    k += (1 - k) * exp(-s * s) * 0.65;
    return float4(saturate(k), c.a * saturate(d * i.rect.z + 0.5) * front);
}

// mode 5, a stroke of marking paint: rect = along (in half widths), across -1..1, how far the brush is past this point, seed; extra = length, dryness of
// the end, opacity of the body
float4 ui_brush(UO i)
{
    float2 p = i.rect.xy;
    float z = i.rect.w, side = p.y < 0 ? 3.0 : 11.0, k = p.x / i.extra.x;
    float hair = ui_n(float2(p.x * 0.16 + z, p.y * 9)) * 0.62 + ui_n(float2(p.x * 0.45, p.y * 23 + z)) * 0.38;
    float edge = 0.97 - 0.20 * ui_n(float2(p.x * 0.55 + z, side)) - 0.09 * ui_n(float2(p.x * 2.6, side + z));
    float body = 1 - smoothstep(edge - 0.05, edge, abs(p.y));
    float dry = max(smoothstep(0.45, 1.0, k) * i.extra.y, (1 - smoothstep(0.0, 1.1, p.x)) * 0.75);
    float a = body * smoothstep(dry * 0.95 - 0.10, dry * 0.95 + 0.04, hair) * smoothstep(0.0, 0.30, i.rect.z - hair * 1.6);
    a = a * smoothstep(0.0, 0.25, p.x + (hair - 0.5)) * (1 - smoothstep(0.985, 1.0, k));
    float3 c = i.col.rgb * (0.84 + 0.34 * hair);
    c = lerp(c, float3(1), 0.22 * smoothstep(edge - 0.30, edge - 0.10, -p.y));
    c *= 1 - 0.30 * smoothstep(edge - 0.34, edge, p.y);
    return float4(saturate(c), i.col.a * a * lerp(i.extra.z, 1.0, smoothstep(0.55, 0.8, hair)));
}

// mode 4, a blow from one side (moments.rs): rect = place on the ring (+y = where it came from, 1 = the ring), strength, age 0..1; extra = half angle,
// thickness, seed, kind
float4 ui_over(float4 d, float3 c, float a)
{
    a = saturate(a);
    float o = a + d.a * (1 - a);
    return float4((c * a + d.rgb * d.a * (1 - a)) / max(o, 1e-4), o);
}
// broken glass: x = how near the crack between two pieces, y = what this piece is like
float2 ui_glass(float2 p)
{
    float2 i = floor(p);
    float a = 9, b = 9, id = 0;
    for (int y = -1; y <= 1; y++)
    {
        for (int x = -1; x <= 1; x++)
        {
            int2 k = int2(i) + int2(x, y);
            float2 q = i + float2(x, y) + 0.12 + 0.76 * float2(ui_h(k), ui_h(k + int2(57, 113))) - p;
            float d = abs(q.x) * 0.55 + length(q);
            if (d < a)
            {
                b = a;
                a = d;
                id = ui_h(k + int2(211, 37));
            }
            else
                b = min(b, d);
        }
    }
    return float2(b - a, id);
}

// What the parts of a blow share.
struct Blow
{
    float ang, r, s, st, age, z; // angle and distance on the ring, 0..1 to the ends, strength, age, seed
    float x, wide, away;
    float3 c, deep, hot;
    float grain;
    float kind;
};

// kinds 1 and 2: the shield, cracked or gone
float4 blow_glass(Blow b, float4 o)
{
    bool gone = b.kind > 1.5;
    float2 g = ui_glass(float2(b.ang * (gone ? 9.5 : 13.0) + b.z, b.x * (gone ? 1.55 : 2.1) - b.age * (gone ? 1.5 : 0.35)));
    float gap = 0.05 + b.age * (gone ? 0.45 : 0.22);
    float on = step(b.away * (gone ? 0.26 : 0.42) + b.s * b.s * 0.55 + b.age * 0.62, 0.25 + g.y * 0.85);
    on = on * smoothstep(gap, gap + 0.05, g.x) * smoothstep(-0.20, -0.06, b.x);
    float dark = 0.58 * b.wide * b.wide * b.st * smoothstep(-0.10, 0.10, b.x) * exp(-b.away * (gone ? 0.9 : 1.1)) * (1 - b.age);
    o = ui_over(o, b.c * float3(0.06, 0.20, 0.34), dark);
    o = ui_over(o, lerp(b.c * float3(0.40, 0.66, 0.84), b.hot, 0.10 + 0.55 * g.y * b.wide), on * (0.66 + 0.30 * g.y) * b.wide);
    return ui_over(o, b.hot, on * (1 - smoothstep(gap + 0.05, gap + 0.15, g.x)) * b.wide * (1 - b.age * 0.6));
}

// a broad soft body, whole in the middle; towards the ends it frays into strands that run along the blow
float4 blow_body(Blow b, float4 o)
{
    float ang = b.ang, z = b.z, s = b.s, st = b.st, age = b.age, x = b.x, wide = b.wide;
    float torn = smoothstep(0.22, 0.92, s + age * 0.35), n = ui_n(float2(ang * 7.0 + z, age * 1.6));
    float reach = (0.75 + 1.5 * n) * (0.35 + 0.65 * wide) * (0.70 + 0.40 * st), far = b.away / max(reach, 0.02);
    float strand = ui_n(float2(x * 7.5 + z, ang * 3.2 + z)) * 0.55 + ui_n(float2(x * 19 + z * 2, ang * 6.5)) * 0.45;
    float hold = smoothstep(torn * 0.82 - 0.10, torn * 0.82 + 0.10, strand + 0.02);
    float a = exp(-far * far * 1.7) * smoothstep(-0.34, 0.06, x + (b.grain - 0.5) * 0.10) * hold * smoothstep(0.0, 0.34, wide);
    a = a * (0.86 + 0.28 * (b.grain - 0.5)) * (1 - age * 0.55);
    float3 lit = lerp(b.c, b.hot, 0.55 * (1 - smoothstep(0.0, 0.45, far)) * wide * (1 - age));
    o = ui_over(o, lerp(lit, b.deep, smoothstep(0.35, 1.5, far + 0.35 * s)), a * 0.95);
    // sparks of it leave outwards, few and quick
    float lean = ang * 34 + z * 3, tip = ui_n(float2(lean, 7));
    tip = smoothstep(0.66, 0.92, tip);
    float fly = b.away - reach * (0.55 + 1.5 * age);
    float spark = tip * smoothstep(-0.55, -0.10, fly) * (1 - smoothstep(0.0, 0.16, fly)) * wide * wide * st * (1 - age) * 0.75;
    return ui_over(o, lerp(b.c, b.hot, 0.35), spark);
}

float4 ui_blow(UO i)
{
    Blow b;
    float2 q = i.rect.xy;
    b.r = length(q);
    b.ang = atan2(q.x, q.y);
    b.s = abs(b.ang) / i.extra.x;
    b.st = i.rect.z;
    b.age = i.rect.w;
    b.z = i.extra.z;
    b.kind = i.extra.w;
    if (b.s > 1.0)
        return float4(0);
    b.x = (b.r - 1) / i.extra.y;
    b.wide = 1 - b.s * b.s;
    b.away = max(b.x, 0.0);
    bool gust = b.kind > 2.5 && b.kind < 3.5;
    if (gust)
    {
        float2 d = q / max(b.r, 0.001);
        b.wide = smoothstep(0.42, 0.74, ui_n(d * 2.6 + b.z + b.age * float2(1.3, -0.9)) * 0.7 + ui_n(d.yx * 5.7 + b.z) * 0.3);
        b.wide = b.wide * smoothstep(0.02, 0.35, 3.14159 - abs(b.ang));
        b.s = sqrt(max(1 - b.wide, 0.0));
    }
    b.c = i.col.rgb;
    b.deep = b.c * float3(0.46, 0.24, 0.34);
    b.hot = lerp(b.c, float3(1, 0.96, 0.86), 0.90);
    b.grain = ui_n(float2(b.ang * 26 + b.z, b.r * 21));
    // heat in the air, wide and without an edge
    float fade = b.x < 0 ? exp(-b.x * b.x * 16) : exp(-b.x * 0.85);
    float heat = 0.62 * b.st * b.wide * b.wide * fade * (1 - b.age) * (0.80 + 0.4 * b.grain);
    float4 o = ui_over(float4(0), lerp(b.deep, b.c, b.wide * 0.7), heat);
    if (b.kind > 0.5 && b.kind < 2.5)
        o = blow_glass(b, o);
    else
        o = blow_body(b, o);
    // the edge itself: a hair at the ends, white hot only along its middle line
    float w = (0.05 + 0.24 * b.wide * b.wide * b.st) * (0.80 + 0.4 * ui_n(float2(b.ang * 5 + b.z * 5, 3)));
    float y = b.x - w * 0.45, m = abs(y) / w;
    float e = (1 - smoothstep(0.15, 1.0, m)) * smoothstep(0.10, 0.62, b.wide) * (b.kind > 3.5 ? 0.12 : gust ? 0.38 : 1.0);
    float glow = saturate(1.25 - m * 1.5) * saturate(b.wide * 1.35 - b.age * 1.7 - 0.12 + b.st * 0.2);
    o = ui_over(o, lerp(b.c, b.hot, glow), e * (1 - b.age * 0.9));
    o.a *= i.col.a;
    return o;
}

[shader("fragment")]
float4 ui_fs(UO i) : SV_Target0
{
    float4 c = i.col;
    if (i.mode == 0)
    {
        float d = ui_box(i.rect.xy, i.rect.zw, i.extra.x, i.extra.w);
        if (i.extra.y > 0)
            d = abs(d + i.extra.y * 0.5) - i.extra.y * 0.5;
        c.a *= ui_cover(d, i.extra.z);
        return c;
    }
    if (i.mode == 4)
        return ui_blow(i);
    if (i.mode == 5)
        return ui_brush(i);
    float4 t = tex.Sample(s_lin, i.uv);
    if (i.mode == 3)
        return ui_type(i, t.r);
    if (i.mode == 1)
    {
        float range = max(i.rect.z, 1e-3), fill = saturate((t.r - 0.5) * range + 0.5) * c.a, o = 0;
        if (i.extra.w > 0)
            o = smoothstep(0.5 - i.rect.x - max(i.rect.w, 1 / range), 0.5 - i.rect.x + 0.5 / range, t.r) * i.extra.w;
        float a = fill + (1 - fill) * o;
        return float4((c.rgb * fill + i.extra.rgb * (1 - fill) * o) / max(a, 1e-4), a);
    }
    c *= t;
    if (i.rect.z > 0)
        c.a *= ui_cover(ui_box(i.rect.xy, i.rect.zw, i.extra.x, i.extra.w), 1);
    return c;
}
