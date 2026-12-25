// The transparent pass, apart from water: composite of the opaque scene with its ambient occlusion, the Squall, particles.
#include "common.slang"

struct Part
{
    float px, py, pz;
    float size;
    float4 col;
    float sx, sy, sz; // stretch
    float rot;
    uint sprite;
    float add, lit, soft;
};

BUFFER(1) StructuredBuffer<Part> parts AT_T(1);
BUFFER(2) StructuredBuffer<float> heights AT_T(2);
TEXTURE(0) Texture2D<half4> col AT_T(0);
TEXTURE(1) Texture2D<float> dt AT_T(1); // depth of the opaque scene
TEXTURE(2) Texture2D<half4> ao AT_T(2); // comp_fs
TEXTURE(2) Texture2D<half4> atlas AT_T(2); // part_fs
TEXTURE(3) Texture2D<half4> noise AT_T(3);
TEXTURE(5) DepthTexture2DArray sm AT_T(5);

struct TOut
{
    Out4 c : SV_Target0;
    Out1 react : SV_Target1;
};

// ---- composite ----
// Occlusion was worked out at half size: four neighbours, weighed by how well their depth fits.
float ao_at(float2 pos, float z)
{
    float2 hp = pos * 0.5 - 0.5;
    int2 b = int2(floor(hp));
    float2 f = hp - float2(b);
    int2 mx = int2(F.size.xy * 0.5) - 1;
    float s = 0, w = 0;
    for (int i = 0; i < 4; i++)
    {
        int2 o = int2(i & 1, i >> 1);
        half2 q = ao.Load(int3(clamp(b + o, 0, mx), 0)).rg;
        float k = (o.x != 0 ? f.x : 1 - f.x) * (o.y != 0 ? f.y : 1 - f.y) + 0.02;
        k *= 1 / (0.01 + abs(float(q.g) - z) / z * 8);
        s += float(q.r) * k;
        w += k;
    }
    return s / max(w, 1e-5);
}

[shader("fragment")]
TOut comp_fs(Quad i)
{
    int3 p = int3(int2(i.pos.xy), 0);
    half4 c = col.Load(p);
    float d = dt.Load(p).r;
    float a = 1;
    if (d > 0)
        a = ao_at(i.pos.xy, F.sun.w / d);
    a = lerp(1.0, a * a * 0.6 + a * 0.4, F.misc.z);
    float amb = c.a;
    float3 m = float3(1 - amb * (1 - a));
    m = lerp(m, float3(1), float3(0.02, 0.04, 0.13) * (1 - a));
    m *= lerp(1.0, 0.86 + 0.14 * a, F.misc.z);
    TOut o;
    o.c = Out4(half4(half3(float3(c.rgb) * m), 1));
    o.react = 0;
    return o;
}

// ---- the Squall ----
struct StormV
{
    float4 pos : SV_Position;
    float3 wp : WP;
    float u : ROUND;
};
static const float SQ_H = 340;
static const uint2 STRIP[6] = {{0, 0}, {1, 0}, {1, 1}, {0, 0}, {1, 1}, {0, 1}};

[shader("vertex")]
StormV storm_vs(uint vid: SV_VulkanVertexID)
{
    uint q = vid / 6, k = vid % 6;
    uint2 c = STRIP[k];
    float a = float(q + c.x) / 192.0 * 6.2831853;
    float y = c.y != 0 ? SQ_H : -30.0;
    StormV o;
    float R = F.storm.z - (c.y != 0 ? min(55.0, F.storm.z * 0.25) : 0.0); // the top leans over the players
    o.wp = float3(F.storm.x + cos(a) * R, y, F.storm.y + sin(a) * R);
    o.u = a * F.storm.z;
    o.pos = F.vp * float4(o.wp, 1);
    return o;
}

