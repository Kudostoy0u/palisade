// Amortised cloud dome: hemi-octahedral map, rgb = in-scattered light, a = transmittance. Renderer crossfades completed maps.
// Staged light compiles this file a second time with STAGED. By day the colours stay fixed numbers in the source: read from the frame constants,
// or even behind a function constant, they round differently, the eye adaptation carries that over the picture, and a tenth of all pixels changes by 1 of 255.
#ifdef STAGED
#define CLOUD_SUN F.cloud_sun.xyz
#define CLOUD_LOW F.cloud_low.xyz
#define CLOUD_TOP F.cloud_top.xyz
#else
#define CLOUD_SUN float3(1.0, 0.922, 0.775)
#define CLOUD_LOW float3(0.40, 0.515, 0.71)
#define CLOUD_TOP float3(0.62, 0.75, 0.93)
#endif
struct CloudU { uint2 org; uint2 ext; float time; float dim; float pad0, pad1; };
inline float remap01(float x, float a, float b) { return saturate((x - a) / (b - a)); }
constant float C_BOT = 1500, C_TOP = 2900;
inline float cdens(constant Frame& F, texture2d<half> noise, texture3d<half> vol, float3 p, int detail, float t) {
    float h = (p.y - C_BOT) / (C_TOP - C_BOT); if (h < 0 || h > 1) return 0; float2 w = p.xz + F.wind.xy * t * 6.0; float c = cloud_cover(noise, w); float cov = remap01(c, 0.53, 0.70); if (cov <= 0) return 0;
    // low flat-based bands almost everywhere, a few tall heaps where a second, slower field allows them
    float heap = smoothstep(0.58, 0.70, float(noise.sample(s_rep, w / 17000.0 + 0.71, level(5)).r)); float top = mix(0.30, 1.0, heap * smoothstep(0.25, 0.9, cov)) * (0.55 + 0.45 * smoothstep(0.0, 0.5, cov)); if (h > top) return 0; float hh = h / top;
    float prof = smoothstep(0.0, 0.09, hh) * sqrt(saturate(1 - hh * hh)); float base = sqrt(cov) * prof;
    float3 q = float3(w.x, p.y * 1.25, w.y); float shape = vol.sample(s_rep, q / 3300.0, level(0)).r * 0.60 + vol.sample(s_rep, q / 1700.0 + 0.21, level(0)).r * 0.40; float d = base - (1 - shape) * 0.80; if (d <= -0.12) return 0;
    if (detail < 0) return 1; if (detail > 0) { float e = vol.sample(s_rep, q / 800.0 + 0.3, level(0)).g * 0.52 + vol.sample(s_rep, q / 340.0 + 0.7, level(0)).g * 0.30 + (detail > 1 ? vol.sample(s_rep, q / 140.0, level(0)).g * 0.18 : 0.09f); d += (e - 0.55) * 0.30; } return saturate(d * 4.0);
}
kernel void clouds_cs(uint2 gid [[thread_position_in_grid]], constant Frame& F [[buffer(0)]], constant CloudU& U [[buffer(1)]], texture2d<half> noise [[texture(0)]], texture3d<half> vol [[texture(1)]], texture2d<half, access::write> out [[texture(2)]]) {
    uint2 id = gid + U.org; if (any(gid >= U.ext)) return; float2 e = (float2(id) + 0.5) / U.dim * 2 - 1; float2 t = float2(e.x + e.y, e.x - e.y) * 0.5; float3 d = normalize(float3(t.x, 1 - abs(t.x) - abs(t.y), t.y)); if (d.y < 0.012) { out.write(half4(0, 0, 0, 1), id); return; }
    // curved shell so clouds sink into the horizon haze instead of forming a flat ceiling
    const float Rp = 160000; float b = Rp * d.y; float t0 = -b + sqrt(b * b + C_BOT * (2 * Rp + C_BOT)), t1 = -b + sqrt(b * b + C_TOP * (2 * Rp + C_TOP)); float far = 26000; if (t0 > far) { out.write(half4(0, 0, 0, 1), id); return; } t1 = min(t1, t0 + 5200); 
    const float CO = 130, st = (t1 - t0) / 116; /* through empty air in long steps, through cloud in short ones */ float mu = dot(d, F.sun.xyz); float ph = mix(0.75, 1.0, saturate(mu * 0.5 + 0.5)) + 1.9 * pow(saturate(mu), 14.0) + 0.6 * pow(saturate(mu), 3.0); float3 col = 0; float T = 1; uint sd = id.x * 1973u + id.y * 9277u + 7u; float jt = hash01(sd) * 0.5; float wd = 0, ws = 0;
    float s = t0, done = t0; int miss = 99; for (int i = 0; i < 190 && s < t1 && T > 0.02; i++) { bool fine = miss < 5; float at = fine ? s + jt * st : s; float3 p = d * at; p.y += (at * at * (1 - d.y * d.y)) / (2 * Rp); float den = cdens(F, noise, vol, p, fine ? 2 : -1, U.time);
        if (!fine) { if (den > 0) { s = max(done, s - CO); miss = 0; } else s += CO; continue; } s += st; done = s; if (den <= 0) { miss++; continue; } miss = 0; float od = 0; float ls = 26; float3 lp = p; for (int k = 0; k < 5; k++) { lp += F.sun.xyz * ls; od += cdens(F, noise, vol, lp, k < 2 ? 1 : 0, U.time) * ls; ls *= 1.55; }
        float h = (p.y - C_BOT) / (C_TOP - C_BOT); float beer = exp(-od * 0.0120), soft = exp(-od * 0.0022) * 0.55; float powd = 1 - 0.55 * exp(-den * 9.0); float L = max(beer, soft) * powd; float3 sun = CLOUD_SUN * 1.42 * L * ph; float3 amb = mix(CLOUD_LOW, CLOUD_TOP, smoothstep(0.0, 0.55, h)) * 0.80;
        float ext = den * 0.030 * st; float a = 1 - exp(-ext); col += (sun + amb) * a * T; wd += at * a * T; ws += a * T; T *= 1 - a; }
    if (ws > 0) { float dist = wd / ws; float hz = exp(-dist * 0.00012) * smoothstep(0.012, 0.075, d.y); col = mix(sky_grad(F, d) * (1 - T), col, hz); }
    out.write(half4(half3(col * 0.92), half(T)), id);
}
