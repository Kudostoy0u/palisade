// Water: sea, lakes and rivers, drawn over the composited scene, which it bends and tints.
#include "common.slang"

[[vk::constant_id(8)]] const bool W_PLAIN = false; // no mirrored clouds, no fine glitter

struct WatU
{
    float4 rect; // centre xz, half xz
    float4 lvl;  // level, ocean?
};

// Mirror of HullU in hulls.rs: open boats near the camera and the shape of their planks.
struct HullU
{
    uint4 count;
    M4 to_boat[8];
    float along[14];
    float up[6];
    float half_width[14 * 6]; // [station][height]
};
static const float HULL_RAIL = 0.83, HULL_PLANK = 0.02; // pal_core::hull RAIL, PLANK

BUFFER(1) StructuredBuffer<WatU> waters AT_T(1);
BUFFER(3) StructuredBuffer<HullU> hulls AT_T(3);
BUFFER(2) StructuredBuffer<float> heights AT_T(2);
TEXTURE(0) Texture2D<half4> col AT_T(0);
TEXTURE(1) Texture2D<float> dt AT_T(1); // depth of the opaque scene
TEXTURE(3) Texture2D<half4> noise AT_T(3);
TEXTURE(4) Texture2D<half4> cloud AT_T(4);
TEXTURE(5) DepthTexture2DArray sm AT_T(5);
TEXTURE(6) Texture2D<half4> wnm AT_T(6);

struct WV
{
    float4 pos : SV_Position;
    float3 wp : WP;
    nointerpolation float oc : OCEAN;
};
struct TOut
{
    Out4 c : SV_Target0;
    Out1 react : SV_Target1;
};
static const float2 CORNER[6] = {{-1, -1}, {-1, 1}, {1, 1}, {-1, -1}, {1, 1}, {1, -1}};

[shader("vertex")]
WV water_vs(uint vid: SV_VulkanVertexID, uint iid: SV_VulkanInstanceID)
{
    WV o;
    WatU w = waters[iid];
    float2 c = w.rect.xy;
    if (w.lvl.y > 0.5)
        c = F.cam.xz;
    o.wp = float3(c.x + CORNER[vid].x * w.rect.z, w.lvl.x, c.y + CORNER[vid].y * w.rect.w);
    o.oc = w.lvl.y;
    o.pos = F.vp * float4(o.wp, 1);
    return o;
}

float2 wslope(float2 p, float t, float2 dx, float2 dy)
{
    float2 s = 0;
    s += (float2(wnm.SampleGrad(s_rep, p * 0.021 + float2(0.011, 0.007) * t, dx * 0.021, dy * 0.021).ba) - 0.5) * 0.75;
    s += (float2(wnm.SampleGrad(s_rep, p.yx * 0.057 - float2(0.013, 0.019) * t, dx.yx * 0.057, dy.yx * 0.057).ab) - 0.5) * 0.65;
    s += (float2(wnm.SampleGrad(s_rep, p * 0.19 + float2(-0.031, 0.027) * t, dx * 0.19, dy * 0.19).ba) - 0.5) * 0.42;
    return s;
}

// From the air single waves are too small to see. What is left of them there: gusts draw darker, rougher patches along the wind, and below
// the sun the many small slopes add up to a path of light. Both fade in between these distances (metres).
static const float2 SEA_FAR = float2(50, 300);
static const float2 GUST_WIDE = float2(0.0009, 0.0031), GUST_FINE = float2(0.0046, 0.0170); // patches per metre, along and across the wind
static const float GUST_TILT = 0.34, GUST_DARK = 0.30, SUN_PATH = 0.34;                     // mirrors higher sky; darkens; light of the path
static const float2 PATH_WIDTH = float2(0.010, 0.034);                                      // spread of the slopes, calm and in a gust
static const float HORIZON_SOFT = 24.0;                                                     // larger = narrower haze above the horizon
static const float CAP_TILE = 0.0137; // picks among the white caps, so that they do not repeat like a wallpaper
struct Sea
{
    float afar, gust, caps;
};
// Metres along and across the wind w.
float2 downwind(float2 w, float2 p) { return float2(dot(w, p), w.x * p.y - w.y * p.x); }
Sea sea_from_afar(float2 p, float2 dx, float2 dy, float dist, float t, bool open)
{
    Sea o;
    o.afar = 0;
    o.gust = 0.5;
    o.caps = 0;
    if (!open)
        return o;
    o.afar = smoothstep(SEA_FAR.x, SEA_FAR.y, dist);
    float2 w = F.wind.xy * rsqrt(max(dot(F.wind.xy, F.wind.xy), 1e-4));
    float2 q = downwind(w, p), qx = downwind(w, dx), qy = downwind(w, dy);
    float a = noise.SampleGrad(s_rep, q * GUST_WIDE - float2(t * 0.0007, 0), qx * GUST_WIDE, qy * GUST_WIDE).r;
    float b = noise.SampleGrad(s_rep, q * GUST_FINE - float2(t * 0.0030, 0), qx * GUST_FINE, qy * GUST_FINE).g;
    o.gust = smoothstep(0.34, 0.66, a * 0.55 + b * 0.45);
    float pick = noise.SampleGrad(s_rep, q * CAP_TILE, qx * CAP_TILE, qy * CAP_TILE).r;
    o.caps = smoothstep(0.25, 0.80, o.gust) * smoothstep(0.47, 0.58, pick);
    return o;
}