// Weather, not a wall: hanging rain shafts in front of slow rolling cloud, thin enough to see the land through, gone by the top, with a coral
// front where it meets the ground. Every pattern picks its mip from the pixel footprint, so the far side stays soft instead of turning to gravel.
float sqn(float2 p, float2 f, float2 o, float pw, float soft, int ch)
{
    float l = max(log2(max(pw * f.x * 512.0, 1.0)), soft);
    return noise.SampleLevel(s_rep, p * f + o, l)[ch];
}
// Rounded half away from zero, as in Metal.
float near_int(float x) { return floor(x + 0.5); }
// Waves per metre nearest to 1 / P that close the ring without a seam.
float kx(float per, float P) { return max(near_int(per / P), 1.0) / per; }

// The place on the wall that a pixel shows.
struct Wall
{
    float2 p, par; // metres round the ring and up; shift per metre of depth behind the front
    float per, pw; // length of the ring, metres per pixel
    float dist, hy, y; // to the camera, above the ground, above the sea
    float t;
};
// What rolling cloud and rain look like there.
struct Cloud
{
    float bank, relief, c2, top, fall, rain;
};

Cloud roll(Wall W)
{
    Cloud o;
    float2 p = W.p, par = W.par;
    float per = W.per, pw = W.pw, t = W.t;
    // rolling cloud: two very large layers at different depths
    float2 p1 = p + par * 25.0, p2 = p + par * 120.0;
    float c1 = sqn(p1, float2(kx(per, 1500.0), 1 / 1100.0), float2(t * 0.0042, -t * 0.0050), pw, 2.0, 0);
    float c2 = sqn(p2, float2(kx(per, 900.0), 1 / 820.0), float2(-t * 0.0075, -t * 0.0095) + 0.37, pw, 2.0, 2);
    float c3 = sqn(p1, float2(kx(per, 420.0), 1 / 330.0), float2(t * 0.011, -t * 0.019), pw, 2.0, 0);
    o.c2 = c2;
    o.bank = c1 * 0.46 + c2 * 0.34 + c3 * 0.20;
    float below = sqn(p1 - float2(0, 26), float2(kx(per, 1500.0), 1 / 1100.0), float2(t * 0.0042, -t * 0.0050), pw, 2.0, 0);
    o.relief = clamp((c1 - below) * 5.5 + (c3 - 0.5) * 0.9, -0.6, 0.8);
    o.top = 185 + 230 * sqn(float2(p.x, 0), float2(kx(per, 1900.0), 0), float2(t * 0.0030, 0.63), pw, 2.0, 0);
    float hv = saturate(W.y / SQ_H);
    o.fall = 1 - smoothstep(0.42, 1.0, (W.y - (o.bank - 0.5) * 270) / o.top);
    o.fall *= smoothfall(0.86, 1.0, hv);
    // rain: broad shafts that hold their place, fine streaks racing down inside them at two depths
    float s1 = sqn(p, float2(kx(per, 760.0), 1 / 5200.0), float2(t * 0.0052, t * 0.004), pw, 1.0, 2);
    float s2 = sqn(p + par * 70.0, float2(kx(per, 430.0), 1 / 4200.0), float2(-t * 0.0065, t * 0.006) + 0.5, pw, 1.0, 2);
    float2 sl = float2(p.y * 0.16, 0);
    float r1 = sqn(p + sl, float2(kx(per, 150.0), 1 / 1500.0), float2(0, t * 0.21), pw, 0.0, 3);
    float r2 = sqn(p + par * 32.0 + sl * 0.7, float2(kx(per, 230.0), 1 / 1900.0), float2(0.4, t * 0.15), pw, 0.0, 3);
    float shaft = smoothstep(0.38, 0.66, s1) * 0.6 + smoothstep(0.40, 0.68, s2) * 0.4;
    o.rain = shaft * (0.55 + 0.9 * smoothstep(0.42, 0.66, r1) * 0.6 + 0.9 * smoothstep(0.42, 0.66, r2) * 0.4);
    return o;
}

// sheet lightning deep inside the cloud: a slow swell of light, never a line
float sheet_light(Wall W, float c2)
{
    uint fl = uint(W.t * 0.9);
    float ph = frac(W.t * 0.9);
    float fx = hash01(fl);
    float fd = abs(frac(W.p.x / W.per - fx + 0.5) - 0.5) * W.per;
    float s = exp(-fd * fd / 26000.0) * exp(-ph * 5.0) * (0.6 + 0.4 * sin(ph * 60));
    return s * smoothstep(0.35, 0.65, c2) * smoothstep(20.0, 90.0, W.hy);
}

