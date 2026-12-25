// CDLOD terrain: the ground patch, its shadow, and splat shading of eight layers.
// Precision follows Metal's rules: a half vector times a float scalar is computed in half, two scalars in float. The casts below spell that out.
#include "common.slang"

struct Node
{
    float2 o;    // world origin
    float cell;  // cell size, metres
    float range; // morph end distance, metres
};

// Vertex stage
BUFFER(1) StructuredBuffer<Node> nodes AT_T(1);
BUFFER(2) StructuredBuffer<float> heights AT_T(2);
BUFFER(8) ConstantBuffer<M4> shadow_vp AT_B(8);
// Fragment stage
BUFFER(1) StructuredBuffer<MatU> mats AT_T(1);
TEXTURE(0) Texture2DArray<half4> albT AT_T(0);
TEXTURE(1) Texture2DArray<half4> nrmT AT_T(1);
TEXTURE(2) Texture2D<half4> noise AT_T(2);
TEXTURE(4) Texture2D<half4> nmap AT_T(4);
TEXTURE(5) Texture2D<half4> spA AT_T(5);
TEXTURE(6) Texture2D<half4> spB AT_T(6);
TEXTURE(7) Texture2D<half4> tintT AT_T(7);

struct TV
{
    float4 pos : SV_Position;
    float3 wp : WP;
    float3 prev : PREV;
};
static const int PATCH = 32;

// How far a corner has slid to the next coarser grid. A piece can reach beyond the end of its range, to where its coarser neighbour
// already slides on to the grid after that; its corners must then follow, or thin cracks open between the two.
float slide(float3 p, float range)
{
    return saturate((distance(p, F.cam.xyz) / range - 0.72) / 0.22);
}

// Position of a patch corner; towards the end of the node's range odd corners slide onto the next coarser grid.
float3 tpos(uint vid, Node nd)
{
    int2 g = int2(vid % uint(PATCH + 1), vid / uint(PATCH + 1));
    int2 e = g - (g & 1);
    float2 xz = nd.o + float2(g) * nd.cell;
    int st = max(int(nd.cell * F.terr.z + 0.5), 1);
    int2 b = int2((nd.o - F.terr.xy) * F.terr.z + 0.5);
    float2 hi = F.terr.xy + (F.terr.w - 1) / F.terr.z;
    float3 p = float3(xz.x, hgt(heights, b + g * st), xz.y);
    float m = slide(p, nd.range);
    if (m > 0)
    {
        float3 q = float3(nd.o.x + e.x * nd.cell, hgt(heights, b + e * st), nd.o.y + e.y * nd.cell);
        float n = slide(q, nd.range * 2);
        if (n > 0)
        {
            int2 c = g - (g & 3);
            q = lerp(q, float3(nd.o.x + c.x * nd.cell, hgt(heights, b + c * st), nd.o.y + c.y * nd.cell), n);
        }
        p = lerp(p, q, m);
    }
    p.xz = min(p.xz, hi);
    return p;
}

[shader("vertex")]
TV terrain_vs(uint vid: SV_VulkanVertexID, uint iid: SV_VulkanInstanceID)
{
    TV o;
    o.wp = tpos(vid, nodes[iid]);
    o.pos = F.vp * float4(o.wp, 1);
    o.prev = (F.prev_vp * float4(o.wp, 1)).xyw;
    return o;
}

struct TS
{
    float4 pos : SV_Position;
};

[shader("vertex")]
TS terrain_shadow_vs(uint vid: SV_VulkanVertexID, uint iid: SV_VulkanInstanceID)
{
    TS o;
    o.pos = shadow_vp * float4(tpos(vid, nodes[iid]), 1);
    return o;
}

// ---- splat layers ----
static const uint LAYER[8] = {1, 2, 3, 4, 5, 6, 8, 9}; // Mat indices of the splat layers
static const float LTILE[8] = {4.0, 4.0, 3.0, 4.0, 6.0, 5.0, 4.0, 4.0};
static const float LROUGH[8] = {0.92, 0.95, 0.95, 0.93, 0.80, 0.62, 0.85, 0.95};

struct Lay
{
    half4 a;
    half4 n;
};
Lay lay(float2 uv, uint L, float2 dx, float2 dy)
{
    Lay r;
    r.a = albT.SampleGrad(s_ground, float3(uv, L), dx, dy);
    r.n = nrmT.SampleGrad(s_ground, float3(uv, L), dx, dy);
    r.n.xy = r.n.xy * 2.0h - 1.0h;
    return r;
}

// Two rotated copies at unrelated scales, cross-faded by `t`: hides the repeat without ever sliding the texture with distance.
Lay lay2(float2 uv, uint L, float2 dx, float2 dy, float t)
{
    Lay r;
    r.a = 0;
    r.n = 0;
    if (t < 0.98)
    {
        r = lay(uv, L, dx, dy);
        r.a *= half(1 - t);
        r.n *= half(1 - t);
    }
    if (t > 0.02)
    {
        Lay q = lay(turn(0.81, 0.586, uv) * 0.29, L, turn(0.81, 0.586, dx) * 0.29, turn(0.81, 0.586, dy) * 0.29);
        q.n.xy = half2(q.n.x * 0.81h + q.n.y * 0.586h, -q.n.x * 0.586h + q.n.y * 0.81h);
        r.a += q.a * half(t);
        r.n += q.n * half(t);
    }
    return r;
}