// The sky seen in the mirror direction, with clouds.
float3 mirrored(float3 n, float3 v, float dist, Sea sea)
{
    float3 r = reflect(-v, n);
    r.y = abs(r.y) + 0.02 + sea.afar * GUST_TILT * (0.35 + 0.65 * sea.gust);
    r = normalize(r);
    float3 env = sky_grad(r);
    if (!W_PLAIN)
    {
        float3 ax = abs(r);
        float2 cu = float2(r.x + r.z, r.x - r.z) / (ax.x + ax.y + ax.z) * 0.5 + 0.5;
        half4 cl = cloud.SampleLevel(s_lin, cu, 0);
        env = lerp(env, env * float(cl.a) + float3(cl.rgb), lerp(1.0, 0.22, smoothstep(120.0, 900.0, dist)));
    }
    if (F.fog.w > 0)
        env = lerp(env, SQUALL_FOG * (1.4 * F.near.z), F.fog.w);
    return env;
}

// Sparks of the path: about as large as this many pixels at every distance. A pattern of fixed size blurs to a grey veil far away.
static const float SPARK_PIXELS = 72.0, SPARK_LIGHT = 4.0; // one repeat of the noise, about 12 sparks across
float sun_sparks(float2 p, float2 dx, float2 dy, float t)
{
    float size = log2(SPARK_PIXELS * sqrt(max(length(dx) * length(dy), 1e-6))), whole = floor(size);
    float2 q = p / exp2(whole), drift = float2(0.021, -0.013) * t;
    float2 n = float2(noise.SampleLevel(s_rep, q + drift, 1.5).g, noise.SampleLevel(s_rep, q * 0.5 - drift.yx, 1.5).g);
    float2 lit = smoothstep(float2(0.55), float2(0.68), n);
    return lerp(lit.x, lit.y, size - whole);
}
// Close by the sun lies on the water as a bright path; from the air the waves are too small to see, so it breaks up into sparks and the water keeps its colour.
static const float2 GLINT_FAR = float2(40, 220);
// Foam where the sea runs out on the sand. Depths in metres of water over the ground, so the line is narrow on a flat beach too.
static const float WASH_MID = 0.045, WASH_REACH = 0.075; // the edge of the last wave moves between these, up and down the beach
static const float WASH_LINE = 0.011, WASH_LACE = 0.075; // the line itself, and the torn lace it leaves behind on the sea side
// Far land is drawn with large triangles that dip below the water: from this distance on, water over dry ground is left out.
static const float2 FAR_LAND = float2(60, 110);
float wash_foam(float depth, float t, float fine, float broad)
{
    float edge = WASH_MID + WASH_REACH * sin(t * 0.55 + broad * 9.0);
    float rim = 1 - smoothstep(WASH_LINE * 0.4, WASH_LINE, abs(depth - edge));
    float behind = saturate((depth - edge) / WASH_LACE);
    float lace = 0;
    if (depth > edge)
        lace = (1 - behind) * smoothstep(0.50, 0.66, fine);
    return max(rim * smoothstep(0.36, 0.52, fine), lace * 0.7) * step(0.004, edge);
}