// rare forked bolt, only near enough to read as one
void forked_bolt(Wall W, float top, inout float3 c, inout float a)
{
    float t = W.t;
    float sf = near_int(W.per / 140) / W.per;
    float sx = W.p.x * sf;
    float sec = floor(sx);
    uint hs = uint(int(sec) + 4096) * 9781u + uint(t * 5.0) * 6271u;
    float on = step(0.978, hash01(hs)) * smoothfall(260.0, 620.0, W.dist);
    if (on <= 0)
        return;
    float jag = (float(noise.SampleLevel(s_rep, float2(sec * 0.37 + 0.1, W.p.y * 0.006 + floor(t * 5.0) * 0.13), 0).b) - 0.5) * 0.36;
    jag += (float(noise.SampleLevel(s_rep, float2(sec * 0.71, W.p.y * 0.031), 0).a) - 0.5) * 0.06;
    float bx = abs(frac(sx) - 0.5 - jag) / sf;
    float bolt = exp(-bx * 1.1 / max(1.0, W.pw * 1.5)) + 0.12 * exp(-bx * 0.05);
    c += float3(1.0, 0.62, 0.46) * bolt * on * smoothfall(top * 0.4, top * 0.8, W.hy) * 5.0;
    a = saturate(a + bolt * on * 0.4);
}

[shader("fragment")]
TOut storm_fs(StormV i)
{
    float t = F.cam.w;
    float3 vv = i.wp - F.cam.xyz;
    float dist = max(length(vv), 1e-3);
    float3 dir = vv / dist;
    float R = max(F.storm.z, 1.0);
    float2 rd = normalize(i.wp.xz - F.storm.xy + 1e-4);
    float2 tg = float2(-rd.y, rd.x);
    Wall W;
    W.t = t;
    W.dist = dist;
    W.y = i.wp.y;
    W.per = 6.2831853 * R;
    W.p = float2(atan2(rd.y, rd.x) * R, i.wp.y);
    W.pw = dist * 2 * length(F.cam_u.xyz) / F.size.y;
    float dn = max(abs(dot(dir.xz, rd)), 0.28);
    W.par = float2(dot(dir.xz, tg), dir.y) / dn;
    float g = 0;
    if (F.terr.x > -9e4)
        g = max(hgt_tri(heights, i.wp.xz), 0.0);
    float hy = i.wp.y - g;
    W.hy = hy;
    Cloud k = roll(W);

    float up = smoothstep(10.0, 210.0, hy);
    float3 c = lerp(float3(0.082, 0.104, 0.158), float3(0.032, 0.041, 0.072), up) * (1 + 0.95 * k.relief + 0.9 * (k.bank - 0.5));
    c += float3(0.20, 0.21, 0.22) * smoothstep(0.15, 0.8, k.relief) * (0.35 + 0.65 * up); // sunlit shoulders of the bank
    c = lerp(c, float3(0.19, 0.235, 0.31), saturate(k.rain * 0.62) * (1 - 0.7 * up));
    c *= F.near.z;
    float a = k.fall * saturate(lerp(0.80, 0.965, smoothstep(0.34, 0.58, k.bank)) + 0.14 * k.rain - 0.05);
    a = lerp(a, a * 0.80, smoothfall(8.0, 60.0, dist));
    float3 coral = float3(1.0, 0.147, 0.069);
    c += float3(1.0, 0.44, 0.30) * sheet_light(W, k.c2) * 0.55;
    forked_bolt(W, k.top, c, a);
    // the front: a bright coral line that hugs the ground, with torn light licking up from it
    float lick = sqn(W.p, float2(kx(W.per, 95.0), 1 / 260.0), float2(t * 0.02, -t * 0.16), W.pw, 0.0, 0);
    float ew = max(0.28, W.pw * 1.3);
    float core = exp(-max(hy, 0.0) / ew * 0.8);
    float glow = exp(-max(hy, 0.0) / (1.6 + dist * 0.010 + 3.2 * smoothstep(0.42, 0.70, lick)));
    c = lerp(c, coral * 1.3, glow * 0.62) + (coral * 1.5 + float3(0.9, 0.50, 0.26)) * core * 1.1;
    a = saturate(max(a, max(core, glow * 0.80)));
    a *= smoothstep(0.0, 5.0, dist) * 0.92 + 0.08;
    float4 ae = aerial(i.wp);
    ae.w = lerp(ae.w, 1.0, 0.55 + 0.30 * core);
    c = c * ae.w + ae.xyz * 0.45 * (1 - core);
    TOut o;
    o.c = Out4(half4(half3(c * a), half(a)));
    o.react = Out1(0.5h);
    return o;
}

