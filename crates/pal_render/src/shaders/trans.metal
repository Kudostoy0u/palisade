// Second pass: AO composite of the opaque scene, then water, storm wall, particles.
struct TOut { half4 c [[color(0)]]; half react [[color(1)]]; };
vertex FsQ fs_vs(uint v [[vertex_id]]) { FsQ o; o.uv = float2((v << 1) & 2, v & 2); o.pos = float4(o.uv.x * 2 - 1, 1 - o.uv.y * 2, 0, 1); return o; }
fragment TOut comp_fs(FsQ in [[stage_in]], constant Frame& F [[buffer(0)]], texture2d<half> col [[texture(0)]], texture2d<float> dt [[texture(1)]], texture2d<half> ao [[texture(2)]]) {
    uint2 p = uint2(in.pos.xy); half4 c = col.read(p); float d = dt.read(p).r; float a = 1; if (d > 0) { float z = F.sun.w / d; float2 hp = in.pos.xy * 0.5 - 0.5; int2 b = int2(floor(hp)); float2 f = hp - float2(b); int2 mx = int2(F.size.xy * 0.5) - 1; float s = 0, w = 0; for (int i = 0; i < 4; i++) { int2 o = int2(i & 1, i >> 1); half2 q = ao.read(uint2(clamp(b + o, 0, mx))).rg; float k = (o.x ? f.x : 1 - f.x) * (o.y ? f.y : 1 - f.y) + 0.02; k *= 1 / (0.01 + abs(q.g - z) / z * 8); s += q.r * k; w += k; } a = s / max(w, 1e-5); }
    a = mix(1.0, a * a * 0.6 + a * 0.4, F.misc.z); float amb = c.a; float3 m = float3(1 - amb * (1 - a)); m = mix(m, float3(1), float3(0.02, 0.04, 0.13) * (1 - a)); m *= mix(1.0, 0.86 + 0.14 * a, F.misc.z); TOut o; o.c = half4(half3(float3(c.rgb) * m), 1); o.react = 0; return o;
}
// ---- water ----
struct WatU { float4 rect; float4 lvl; };       // centre xz, half xz ; level, ocean?
struct WV { float4 pos [[position]]; float3 wp; float oc [[flat]]; };
vertex WV water_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame& F [[buffer(0)]], const device WatU* W [[buffer(1)]]) { const float2 q[6] = { {-1,-1}, {-1,1}, {1,1}, {-1,-1}, {1,1}, {1,-1} }; WV o; WatU w = W[iid]; float2 c = w.rect.xy; if (w.lvl.y > 0.5) c = F.cam.xz; o.wp = float3(c.x + q[vid].x * w.rect.z, w.lvl.x, c.y + q[vid].y * w.rect.w); o.oc = w.lvl.y; o.pos = F.vp * float4(o.wp, 1); return o; }
inline float2 wslope(texture2d<half> n, float2 p, float t, float2 dx, float2 dy) { float2 s = 0; s += (float2(n.sample(s_rep, p * 0.021 + float2(0.011, 0.007) * t, gradient2d(dx * 0.021, dy * 0.021)).ba) - 0.5) * 0.75; s += (float2(n.sample(s_rep, p.yx * 0.057 - float2(0.013, 0.019) * t, gradient2d(dx.yx * 0.057, dy.yx * 0.057)).ab) - 0.5) * 0.65; s += (float2(n.sample(s_rep, p * 0.19 + float2(-0.031, 0.027) * t, gradient2d(dx * 0.19, dy * 0.19)).ba) - 0.5) * 0.42; return s; }
constant bool W_PLAIN_ [[function_constant(8)]]; constant bool W_PLAIN = is_function_constant_defined(W_PLAIN_) && W_PLAIN_; // no mirrored clouds, no fine glitter
// Mirror of HullU in hulls.rs: open boats near the camera and the shape of their planks.
struct HullU { uint4 count; float4x4 to_boat[8]; float along[14]; float up[6]; float half_width[14][6]; };
constant float HULL_RAIL = 0.83, HULL_PLANK = 0.02; // pal_core::hull RAIL, PLANK
// Mirror of pal_core::hull::inside, for a point of the world.
inline bool in_hull(constant HullU& B, float3 wp) {
    for (uint i = 0; i < B.count.x; i++) {
        float3 q = (B.to_boat[i] * float4(wp, 1)).xyz;
        if (q.y < B.up[0] || q.y > HULL_RAIL || q.z < B.along[0] || q.z > B.along[13]) continue;
        int s = 0, l = 0;
        while (s < 12 && q.z >= B.along[s + 1]) s++;
        while (l < 4 && q.y >= B.up[l + 1]) l++;
        float a = saturate((q.z - B.along[s]) / (B.along[s + 1] - B.along[s])), u = saturate((q.y - B.up[l]) / (B.up[l + 1] - B.up[l]));
        float w = mix(mix(B.half_width[s][l], B.half_width[s][l + 1], u), mix(B.half_width[s + 1][l], B.half_width[s + 1][l + 1], u), a);
        if (abs(q.x) < w - HULL_PLANK) return true;
    }
    return false;
}
// Close by the sun lies on the water as a bright path; from the air the waves are too small to see, so it breaks up into sparks and the water keeps its colour.
constant float2 GLINT_FAR = float2(40, 220);
// Foam where the sea runs out on the sand. Depths in metres of water over the ground, so the line is narrow on a flat beach too.
constant float WASH_MID = 0.045, WASH_REACH = 0.075;  // the edge of the last wave moves between these, up and down the beach
constant float WASH_LINE = 0.011, WASH_LACE = 0.075;  // the line itself, and the torn lace it leaves behind on the sea side
// Far land is drawn with large triangles that dip below the water: from this distance on, water over dry ground is left out.
constant float2 FAR_LAND = float2(60, 110);
// From the air single waves are too small to see. What is left of them there: gusts draw darker, rougher patches along the wind, and below
// the sun the many small slopes add up to a path of light. Both fade in between these distances (metres).
constant float2 SEA_FAR = float2(50, 300);
constant float2 GUST_WIDE = float2(0.0009, 0.0031), GUST_FINE = float2(0.0046, 0.0170); // patches per metre, along and across the wind
constant float GUST_TILT = 0.34, GUST_DARK = 0.30, SUN_PATH = 0.34;                     // mirrors higher sky; darkens; light of the path
constant float2 PATH_WIDTH = float2(0.010, 0.034);                                      // spread of the slopes, calm and in a gust
constant float HORIZON_SOFT = 24.0;                                                     // larger = narrower haze above the horizon
constant float CAP_TILE = 0.0137;                                                       // picks among the white caps, so that they do not repeat like a wallpaper
// Sparks of the path: about as large as this many pixels at every distance. A pattern of fixed size blurs to a grey veil far away.
constant float SPARK_PIXELS = 72.0, SPARK_LIGHT = 4.0; // one repeat of the noise, about 12 sparks across
inline float sun_sparks(texture2d<half> noise, float2 p, float2 dx, float2 dy, float t) {
    float step = log2(SPARK_PIXELS * sqrt(max(length(dx) * length(dy), 1e-6))), whole = floor(step); float2 q = p / exp2(whole), drift = float2(0.021, -0.013) * t;
    float2 n = float2(noise.sample(s_rep, q + drift, level(1.5)).g, noise.sample(s_rep, q * 0.5 - drift.yx, level(1.5)).g);
    float2 lit = smoothstep(float2(0.55), float2(0.68), n); return mix(lit.x, lit.y, step - whole);
}
struct Sea { float afar, gust, caps; };
inline Sea sea_from_afar(texture2d<half> noise, constant Frame& F, float2 p, float2 dx, float2 dy, float dist, float t, bool open) {
    Sea o; o.afar = smoothstep(SEA_FAR.x, SEA_FAR.y, dist); o.gust = 0.5; o.caps = 0; if (!open) { o.afar = 0; return o; }
    float2 w = F.wind.xy * rsqrt(max(dot(F.wind.xy, F.wind.xy), 1e-4)); float2x2 R = float2x2(w.x, -w.y, w.y, w.x); float2 q = R * p, qx = R * dx, qy = R * dy;
    float a = noise.sample(s_rep, q * GUST_WIDE - float2(t * 0.0007, 0), gradient2d(qx * GUST_WIDE, qy * GUST_WIDE)).r;
    float b = noise.sample(s_rep, q * GUST_FINE - float2(t * 0.0030, 0), gradient2d(qx * GUST_FINE, qy * GUST_FINE)).g;
    o.gust = smoothstep(0.34, 0.66, a * 0.55 + b * 0.45);
    o.caps = smoothstep(0.25, 0.80, o.gust) * smoothstep(0.47, 0.58, float(noise.sample(s_rep, q * CAP_TILE, gradient2d(qx * CAP_TILE, qy * CAP_TILE)).r)); return o;
}
inline float wash_foam(float depth, float t, float fine, float broad) {
    float edge = WASH_MID + WASH_REACH * sin(t * 0.55 + broad * 9.0);
    float line = 1 - smoothstep(WASH_LINE * 0.4, WASH_LINE, abs(depth - edge));
    float behind = saturate((depth - edge) / WASH_LACE);
    float lace = depth > edge ? (1 - behind) * smoothstep(0.50, 0.66, fine) : 0;
    return max(line * smoothstep(0.36, 0.52, fine), lace * 0.7) * step(0.004, edge);
}
constant float RING_FAR = 0.0035; // foam around things standing in the water: metres it grows per metre of distance
fragment TOut water_fs(WV in [[stage_in]], constant Frame& F [[buffer(0)]], texture2d<half> col [[texture(0)]], texture2d<float> dt [[texture(1)]], texture2d<half> noise [[texture(3)]], texture2d<half> cloud [[texture(4)]], depth2d_array<float> sm [[texture(5)]], texture2d<half> wnm [[texture(6)]], const device float* H [[buffer(2)]], constant HullU& hulls [[buffer(3)]]) {
    if (in_hull(hulls, in.wp)) discard_fragment();
    float3 wp = in.wp; float3 vv = wp - F.cam.xyz; float dist = length(vv); float3 v = -vv / dist; float t = F.cam.w; float2 dx = dfdx(wp.xz), dy = dfdy(wp.xz); float flat_ = 1 / (1 + dist * 0.0045); float2 sl = wslope(wnm, wp.xz, t, dx, dy) * mix(0.34, 1.0, flat_) * 0.62; float3 n = normalize(float3(-sl.x, 1, -sl.y)); bool under = F.cam.y < wp.y; if (under) n = -n;
    float2 uv = in.pos.xy * F.size.zw; float zw = 1 / in.pos.w; float zs0 = F.sun.w / max(dt.read(uint2(in.pos.xy)).r, 1e-6); float dep0 = max(zs0 - zw, 0.0); float2 off = sl * saturate(dep0 * 0.35) * 0.55 / (1 + dist * 0.06) * float2(1, 1.6); float2 uv2 = clamp(uv + off, F.size.zw, 1 - F.size.zw); float2 au = F.size.xy * F.alloc.zw; float zs = F.sun.w / max(dt.sample(s_pt, uv2 * au).r, 1e-6); if (zs < zw) { uv2 = uv; zs = zs0; }
    float3 scene = float3(col.sample(s_lin, min(uv2 * au, au - F.alloc.zw)).rgb); float thick = max(zs - zw, 0.0) * dist / zw; if (zs > 5e4) thick = 400; float vert = thick * abs(v.y); float vert0 = dep0 * dist / zw * abs(v.y);
    float sh = shadow_at(F, sm, wp, float3(0, 1, 0), 1, ign(in.pos.xy, F.jit.w), 4) * cloud_shadow(F, noise, wp); float3 absb = exp(-float3(0.42, 0.105, 0.075) * (thick * 0.55 + vert * 0.7)); float dz = smoothstep(0.6, 11.0, vert); float3 body = mix(float3(0.030, 0.40, 0.42), float3(0.010, 0.135, 0.265), dz) * (0.35 + 0.65 * sh) * 0.92 * F.near.z;
    float3 c = scene * absb + body * (1 - absb); // subsurface glow through wave faces
    c += float3(0.02, 0.26, 0.23) * saturate(sl.x * F.sun.x * 2 + sl.y * F.sun.z * 2 + 0.05) * (1 - dz * 0.6) * sh * 0.5 * F.near.z;
    float ndv = saturate(dot(n, v)); float fr = 0.02 + 0.98 * pow(1 - ndv, 5.0) * mix(1.0, 0.72, saturate(dist / 900)); float3 r = reflect(-v, n); Sea sea = sea_from_afar(noise, F, wp.xz, dx, dy, dist, t, in.oc > 0.5); if (under) sea.afar = 0; r.y = abs(r.y) + 0.02 + sea.afar * GUST_TILT * (0.35 + 0.65 * sea.gust); r = normalize(r); float3 env = sky_grad(F, r); float3 ax = abs(r); float2 cu = float2(r.x + r.z, r.x - r.z) / (ax.x + ax.y + ax.z) * 0.5 + 0.5; half4 cl = W_PLAIN ? half4(0, 0, 0, 1) : cloud.sample(s_lin, cu, level(0)); if (!W_PLAIN) env = mix(env, env * float(cl.a) + float3(cl.rgb), mix(1.0, 0.22, smoothstep(120.0, 900.0, dist))); if (F.fog.w > 0) env = mix(env, SQUALL_FOG * (1.4 * F.near.z), F.fog.w);
    if (under) fr = 0.1; c = mix(c, env, fr); c *= 1 + sea.afar * GUST_DARK * (0.45 - sea.gust);
    float2 s2 = W_PLAIN ? float2(0) : (float2(wnm.sample(s_rep, wp.xz * 0.43 + t * float2(0.05, -0.04)).ba) - 0.5) * 0.5; float3 ng = normalize(float3(-sl.x * 1.3 - s2.x, 1, -sl.y * 1.3 - s2.y)); float3 h = normalize(v + F.sun.xyz); float2 gl = float2(pow(saturate(dot(ng, h)), 420.0), pow(saturate(dot(n, h)), 60.0)); /* added below, once the pattern of the sparks is known */ float path = SUN_PATH * sea.afar * exp(-dot(h.xz, h.xz) / max(h.y * h.y, 1e-3) / (2 * mix(PATH_WIDTH.x, PATH_WIDTH.y, sea.gust)));
    // foam: shoreline bands plus sparse whitecaps
    float fn = noise.sample(s_rep, wp.xz * 0.16 + sl * 0.12 + t * 0.012).g; float fn2 = noise.sample(s_rep, wp.xz * 0.045 - t * 0.004).r; float far = smoothstep(GLINT_FAR.x, GLINT_FAR.y, dist); c += F.sun_col.xyz * sh * 0.8 * (gl.x * mix(9.0, 3.0 * smoothstep(0.54, 0.70, fn), far) + gl.y * mix(0.20, 0.045, far) * (1 - sea.afar) + (path > 0.004 ? path * SPARK_LIGHT * sun_sparks(noise, wp.xz, dx, dy, t) : 0)); /* a shore is where the GROUND comes up to the surface; whatever stands or swims in the water only gets a thin line around it */ float deep = F.terr.x > -9e4 ? wp.y - hgt_tri(H, F, wp.xz) : vert0; /* below 0 on dry land */ float gd = max(deep, 0.0); float band = sin(gd * 5.2 - t * 1.25 + fn2 * 7.0) * 0.5 + 0.5; float stands = saturate((gd - vert0 - 0.04) / 0.08); /* 1 where something stands in the water, 0 over bare ground */ float shore = max(0.85 * smoothstep(0.55, 1.0, band) * saturate(1 - gd / 1.15) * smoothstep(0.14, 0.40, gd), 0.95 * stands * saturate(1 - vert0 / (0.05 + 0.10 * fn + RING_FAR * min(dist, 250.0)))); float foam = max(smoothstep(0.30, 0.62, shore * (0.5 + 1.1 * (1 - fn * 1.6))), wash_foam(deep, t, fn, fn2) * smoothstep(0.006, 0.02, fwidth(gd) / max(length(dx) + length(dy), 1e-5)) /* a level floor would flash all at once */) * step(0.5, in.oc); /* standing water inland has no foam */ if (in.oc > 0.5) foam += sea.caps * 0.75 * smoothstep(0.60, 0.74, fn2 + (1 - fn) * 0.12) * smoothstep(0.42, 0.18, fn) * smoothstep(3.0, 9.0, vert) * saturate(1 - dist / 420); foam = saturate(foam) * saturate(1.15 - dist / 700);
    if (!under) c = mix(c, (F.sun_col.xyz * sh * 0.62 + F.amb_sky.xyz * 0.8) * 0.80, foam * 0.88); float4 ae = aerial(F, wp); c = c * ae.w + ae.xyz; if (in.oc > 0.5) { /* the far sea runs into the colour the sky has at the horizon, no ruled line */ float hb = exp2(-abs(v.y) * HORIZON_SOFT) * smoothstep(400.0, 2200.0, dist) * (1 - F.fog.w); c = mix(c, sky_grad(F, normalize(float3(-v.x, 0, -v.z))), hb); } TOut o; float edge = smoothstep(0.0, 0.05, vert0) * (1 - smoothstep(0.04, 0.12, -deep) * smoothstep(FAR_LAND.x, FAR_LAND.y, dist)); o.c = half4(half3(mix(float3(col.read(uint2(in.pos.xy)).rgb), c, edge)), 1); o.react = 0.12; return o;
}
// ---- the Squall ----
struct SV { float4 pos [[position]]; float3 wp; float u; };
constant float SQ_H = 340;
vertex SV storm_vs(uint vid [[vertex_id]], constant Frame& F [[buffer(0)]]) { uint q = vid / 6, k = vid % 6; const uint2 c[6] = { {0,0}, {1,0}, {1,1}, {0,0}, {1,1}, {0,1} }; float a = float(q + c[k].x) / 192.0 * 6.2831853; float y = c[k].y ? SQ_H : -30; SV o; float R = F.storm.z; o.wp = float3(F.storm.x + cos(a) * R, y, F.storm.y + sin(a) * R); o.u = a * F.storm.z; o.pos = F.vp * float4(o.wp, 1); return o; }
// Weather, not a wall: hanging rain shafts in front of slow rolling cloud, thin enough to see the land through, gone by the top, with a coral
// front where it meets the ground. Every pattern picks its mip from the pixel footprint, so the far side stays soft instead of turning to gravel.
inline float sqn(texture2d<half> n, float2 p, float2 f, float2 o, float pw, float soft, int ch) { float l = max(log2(max(pw * f.x * 512.0, 1.0)), soft); return n.sample(s_rep, p * f + o, level(l))[ch]; }
fragment TOut storm_fs(SV in [[stage_in]], constant Frame& F [[buffer(0)]], const device float* H [[buffer(2)]], texture2d<float> dt [[texture(1)]], texture2d<half> noise [[texture(3)]]) {
    float t = F.cam.w; float3 vv = in.wp - F.cam.xyz; float dist = max(length(vv), 1e-3); float3 dir = vv / dist; float R = max(F.storm.z, 1.0); float2 rd = normalize(in.wp.xz - F.storm.xy + 1e-4); float2 tg = float2(-rd.y, rd.x);
    float per = 6.2831853 * R; float2 p = float2(atan2(rd.y, rd.x) * R, in.wp.y); float pw = dist * 2 * length(F.cam_u.xyz) / F.size.y; float dn = max(abs(dot(dir.xz, rd)), 0.28); float2 par = float2(dot(dir.xz, tg), dir.y) / dn; // shift per metre of depth behind the front
    #define KX(P) (max(round(per / (P)), 1.0) / per)
    float g = F.terr.x > -9e4 ? max(hgt_tri(H, F, in.wp.xz), 0.0) : 0.0; float hy = in.wp.y - g;
    // rolling cloud: two very large layers at different depths
    float2 p1 = p + par * 25.0, p2 = p + par * 120.0; float c1 = sqn(noise, p1, float2(KX(1500.0), 1 / 1100.0), float2(t * 0.0042, -t * 0.0050), pw, 2.0, 0), c2 = sqn(noise, p2, float2(KX(900.0), 1 / 820.0), float2(-t * 0.0075, -t * 0.0095) + 0.37, pw, 2.0, 2), c3 = sqn(noise, p1, float2(KX(420.0), 1 / 330.0), float2(t * 0.011, -t * 0.019), pw, 2.0, 0);
    float bank = c1 * 0.46 + c2 * 0.34 + c3 * 0.20; float below = sqn(noise, p1 - float2(0, 26), float2(KX(1500.0), 1 / 1100.0), float2(t * 0.0042, -t * 0.0050), pw, 2.0, 0); float relief = clamp((c1 - below) * 5.5 + (c3 - 0.5) * 0.9, -0.6, 0.8);
    float top = 185 + 230 * sqn(noise, float2(p.x, 0), float2(KX(1900.0), 0), float2(t * 0.0030, 0.63), pw, 2.0, 0); float hv = saturate(in.wp.y / SQ_H); float fall = 1 - smoothstep(0.42, 1.0, (in.wp.y - (bank - 0.5) * 270) / top); fall *= smoothstep(1.0, 0.86, hv);
    // rain: broad shafts that hold their place, fine streaks racing down inside them at two depths
    float s1 = sqn(noise, p, float2(KX(760.0), 1 / 5200.0), float2(t * 0.0052, t * 0.004), pw, 1.0, 2), s2 = sqn(noise, p + par * 70.0, float2(KX(430.0), 1 / 4200.0), float2(-t * 0.0065, t * 0.006) + 0.5, pw, 1.0, 2); float2 sl = float2(p.y * 0.16, 0);
    float r1 = sqn(noise, p + sl, float2(KX(150.0), 1 / 1500.0), float2(0, t * 0.21), pw, 0.0, 3), r2 = sqn(noise, p + par * 32.0 + sl * 0.7, float2(KX(230.0), 1 / 1900.0), float2(0.4, t * 0.15), pw, 0.0, 3);
    float shaft = smoothstep(0.38, 0.66, s1) * 0.6 + smoothstep(0.40, 0.68, s2) * 0.4; float rain = shaft * (0.55 + 0.9 * smoothstep(0.42, 0.66, r1) * 0.6 + 0.9 * smoothstep(0.42, 0.66, r2) * 0.4);
    float up = smoothstep(10.0, 210.0, hy); float3 c = mix(float3(0.082, 0.104, 0.158), float3(0.032, 0.041, 0.072), up) * (1 + 0.95 * relief + 0.9 * (bank - 0.5)); c += float3(0.20, 0.21, 0.22) * smoothstep(0.15, 0.8, relief) * (0.35 + 0.65 * up) /* sunlit shoulders of the bank */; c = mix(c, float3(0.19, 0.235, 0.31), saturate(rain * 0.62) * (1 - 0.7 * up)); c *= F.near.z;
    float a = fall * saturate(mix(0.80, 0.965, smoothstep(0.34, 0.58, bank)) + 0.14 * rain - 0.05); a = mix(a, a * 0.80, smoothstep(60.0, 8.0, dist)); float3 coral = float3(1.0, 0.147, 0.069);
    // sheet lightning deep inside the cloud: a slow swell of light, never a line
    uint fl = uint(t * 0.9); float ph = fract(t * 0.9); float fx = hash01(fl) ; float fd = abs(fract(p.x / per - fx + 0.5) - 0.5) * per; float sheet = exp(-fd * fd / 26000.0) * exp(-ph * 5.0) * (0.6 + 0.4 * sin(ph * 60)) * smoothstep(0.35, 0.65, c2) * smoothstep(20.0, 90.0, hy); c += float3(1.0, 0.44, 0.30) * sheet * 0.55;
    // rare forked bolt, only near enough to read as one
    float sf = round(per / 140) / per; float sx = p.x * sf; float sec = floor(sx); uint hs = uint(int(sec) + 4096) * 9781u + uint(t * 5.0) * 6271u; float on = step(0.978, hash01(hs)) * smoothstep(620.0, 260.0, dist); if (on > 0) { float jag = (noise.sample(s_rep, float2(sec * 0.37 + 0.1, p.y * 0.006 + floor(t * 5.0) * 0.13), level(0)).b - 0.5) * 0.36 + (noise.sample(s_rep, float2(sec * 0.71, p.y * 0.031), level(0)).a - 0.5) * 0.06; float bx = abs(fract(sx) - 0.5 - jag) / sf; float bolt = exp(-bx * 1.1 / max(1.0, pw * 1.5)) + 0.12 * exp(-bx * 0.05); c += float3(1.0, 0.62, 0.46) * bolt * on * smoothstep(top * 0.8, top * 0.4, hy) * 5.0; a = saturate(a + bolt * on * 0.4); }
    // the front: a bright coral line that hugs the ground, with torn light licking up from it
    float lick = sqn(noise, p, float2(KX(95.0), 1 / 260.0), float2(t * 0.02, -t * 0.16), pw, 0.0, 0); float ew = max(0.28, pw * 1.3); float core = exp(-max(hy, 0.0) / ew * 0.8), glow = exp(-max(hy, 0.0) / (1.6 + dist * 0.010 + 3.2 * smoothstep(0.42, 0.70, lick)));
    c = mix(c, coral * 1.3, glow * 0.62) + (coral * 1.5 + float3(0.9, 0.50, 0.26)) * core * 1.1; a = saturate(max(a, max(core, glow * 0.80)));
    a *= F.storm.w * (smoothstep(0.0, 5.0, dist) * 0.92 + 0.08); float4 ae = aerial(F, in.wp); ae.w = mix(ae.w, 1.0, 0.55 + 0.30 * core); c = c * ae.w + ae.xyz * 0.45 * (1 - core); TOut o; o.c = half4(half3(c * a), half(a)); o.react = 0.5; return o;
    #undef KX
}
// ---- particles ----
struct Part { packed_float3 pos; float size; float4 col; packed_float3 st; float rot; uint sprite; float add, lit, soft; };
struct PVO { float4 pos [[position]]; float2 uv; half4 col; half add; float soft [[flat]]; };
vertex PVO part_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame& F [[buffer(0)]], const device Part* P [[buffer(1)]], texture2d<half> noise [[texture(3)]], depth2d_array<float> sm [[texture(5)]]) {
    const float2 q[6] = { {-1,-1}, {1,-1}, {1,1}, {-1,-1}, {1,1}, {-1,1} }; const device Part& p = P[iid]; float2 c = q[vid]; float3 pos = float3(p.pos), st = float3(p.st); float l2 = dot(st, st); float3 r = normalize(F.cam_r.xyz), u = normalize(F.cam_u.xyz); float3 wp;
    if (l2 > 1e-8) { float3 to = normalize(pos - F.cam.xyz); float3 d = st / sqrt(l2); float3 s = cross(d, to); float sl = length(s); s = sl > 1e-4 ? s / sl : r; wp = pos + s * c.x * p.size * 0.5 + st * 0.5 * c.y + d * p.size * 0.5 * c.y; } else { float ca = cos(p.rot), sa = sin(p.rot); wp = pos + (r * (c.x * ca - c.y * sa) + u * (c.x * sa + c.y * ca)) * p.size * 0.5; }
    PVO o; o.pos = F.vp * float4(wp, 1); o.uv = (float2(p.sprite % 8, (p.sprite / 8) % 8) + clamp(float2(c.x, -c.y) * 0.5 + 0.5, 0.012, 0.988)) / 8; float3 col = p.col.xyz; if (p.lit > 0) { float sh = shadow_at(F, sm, pos, F.sun.xyz, 1, 0.5, 2) * cloud_shadow(F, noise, pos); float3 L = F.sun_col.xyz * sh * (0.42 + 0.22 * c.y * u.y) + F.amb_sky.xyz * 0.85; col = mix(col, col * L, p.lit); }
    float4 ae = aerial(F, pos); col = col * ae.w + ae.xyz * (1 - p.add); o.col = half4(half3(col), half(p.col.w)); o.add = half(p.add); o.soft = p.soft; return o; }
fragment TOut part_fs(PVO in [[stage_in]], constant Frame& F [[buffer(0)]], texture2d<float> dt [[texture(1)]], texture2d<half> atlas [[texture(2)]]) {
    half4 t = atlas.sample(s_lin, in.uv); float a = t.a * in.col.a; if (in.soft > 0) { float zs = F.sun.w / max(dt.read(uint2(in.pos.xy)).r, 1e-6); a *= saturate((zs - 1 / in.pos.w) / in.soft); } a *= saturate((1 / in.pos.w - 0.15) * 3.0); TOut o; half3 c = t.rgb * in.col.rgb * half(a); o.c = half4(c, half(a) * (1 - in.add)); o.react = half(saturate(a * 1.5)); return o; }