static const float RING_FAR = 0.0035; // foam around things standing in the water: metres it grows per metre of distance
// Shoreline bands, the last wave on the sand, and sparse whitecaps. `deep` = water over the ground, below 0 on dry land; `px_m` = metres a pixel covers.
float foam_at(WV i, float t, float dist, float vert, float vert0, float deep, float fn, float fn2, float px_m, float caps)
{
    float gd = max(deep, 0.0);
    float band = sin(gd * 5.2 - t * 1.25 + fn2 * 7.0) * 0.5 + 0.5;
    float stands = saturate((gd - vert0 - 0.04) / 0.08); // 1 where something stands in the water, 0 over bare ground
    float shore = 0.85 * smoothstep(0.55, 1.0, band) * saturate(1 - gd / 1.15) * smoothstep(0.14, 0.40, gd);
    shore = max(shore, 0.95 * stands * saturate(1 - vert0 / (0.05 + 0.10 * fn + RING_FAR * min(dist, 250.0))));
    float wash = wash_foam(deep, t, fn, fn2) * smoothstep(0.006, 0.02, fwidth(gd) / max(px_m, 1e-5)); // a level floor would flash all at once
    float foam = max(smoothstep(0.30, 0.62, shore * (0.5 + 1.1 * (1 - fn * 1.6))), wash) * step(0.5, i.oc); // standing water inland has no foam
    if (i.oc > 0.5)
    {
        float cap = caps * 0.75 * smoothstep(0.60, 0.74, fn2 + (1 - fn) * 0.12) * smoothfall(0.18, 0.42, fn);
        foam += cap * smoothstep(3.0, 9.0, vert) * saturate(1 - dist / 420);
    }
    return saturate(foam) * saturate(1.15 - dist / 700);
}

// Mirror of pal_core::hull::inside, for a point of the world.
bool in_hull(float3 wp)
{
    for (uint i = 0; i < hulls[0].count.x; i++)
    {
        float3 q = (hulls[0].to_boat[i] * float4(wp, 1)).xyz;
        if (q.y < hulls[0].up[0] || q.y > HULL_RAIL || q.z < hulls[0].along[0] || q.z > hulls[0].along[13])
            continue;
        int s = 0, l = 0;
        while (s < 12 && q.z >= hulls[0].along[s + 1])
            s++;
        while (l < 4 && q.y >= hulls[0].up[l + 1])
            l++;
        float a = saturate((q.z - hulls[0].along[s]) / (hulls[0].along[s + 1] - hulls[0].along[s]));
        float u = saturate((q.y - hulls[0].up[l]) / (hulls[0].up[l + 1] - hulls[0].up[l]));
        int k = s * 6 + l;
        float w = lerp(lerp(hulls[0].half_width[k], hulls[0].half_width[k + 1], u), lerp(hulls[0].half_width[k + 6], hulls[0].half_width[k + 7], u), a);
        if (abs(q.x) < w - HULL_PLANK)
            return true;
    }
    return false;
}