// ---- particles ----
struct PVO
{
    float4 pos : SV_Position;
    float2 uv : UV;
    Var4 col : COL;
    Var add : ADD;
    nointerpolation float soft : SOFT;
};
static const float2 SPRITE[6] = {{-1, -1}, {1, -1}, {1, 1}, {-1, -1}, {1, 1}, {-1, 1}};

[shader("vertex")]
PVO part_vs(uint vid: SV_VulkanVertexID, uint iid: SV_VulkanInstanceID)
{
    Part p = parts[iid];
    float2 c = SPRITE[vid];
    float3 pos = float3(p.px, p.py, p.pz), st = float3(p.sx, p.sy, p.sz);
    float l2 = dot(st, st);
    float3 r = normalize(F.cam_r.xyz), u = normalize(F.cam_u.xyz);
    float3 wp;
    if (l2 > 1e-8)
    {
        float3 to = normalize(pos - F.cam.xyz);
        float3 d = st / sqrt(l2);
        float3 s = cross(d, to);
        float sl = length(s);
        if (sl > 1e-4)
            s = s / sl;
        else
            s = r;
        wp = pos + s * c.x * p.size * 0.5 + st * 0.5 * c.y + d * p.size * 0.5 * c.y;
    }
    else
    {
        float ca = cos(p.rot), sa = sin(p.rot);
        wp = pos + (r * (c.x * ca - c.y * sa) + u * (c.x * sa + c.y * ca)) * p.size * 0.5;
    }
    PVO o;
    o.pos = F.vp * float4(wp, 1);
    o.uv = (float2(p.sprite % 8, (p.sprite / 8) % 8) + clamp(float2(c.x, -c.y) * 0.5 + 0.5, 0.012, 0.988)) / 8;
    float3 col = p.col.xyz;
    if (p.lit > 0)
    {
        float sh = shadow_at(sm, pos, F.sun.xyz, 1, 0.5, 2) * cloud_shadow(noise, pos);
        float3 L = F.sun_col.xyz * sh * (0.42 + 0.22 * c.y * u.y) + F.amb_sky.xyz * 0.85;
        col = lerp(col, col * L, p.lit);
    }
    float4 ae = aerial(pos);
    col = col * ae.w + ae.xyz * (1 - p.add);
    o.col = Var4(half4(half3(col), half(p.col.w)));
    o.add = Var(half(p.add));
    o.soft = p.soft;
    return o;
}

[shader("fragment")]
TOut part_fs(PVO i)
{
    half4 t = atlas.Sample(s_lin, i.uv);
    half4 tint = half4(i.col);
    float a = t.a * tint.a;
    // pos.w is 1 / depth
    if (i.soft > 0)
    {
        float zs = F.sun.w / max(dt.Load(int3(int2(i.pos.xy), 0)).r, 1e-6);
        a *= saturate((zs - 1 / i.pos.w) / i.soft);
    }
    a *= saturate((1 / i.pos.w - 0.15) * 3.0);
    TOut o;
    half3 c = t.rgb * tint.rgb * half(a);
    o.c = Out4(half4(c, half(a) * (1.0h - half(i.add))));
    o.react = Out1(half(saturate(a * 1.5)));
    return o;
}
