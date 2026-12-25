// Amortised cloud dome: hemi-octahedral map, rgb = in-scattered light, a = transmittance. The renderer crossfades completed maps.
#include "written.slang"
[[vk::image_format("rgba16f")]] WRITTEN(2) WTexture2D<half4> dst;
#include "common.slang"

struct CloudU
{
    uint2 org;
    uint2 ext;
    float time;
    float dim;
    float pad0, pad1;
};
BUFFER(1) ConstantBuffer<CloudU> U AT_B(1);
TEXTURE(0) Texture2D<half4> noise AT_T(0);
TEXTURE(1) Texture3D<half4> vol AT_T(1);

// Staged light. By day the colours stay fixed numbers, as in sky.metal, which says why.
[[vk::constant_id(10)]] const bool STAGED = false;

static const float C_BOT = 1500, C_TOP = 2900;

float remap01(float x, float a, float b) { return saturate((x - a) / (b - a)); }
half2 puffs(float3 p) { return vol.SampleLevel(s_rep, p, 0).rg; } // r = shapes, g = their frayed edges

// Density 0..1 at a point. `detail`: below 0 only says whether there is any cloud, 0 to 2 fray its edges more and more.
float cdens(float3 p, int detail, float t)
{
    float h = (p.y - C_BOT) / (C_TOP - C_BOT);
    if (h < 0 || h > 1)
        return 0;
    float2 w = p.xz + F.wind.xy * t * 6.0;
    float cov = remap01(cloud_cover(noise, w), 0.53, 0.70);
    if (cov <= 0)
        return 0;
    // low flat-based bands almost everywhere, a few tall heaps where a second, slower field allows them
    float heap = smoothstep(0.58, 0.70, float(noise.SampleLevel(s_rep, w / 17000.0 + 0.71, 5).r));
    float top = lerp(0.30, 1.0, heap * smoothstep(0.25, 0.9, cov)) * (0.55 + 0.45 * smoothstep(0.0, 0.5, cov));
    if (h > top)
        return 0;
    float hh = h / top;
    float prof = smoothstep(0.0, 0.09, hh) * sqrt(saturate(1 - hh * hh));
    float base = sqrt(cov) * prof;
    float3 q = float3(w.x, p.y * 1.25, w.y);
    float shape = float(puffs(q / 3300.0).r) * 0.60 + float(puffs(q / 1700.0 + 0.21).r) * 0.40;
    float d = base - (1 - shape) * 0.80;
    if (d <= -0.12)
        return 0;
    if (detail < 0)
        return 1;
    if (detail > 0)
    {
        float e = float(puffs(q / 800.0 + 0.3).g) * 0.52 + float(puffs(q / 340.0 + 0.7).g) * 0.30;
        if (detail > 1)
            e += float(puffs(q / 140.0).g) * 0.18;
        else
            e += 0.09;
        d += (e - 0.55) * 0.30;
    }
    return saturate(d * 4.0);
}

[numthreads(8, 8, 1)]
[shader("compute")]
void clouds_cs(uint2 gid: SV_DispatchThreadID)
{
    uint2 id = gid + U.org;
    if (any(gid >= U.ext))
        return;
    float2 e = (float2(id) + 0.5) / U.dim * 2 - 1;
    float2 t = float2(e.x + e.y, e.x - e.y) * 0.5;
    float3 d = normalize(float3(t.x, 1 - abs(t.x) - abs(t.y), t.y));
    if (d.y < 0.012)
    {
        dst.Store(id, half4(0, 0, 0, 1));
        return;
    }
    // curved shell so clouds sink into the horizon haze instead of forming a flat ceiling
    const float Rp = 160000;
    float b = Rp * d.y;
    float t0 = -b + sqrt(b * b + C_BOT * (2 * Rp + C_BOT)), t1 = -b + sqrt(b * b + C_TOP * (2 * Rp + C_TOP));
    float far = 26000;
    if (t0 > far)
    {
        dst.Store(id, half4(0, 0, 0, 1));
        return;
    }
    t1 = min(t1, t0 + 5200);
    const float CO = 130, st = (t1 - t0) / 116; // through empty air in long steps, through cloud in short ones
    float mu = dot(d, F.sun.xyz);
    float ph = lerp(0.75, 1.0, saturate(mu * 0.5 + 0.5)) + 1.9 * pow(saturate(mu), 14.0) + 0.6 * pow(saturate(mu), 3.0);
    float3 col = 0;
    float T = 1;
    uint sd = id.x * 1973u + id.y * 9277u + 7u;
    float jt = hash01(sd) * 0.5;
    float wd = 0, ws = 0;
    float s = t0, done = t0;
    int miss = 99;
    for (int i = 0; i < 190 && s < t1 && T > 0.02; i++)
    {
        bool fine = miss < 5;
        float at = fine ? s + jt * st : s;
        float3 p = d * at;
        p.y += (at * at * (1 - d.y * d.y)) / (2 * Rp);
        float den = cdens(p, fine ? 2 : -1, U.time);
        if (!fine)
        {
            if (den > 0)
            {
                s = max(done, s - CO);
                miss = 0;
            }
            else
                s += CO;
            continue;
        }
        s += st;
        done = s;
        if (den <= 0)
        {
            miss++;
            continue;
        }
        miss = 0;
        // light that reaches this point from the sun
        float od = 0;
        float ls = 26;
        float3 lp = p;
        for (int k = 0; k < 5; k++)
        {
            lp += F.sun.xyz * ls;
            od += cdens(lp, k < 2 ? 1 : 0, U.time) * ls;
            ls *= 1.55;
        }
        float h = (p.y - C_BOT) / (C_TOP - C_BOT);
        float beer = exp(-od * 0.0120), soft = exp(-od * 0.0022) * 0.55;
        float powd = 1 - 0.55 * exp(-den * 9.0);
        float L = max(beer, soft) * powd;
        float3 sun = (STAGED ? F.cloud_sun.xyz : float3(1.0, 0.922, 0.775)) * 1.42 * L * ph;
        float3 low = STAGED ? F.cloud_low.xyz : float3(0.40, 0.515, 0.71), top = STAGED ? F.cloud_top.xyz : float3(0.62, 0.75, 0.93);
        float3 amb = lerp(low, top, smoothstep(0.0, 0.55, h)) * 0.80;
        float ext = den * 0.030 * st;
        float a = 1 - exp(-ext);
        col += (sun + amb) * a * T;
        wd += at * a * T;
        ws += a * T;
        T *= 1 - a;
    }
    if (ws > 0)
    {
        float dist = wd / ws;
        float hz = exp(-dist * 0.00012) * smoothstep(0.012, 0.075, d.y);
        col = lerp(sky_grad(d) * (1 - T), col, hz);
    }
    dst.Store(id, half4(half3(col * 0.92), half(T)));
}