[shader("fragment")]
TOut water_fs(WV i)
{
    if (in_hull(i.wp))
        discard;
    float3 wp = i.wp;
    float3 vv = wp - F.cam.xyz;
    float dist = length(vv);
    float3 v = -vv / dist;
    float t = F.cam.w;
    float2 dx = ddx(wp.xz), dy = ddy(wp.xz);
    float flat_ = 1 / (1 + dist * 0.0045);
    float2 sl = wslope(wp.xz, t, dx, dy) * lerp(0.34, 1.0, flat_) * 0.62;
    float3 n = normalize(float3(-sl.x, 1, -sl.y));
    bool under = F.cam.y < wp.y;
    if (under)
        n = -n;

    // the scene behind the surface, bent by the waves; pos.w is 1 / depth
    int3 px = int3(int2(i.pos.xy), 0);
    float2 uv = i.pos.xy * F.size.zw;
    float zw = 1 / i.pos.w;
    float zs0 = F.sun.w / max(dt.Load(px).r, 1e-6);
    float dep0 = max(zs0 - zw, 0.0);
    float2 off = sl * saturate(dep0 * 0.35) * 0.55 / (1 + dist * 0.06) * float2(1, 1.6);
    float2 uv2 = clamp(uv + off, F.size.zw, 1 - F.size.zw);
    float2 au = F.size.xy * F.alloc.zw;
    float zs = F.sun.w / max(dt.Sample(s_pt, uv2 * au).r, 1e-6);
    if (zs < zw)
    {
        uv2 = uv;
        zs = zs0;
    }
    float3 scene = float3(col.Sample(s_lin, min(uv2 * au, au - F.alloc.zw)).rgb);
    float thick = max(zs - zw, 0.0) * dist / zw;
    if (zs > 5e4)
        thick = 400;
    float vert = thick * abs(v.y);
    float vert0 = dep0 * dist / zw * abs(v.y);

    float sh = shadow_at(sm, wp, float3(0, 1, 0), 1, ign(i.pos.xy, F.jit.w), 4) * cloud_shadow(noise, wp);
    float3 absb = exp(-float3(0.42, 0.105, 0.075) * (thick * 0.55 + vert * 0.7));
    float dz = smoothstep(0.6, 11.0, vert);
    float3 body = lerp(float3(0.030, 0.40, 0.42), float3(0.010, 0.135, 0.265), dz) * (0.35 + 0.65 * sh) * 0.92 * F.near.z;
    float3 c = scene * absb + body * (1 - absb);
    // subsurface glow through wave faces
    c += float3(0.02, 0.26, 0.23) * saturate(sl.x * F.sun.x * 2 + sl.y * F.sun.z * 2 + 0.05) * (1 - dz * 0.6) * sh * 0.5 * F.near.z;
    float ndv = saturate(dot(n, v));
    float fr = 0.02 + 0.98 * pow(1 - ndv, 5.0) * lerp(1.0, 0.72, saturate(dist / 900));
    Sea sea = sea_from_afar(wp.xz, dx, dy, dist, t, i.oc > 0.5);
    if (under)
        sea.afar = 0;
    float3 env = mirrored(n, v, dist, sea);
    if (under)
        fr = 0.1;
    c = lerp(c, env, fr);
    c *= 1 + sea.afar * GUST_DARK * (0.45 - sea.gust);

    float2 s2 = 0;
    if (!W_PLAIN)
        s2 = (float2(wnm.Sample(s_rep, wp.xz * 0.43 + t * float2(0.05, -0.04)).ba) - 0.5) * 0.5;
    float3 ng = normalize(float3(-sl.x * 1.3 - s2.x, 1, -sl.y * 1.3 - s2.y));
    float3 h = normalize(v + F.sun.xyz);
    float2 gl = float2(pow(saturate(dot(ng, h)), 420.0), pow(saturate(dot(n, h)), 60.0));
    float path = SUN_PATH * sea.afar * exp(-dot(h.xz, h.xz) / max(h.y * h.y, 1e-3) / (2 * lerp(PATH_WIDTH.x, PATH_WIDTH.y, sea.gust)));
    float fn = noise.Sample(s_rep, wp.xz * 0.16 + sl * 0.12 + t * 0.012).g;
    float fn2 = noise.Sample(s_rep, wp.xz * 0.045 - t * 0.004).r;
    float far = smoothstep(GLINT_FAR.x, GLINT_FAR.y, dist);
    float sparks = gl.x * lerp(9.0, 3.0 * smoothstep(0.54, 0.70, fn), far) + gl.y * lerp(0.20, 0.045, far) * (1 - sea.afar);
    c += F.sun_col.xyz * sh * 0.8 * (sparks + (path > 0.004 ? path * SPARK_LIGHT * sun_sparks(wp.xz, dx, dy, t) : 0));
    // a shore is where the GROUND comes up to the surface; whatever stands or swims in the water only gets a thin line around it
    float deep = vert0;
    if (F.terr.x > -9e4)
        deep = wp.y - hgt_tri(heights, wp.xz);
    float foam = foam_at(i, t, dist, vert, vert0, deep, fn, fn2, length(dx) + length(dy), sea.caps);
    if (!under)
        c = lerp(c, (F.sun_col.xyz * sh * 0.62 + F.amb_sky.xyz * 0.8) * 0.80, foam * 0.88);
    float4 ae = aerial(wp);
    c = c * ae.w + ae.xyz;
    if (i.oc > 0.5)
    {
        // the far sea runs into the colour the sky has at the horizon, no ruled line
        float hb = exp2(-abs(v.y) * HORIZON_SOFT) * smoothstep(400.0, 2200.0, dist) * (1 - F.fog.w);
        c = lerp(c, sky_grad(normalize(float3(-v.x, 0, -v.z))), hb);
    }
    TOut o;
    float edge = smoothstep(0.0, 0.05, vert0) * (1 - smoothstep(0.04, 0.12, -deep) * smoothstep(FAR_LAND.x, FAR_LAND.y, dist));
    o.c = Out4(half4(half3(lerp(float3(col.Load(px).rgb), c, edge)), 1));
    o.react = Out1(0.12h);
    return o;
}