// What the layers add up to, each times its weight `tw`.
struct Sum
{
    half3 alb;
    half2 nn;
    half rough, lao;
    float tw;
    half3 rock_n;
    float snow_w;
};

// triplanar on steep rock
void steep_rock(inout Sum o, float3 wp, half3 N, float weight, float s, uint L, float mb, float t, half4 nl)
{
    float3 b = pow(abs(float3(N)), float3(5.0));
    b /= b.x + b.y + b.z;
    float3 dX = ddx(wp) * mb, dY = ddy(wp) * mb;
    half4 a = 0, n = 0;
    half3 rn = 0;
    if (b.x > 0.02)
    {
        Lay q = lay2(float2(wp.z, -wp.y) * s, L, float2(dX.z, -dX.y) * s, float2(dY.z, -dY.y) * s, t);
        a += q.a * half(b.x);
        n += q.n * half(b.x);
        rn += half3(0, -q.n.y, q.n.x) * half(b.x);
    }
    if (b.z > 0.02)
    {
        Lay q = lay2(float2(wp.x, -wp.y) * s, L, float2(dX.x, -dX.y) * s, float2(dY.x, -dY.y) * s, t);
        a += q.a * half(b.z);
        n += q.n * half(b.z);
        rn += half3(q.n.x, -q.n.y, 0) * half(b.z);
    }
    if (b.y > 0.02)
    {
        Lay q = lay2(wp.xz * s, L, dX.xz * s, dY.xz * s, t);
        a += q.a * half(b.y);
        n += q.n * half(b.y);
        rn += half3(q.n.x, 0, q.n.y) * half(b.y);
    }
    half strata = noise.Sample(s_rep, float2(wp.y * 0.055 + float(nl.r) * 0.35, 0.37)).r;
    a.rgb *= half(0.80 + 0.42 * float(strata)) * lerp(half3(1.06h, 0.99h, 0.93h), half3(0.95h, 0.98h, 1.05h), half3(strata));
    float bw = weight * exp(float(a.a) * 5.0);
    o.rock_n += rn * half(bw);
    o.alb += a.rgb * half(bw);
    o.rough += half(float(n.z) * bw);
    o.lao += half(float(n.a) * bw);
    o.tw += bw;
}

// snow: grey enough to hold form, wind-packed drifts, blue in the hollows
void snow(float3 wp, inout half3 c, inout half2 bn)
{
    float2 at = float2(wp.x * 0.031 + wp.z * 0.012, wp.z * 0.0085 - wp.x * 0.004);
    half dr = noise.Sample(s_rep, at).r;
    half dr2 = noise.Sample(s_rep, at + float2(0.016, 0.006)).r;
    half gr = (dr - dr2) * 3.2h;
    bn += half2(gr, gr * 0.4h);
    c = c * half3(0.60h, 0.645h, 0.72h) * (0.84h + 0.30h * dr);
}

// glints only on the sun side of the view, and only close up
half3 glints(float3 wp, half3 n, float dist)
{
    float3 vd = normalize(wp - F.cam.xyz);
    float ns = pow(saturate(dot(reflect(vd, float3(n)), F.sun.xyz)), 24.0);
    if (ns <= 0.01)
        return 0;
    half h = noise.SampleLevel(s_rep, wp.xz * 2.3, 0).a * noise.SampleLevel(s_rep, wp.zx * 3.1 + F.cam.x * 0.02, 0).a;
    return half3(1.0h, 0.96h, 0.86h) * half(smoothstep(0.42, 0.52, float(h)) * ns * smoothfall(8.0, 38.0, dist) * 5.0);
}

// Rock lies where the map of pal_world (terrain.rs `material`) puts it. Only walls are always rock, blending in from 55 to 64 degrees: every other ground is
// stretched into streaks there. Off switch: false, then everything above about 41 degrees is rock again.
static const bool ROCK_BY_MAP = true;
// Sand the waves have just left: a narrow, dark, smooth strip with an uneven upper edge. Heights in metres above the sea.
static const float SOAK_FULL = 0.05, SOAK_END = 0.26, SOAK_WOBBLE = 0.24, SOAK_DARK = 0.34;
half soaked(float y, half blot)
{
    return half(1 - smoothstep(SOAK_FULL, SOAK_END, y + (float(blot) - 0.5) * SOAK_WOBBLE)) * half(smoothstep(-0.9, -0.05, y));
}
[shader("fragment")]
GB terrain_fs(TV i)
{
    float3 wp = i.wp;
    float inv = 1 / F.terr.w;
    float2 suv = ((wp.xz - F.terr.xy) * F.terr.z + 0.5) * inv;
    float dist = length(wp - F.cam.xyz);
    half4 nz = noise.Sample(s_rep, wp.xz * 0.045), nl = noise.Sample(s_rep, wp.xz * 0.0061);
    half3 g = nmap.Sample(s_lin, suv).xyz * 2.0h - 1.0h;
    half3 N = normalize(g);
    half ao = nmap.Sample(s_lin, suv).a;
    float2 wob = (float2(nz.rb) - 0.5) * 0.9 * inv;
    half4 sa = spA.Sample(s_lin, suv + wob), sb = spB.Sample(s_lin, suv + wob * 0.6);
    half4 tint = tintT.Sample(s_lin, suv);
    float w[8] = {float(sa.x), float(sa.y), float(sa.z), float(sa.w), float(sb.x), float(sb.y), float(sb.z), float(sb.w)};
    float slope = float(1.0h - N.y);
    float cliff = smoothstep(0.24, 0.40, slope + (float(nz.r) - 0.5) * 0.12);
    if (ROCK_BY_MAP)
        cliff = smoothstep(0.42, 0.56, slope + (float(nz.r) - 0.5) * 0.08);
    for (int k = 0; k < 8; k++)
    {
        if (k != 4)
            w[k] *= 1 - cliff;
    }
    w[4] = max(w[4], cliff);
    float2 dx = ddx(wp.xz), dy = ddy(wp.xz);
    float mb = exp2(F.jit.z);
    dx *= mb;
    dy *= mb;
    float far = smoothstep(28.0, 130.0, dist);
    float brk = smoothstep(0.42, 0.62, float(nl.b) * 0.6 + float(nz.r) * 0.4);
    float t = max(brk * 0.55, far);
    Tone tone = grass_tone(noise, wp.xz);
    float dry = w[0] * 0.40 * float(tone.dry);
    dry -= w[1] * 0.20;
    w[0] -= dry;
    w[1] += dry;

    Sum o;
    o.alb = 0;
    o.nn = 0;
    o.rough = 0;
    o.lao = 0;
    o.tw = 0;
    o.rock_n = 0;
    o.snow_w = 0;
    for (int k = 0; k < 8; k++)
    {
        if (w[k] < 0.02)
            continue;
        uint L = mats[LAYER[k]].slot & 127;
        float s = 1 / LTILE[k];
        if (k == 4 && slope > 0.12)
        {
            steep_rock(o, wp, N, w[k], s, L, mb, t, nl);
            continue;
        }
        Lay r = lay2(wp.xz * s, L, dx * s, dy * s, t);
        half2 bn = r.n.xy;
        float bw = w[k] * exp(float(r.a.a) * (k == 6 ? 2.0 : 5.0));
        half3 c = r.a.rgb;
        if (k < 2)
        {
            c *= tone.c;
            if (MEADOW)
                c *= lerp(half3(1.15h, 1.05h, 0.87h), half3(0.82h, 0.94h, 0.87h), half3(thick(nz.r, tone.mid)));
        }
        if (k == 3)
        {
            float wet = smoothfall(0.15, 1.1, wp.y + (float(nz.r) - 0.5) * 0.5);
            half soak = soaked(wp.y, nz.b);
            c *= half(1 - 0.30 * wet) * (1 - half3(half(SOAK_DARK * 0.85), half(SOAK_DARK), half(SOAK_DARK * 1.15)) * soak);
            r.n.z *= half(1 - 0.55 * wet) * (1 - 0.35h * soak);
            bn *= 1 - 0.5h * soak;
        }
        if (k == 5)
        {
            snow(wp, c, bn);
            o.snow_w = bw;
        }
        o.alb += c * half(bw);
        o.nn += bn * half(bw);
        o.rough += r.n.z * half(bw) * half(LROUGH[k] / 0.9);
        o.lao += r.n.a * half(bw);
        o.tw += bw;
    }

    float it = 1 / max(o.tw, 1e-4);
    half3 alb = o.alb * half(it);
    half2 nn = o.nn * half(it);
    half rough = half(float(o.rough) * it);
    half lao = half(float(o.lao) * it);
    alb *= tint.rgb * 1.9922h;
    half nk = half(1 - 0.45 * far - 0.35 * smoothstep(200.0, 700.0, dist));
    half3 pale = half3(dot(alb, half3(0.3h, 0.6h, 0.1h))) * half3(0.96h, 0.98h, 1.06h);
    alb = lerp(alb, pale, half3(half(0.22 * smoothstep(250.0, 900.0, dist))));
    half3 n = normalize(N + half3(nn.x, 0, nn.y) * nk + o.rock_n * half(it));
    if (wp.y < 0)
    {
        float dp = saturate(-wp.y * 0.12);
        alb *= half3(half(1 - 0.5 * dp), half(1 - 0.2 * dp), half(1 - 0.15 * dp));
    }
    half3 gl = 0;
    if (o.snow_w * it > 0.4)
        gl = glints(wp, n, dist);
    GB b;
    b.hdr = Out4(half4(gl, 0));
    b.alb = Out4(half4(alb, ao * lerp(0.5h, 1.0h, lao)));
    b.nrm = Out4(half4(oct_enc(n), saturate(rough), 0));
    b.misc = Out4(half4(0, 0.5h, 0.25h, 0));
    b.mot = Out2(motion(i.pos.xy, i.prev));
    b.depth = i.pos.z;
    return b;
}
