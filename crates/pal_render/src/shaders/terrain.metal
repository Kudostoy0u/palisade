// CDLOD terrain, splat shading and grass blades.
struct Node { float2 o; float cell; float range; };             // world origin, cell size (m), morph end distance
struct TV { float4 pos [[position]]; float3 wp; float3 prev; };
constant int PATCH = 32;
// How far a corner has slid to the next coarser grid. A piece can reach beyond the end of its range, to where its coarser neighbour
// already slides on to the grid after that; its corners must then follow, or thin cracks open between the two.
inline float slide(float3 p, float range, constant Frame& F) { return saturate((distance(p, F.cam.xyz) / range - 0.72) / 0.22); }
inline float3 tpos(uint vid, const device Node& nd, constant Frame& F, const device float* H) {
    int2 g = int2(vid % (PATCH + 1), vid / (PATCH + 1)); int2 e = g - (g & 1); float2 xz = nd.o + float2(g) * nd.cell; int st = max(int(nd.cell * F.terr.z + 0.5), 1); int2 b = int2((nd.o - F.terr.xy) * F.terr.z + 0.5);
    float2 hi = F.terr.xy + (F.terr.w - 1) / F.terr.z; float3 p = float3(xz.x, hgt(H, F, b + g * st), xz.y); float m = slide(p, nd.range, F);
    if (m > 0) { float3 q = float3(nd.o.x + e.x * nd.cell, hgt(H, F, b + e * st), nd.o.y + e.y * nd.cell);
        float n = slide(q, nd.range * 2, F); if (n > 0) { int2 c = g - (g & 3); q = mix(q, float3(nd.o.x + c.x * nd.cell, hgt(H, F, b + c * st), nd.o.y + c.y * nd.cell), n); }
        p = mix(p, q, m); } p.xz = min(p.xz, hi); return p;
}
vertex TV terrain_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame& F [[buffer(0)]], const device Node* N [[buffer(1)]], const device float* H [[buffer(2)]]) {
    TV o; o.wp = tpos(vid, N[iid], F, H); o.pos = F.vp * float4(o.wp, 1); o.prev = (F.prev_vp * float4(o.wp, 1)).xyw; return o; }
struct TS { float4 pos [[position]]; };
vertex TS terrain_shadow_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame& F [[buffer(0)]], const device Node* N [[buffer(1)]], const device float* H [[buffer(2)]], constant float4x4& SVP [[buffer(8)]]) { TS o; o.pos = SVP * float4(tpos(vid, N[iid], F, H), 1); return o; }

constant uint LAYER[8] = { 1, 2, 3, 4, 5, 6, 8, 9 };             // Mat indices of the splat layers
constant float LTILE[8] = { 4.0, 4.0, 3.0, 4.0, 6.0, 5.0, 4.0, 4.0 };
constant float LROUGH[8] = { 0.92, 0.95, 0.95, 0.93, 0.80, 0.62, 0.85, 0.95 };
struct Lay { half4 a; half4 n; };
inline Lay lay(texture2d_array<half> A, texture2d_array<half> N, float2 uv, uint L, float2 dx, float2 dy) { Lay r; r.a = A.sample(s_ground, uv, L, gradient2d(dx, dy)); r.n = N.sample(s_ground, uv, L, gradient2d(dx, dy)); r.n.xy = r.n.xy * 2 - 1; return r; }
// Two rotated copies at unrelated scales, cross-faded by `t`: hides the repeat without ever sliding the texture with distance.
inline Lay lay2(texture2d_array<half> A, texture2d_array<half> N, float2 uv, uint L, float2 dx, float2 dy, float t) {
    Lay r; r.a = 0; r.n = 0; if (t < 0.98) { r = lay(A, N, uv, L, dx, dy); r.a *= half(1 - t); r.n *= half(1 - t); }
    if (t > 0.02) { const float2x2 R = float2x2(0.81, 0.586, -0.586, 0.81); Lay q = lay(A, N, (R * uv) * 0.29, L, (R * dx) * 0.29, (R * dy) * 0.29); q.n.xy = half2(q.n.x * 0.81h + q.n.y * 0.586h, -q.n.x * 0.586h + q.n.y * 0.81h); r.a += q.a * half(t); r.n += q.n * half(t); } return r; }
// Rock lies where the map of pal_world (terrain.rs `material`) puts it. Only walls are always rock, blending in from 55 to 64 degrees: every other ground is stretched into streaks there. Off switch: false, then everything above about 41 degrees is rock again.
constant bool ROCK_BY_MAP = true;
// Sand the waves have just left: a narrow, dark, smooth strip with an uneven upper edge. Heights in metres above the sea.
constant float SOAK_FULL = 0.05, SOAK_END = 0.26, SOAK_WOBBLE = 0.24, SOAK_DARK = 0.34;
inline half soaked(float y, half blot) { return half(1 - smoothstep(SOAK_FULL, SOAK_END, y + (float(blot) - 0.5) * SOAK_WOBBLE)) * half(smoothstep(-0.9, -0.05, y)); }
fragment GB terrain_fs(TV in [[stage_in]], constant Frame& F [[buffer(0)]], constant MatU* mats [[buffer(1)]], texture2d_array<half> albT [[texture(0)]], texture2d_array<half> nrmT [[texture(1)]], texture2d<half> noise [[texture(2)]],
    texture2d<half> nmap [[texture(4)]], texture2d<half> spA [[texture(5)]], texture2d<half> spB [[texture(6)]], texture2d<half> tintT [[texture(7)]]) {
    float3 wp = in.wp; float inv = 1 / F.terr.w; float2 suv = ((wp.xz - F.terr.xy) * F.terr.z + 0.5) * inv; float dist = length(wp - F.cam.xyz);
    half4 nz = noise.sample(s_rep, wp.xz * 0.045), nl = noise.sample(s_rep, wp.xz * 0.0061);
    half3 g = nmap.sample(s_lin, suv).xyz * 2 - 1; half3 N = normalize(g); half ao = nmap.sample(s_lin, suv).a;
    float2 wob = (float2(nz.rb) - 0.5) * 0.9 * inv; half4 sa = spA.sample(s_lin, suv + wob), sb = spB.sample(s_lin, suv + wob * 0.6); half4 tint = tintT.sample(s_lin, suv);
    float w[8] = { sa.x, sa.y, sa.z, sa.w, sb.x, sb.y, sb.z, sb.w }; float slope = 1 - N.y; float cliff = ROCK_BY_MAP ? smoothstep(0.42, 0.56, slope + (nz.r - 0.5) * 0.08) : smoothstep(0.24, 0.40, slope + (nz.r - 0.5) * 0.12); for (int i = 0; i < 8; i++) if (i != 4) w[i] *= 1 - cliff; w[4] = max(w[4], cliff);
    float2 dx = dfdx(wp.xz), dy = dfdy(wp.xz); float mb = exp2(F.jit.z); dx *= mb; dy *= mb; float far = smoothstep(28.0, 130.0, dist); float brk = smoothstep(0.42, 0.62, float(nl.b) * 0.6 + float(nz.r) * 0.4); float t = max(brk * 0.55, far);
    Tone tone = grass_tone(noise, wp.xz); { float m = w[0] * 0.40 * float(tone.dry); m -= w[1] * 0.20; w[0] -= m; w[1] += m; }
    half3 alb = 0; half2 nn = 0; half rough = 0, lao = 0; float tw = 0; half3 rockN = 0; float rockW = 0; float snowW = 0;
    for (int i = 0; i < 8; i++) { if (w[i] < 0.02) continue; uint L = mats[LAYER[i]].slot & 127; float s = 1 / LTILE[i]; Lay r; r.a = 0; r.n = 0; half2 bn = 0;
        if (i == 4 && slope > 0.12) { // triplanar on steep rock
            float3 b = pow(abs(float3(N)), 5.0); b /= b.x + b.y + b.z; float3 dX = dfdx(wp) * mb, dY = dfdy(wp) * mb; half4 a = 0, n = 0; half3 rn = 0;
            if (b.x > 0.02) { Lay q = lay2(albT, nrmT, float2(wp.z, -wp.y) * s, L, float2(dX.z, -dX.y) * s, float2(dY.z, -dY.y) * s, t); a += q.a * b.x; n += q.n * b.x; rn += half3(0, -q.n.y, q.n.x) * b.x; }
            if (b.z > 0.02) { Lay q = lay2(albT, nrmT, float2(wp.x, -wp.y) * s, L, float2(dX.x, -dX.y) * s, float2(dY.x, -dY.y) * s, t); a += q.a * b.z; n += q.n * b.z; rn += half3(q.n.x, -q.n.y, 0) * b.z; }
            if (b.y > 0.02) { Lay q = lay2(albT, nrmT, wp.xz * s, L, dX.xz * s, dY.xz * s, t); a += q.a * b.y; n += q.n * b.y; rn += half3(q.n.x, 0, q.n.y) * b.y; }
            half strata = noise.sample(s_rep, float2(wp.y * 0.055 + nl.r * 0.35, 0.37)).r; a.rgb *= half(0.80 + 0.42 * strata) * mix(half3(1.06, 0.99, 0.93), half3(0.95, 0.98, 1.05), strata);
            r.a = a; r.n = n; float bw = w[i] * exp(float(a.a) * 5.0); rockN += rn * bw; rockW += bw; alb += a.rgb * bw; rough += half(n.z * bw); lao += half(n.a * bw); tw += bw; continue; }
        r = lay2(albT, nrmT, wp.xz * s, L, dx * s, dy * s, t); bn = r.n.xy;
        float bw = w[i] * exp(float(r.a.a) * (i == 6 ? 2.0 : 5.0)); half3 c = r.a.rgb; if (i < 2) { c *= tone.c; if (MEADOW) c *= mix(half3(1.15, 1.05, 0.87), half3(0.82, 0.94, 0.87), thick(nz.r, tone.mid)); } if (i == 3) { float wet = smoothstep(1.1, 0.15, wp.y + (nz.r - 0.5) * 0.5); half soak = soaked(wp.y, nz.b); c *= half(1 - 0.30 * wet) * (1 - half3(SOAK_DARK * 0.85, SOAK_DARK, SOAK_DARK * 1.15) * soak); r.n.z *= half(1 - 0.55 * wet) * (1 - 0.35h * soak); bn *= 1 - 0.5h * soak; }
        if (i == 5) { /* snow: grey enough to hold form, wind-packed drifts, blue in the hollows */ half dr = noise.sample(s_rep, float2(wp.x * 0.031 + wp.z * 0.012, wp.z * 0.0085 - wp.x * 0.004)).r, dr2 = noise.sample(s_rep, float2(wp.x * 0.031 + wp.z * 0.012, wp.z * 0.0085 - wp.x * 0.004) + float2(0.016, 0.006)).r; half gr = (dr - dr2) * 3.2h; bn += half2(gr, gr * 0.4h); c = c * half3(0.60, 0.645, 0.72) * (0.84h + 0.30h * dr); snowW = bw; }
        alb += c * bw; nn += bn * bw; rough += r.n.z * half(bw) * half(LROUGH[i] / 0.9); lao += r.n.a * half(bw); tw += bw; }
    float it = 1 / max(tw, 1e-4); alb *= it; nn *= it; rough *= it; lao *= it; alb *= tint.rgb * 1.9922h; half nk = half(1 - 0.45 * far - 0.35 * smoothstep(200.0, 700.0, dist)); alb = mix(alb, half3(dot(alb, half3(0.3, 0.6, 0.1))) * half3(0.96, 0.98, 1.06), half(0.22 * smoothstep(250.0, 900.0, dist)));
    half3 n = normalize(N + half3(nn.x, 0, nn.y) * nk + rockN * half(it)); if (wp.y < 0) { float dp = saturate(-wp.y * 0.12); alb *= half3(1 - 0.5 * dp, 1 - 0.2 * dp, 1 - 0.15 * dp); }
    half3 gl = 0; if (snowW * it > 0.4) { /* glints only on the sun side of the view, and only close up */ float3 vd = normalize(wp - F.cam.xyz); float ns = pow(saturate(dot(reflect(vd, float3(n)), F.sun.xyz)), 24.0); if (ns > 0.01) { half h = noise.sample(s_rep, wp.xz * 2.3, level(0)).a * noise.sample(s_rep, wp.zx * 3.1 + F.cam.x * 0.02, level(0)).a; gl = half3(1.0, 0.96, 0.86) * half(smoothstep(0.42, 0.52, float(h)) * ns * smoothstep(38.0, 8.0, dist) * 5.0); } }
    GB o; o.hdr = half4(gl, 0); o.alb = half4(alb, ao * mix(0.5h, 1.0h, lao)); o.nrm = half4(oct_enc(n), saturate(rough), 0); o.misc = half4(0, 0.5, 0.25, 0); o.mot = motion(F, in.pos.xy, in.prev); o.depth = in.pos.z; return o;
}

// ---- grass ----
struct GTile { float2 o; float n; float segs; };
struct GO { float4 pos [[position]]; float3 prev; half3 col; half3 n; half ao; half tl; };
// Point at v (0 root, 1 tip) on a blade of length 1. bend = how far the tip is pushed sideways; it turns by at most about 85 degrees.
inline float3 grass_arc(float2 bend, float v, float3 up) {
    float m = max(length(bend), 1e-3); float turn = 2 * m / (1 + 0.68 * m); turn = min(turn, 1.5); float a = turn * v;
    float2 dir = bend / m * ((1 - cos(a)) / turn); return up * (sin(a) / turn) + float3(dir.x, 0, dir.y);
}
vertex GO grass_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame& F [[buffer(0)]], const device GTile* T [[buffer(1)]], const device float* H [[buffer(2)]], constant uint2& cfg [[buffer(3)]], constant float4* push [[buffer(4)]], constant uint4& grl [[buffer(8)]],
    texture2d_array<half> albT [[texture(0)]], texture2d<half> noise [[texture(2)]], texture2d<half> nmap [[texture(4)]], texture2d<half> spA [[texture(5)]], texture2d<half> tintT [[texture(7)]]) {
    GO o; o.pos = float4(0, 0, -1, 1); o.prev = 0; o.col = 0; o.n = 0; o.ao = 0; o.tl = 0; uint vpb = cfg.y; uint b = vid / vpb, k = vid % vpb; GTile t = T[iid];
    uint s = hash_u(b * 7919u + uint(int(t.o.x) * 73856093) + uint(int(t.o.y) * 19349663)); float2 r = float2(hash01(s), hash01(s)), own = r * 2 - 1; /* five blades share a root: tufts, not single blades strewn evenly */ if (MEADOW) { uint u = hash_u(b / 5u * 104729u + uint(int(t.o.x) * 73856093) + uint(int(t.o.y) * 19349663)); r = float2(hash01(u), hash01(u)); } float r2 = hash01(s), r3 = hash01(s), r4 = hash01(s);
    float2 xz = t.o + r * 4.0;
    half4 nq = noise.sample(s_rep, xz * (MEADOW ? 0.045 : 0.09), level(0)); float cl = nq.r, mid = MEADOW ? noise.sample(s_rep, xz * 0.0238, level(0)).r : 0, th = thick(cl, mid); 
    if (MEADOW) xz += own * mix(0.10, 0.32, th); /* thin grass stands in tight tufts, thick grass closes; before the map is asked, so that no blade steps into a floor or a road */
    float rank = (b + 0.5) / 640.0; if (F.grass.w != 1) rank *= F.grass.w; float inv = 1 / F.terr.w; float2 suv = ((xz - F.terr.xy) * F.terr.z + 0.5) * inv; half4 tint = tintT.sample(s_lin, suv, level(0)); half4 sp = spA.sample(s_lin, suv, level(0));
    float d = distance(xz, F.cam.xz); float keep = d < 14 ? mix(1.0, 0.58, d / 14) : d < 34 ? mix(0.58, 0.2, (d - 14) / 20) : mix(0.2, 0.035, saturate((d - 34) / (F.grass.y - 34))); float edge = 1 - smoothstep(F.grass.y * 0.72, F.grass.y, d);
    float dens = tint.a * smoothstep(0.25, 0.65, float(sp.x + sp.y)) * F.grass.x * edge; float vis = smoothstep(0.0, 0.10, keep * min(dens * (MEADOW ? mix(mix(0.25, 0.80, saturate(dens)), 1.65, th) : 0.55 + cl), 1.0) - rank); if (vis <= 0.02) return o;
    float y = hgt_tri(H, F, xz); if (y < 0.35) return o; float shore = smoothstep(0.35, 1.5, y) * smoothstep(0.05, 0.75, dens) * smoothstep(1.0, 0.45, saturate(d / F.grass.y)); /* thin out and shorten towards every boundary so no edge reads as a cut */ float3 root = float3(xz.x, y, xz.y); half3 tn = normalize(nmap.sample(s_lin, suv, level(0)).xyz * 2 - 1); if (tn.y < 0.78) return o;
    Tone tone = grass_tone(noise, xz); float meadow = sp.y / max(float(sp.x + sp.y), 0.01); meadow = saturate(meadow * 0.80 + 0.40 * float(tone.dry) * (1 - meadow)); float ht = mix(0.17, 0.56, r3 * r3 * 0.5 + (MEADOW ? th : smoothstep(0.30, 0.75, cl)) * 0.6) * (1 + 0.45 * meadow) * vis * mix(0.30, 1.0, shore); if (d < 8) { /* a blade in front of the lens or of the watched actor ducks */ ht *= leaf_view(F, root + float3(0, ht * 0.7, 0) - F.cam.xyz, 0); if (ht < 0.02) return o; } float wid = mix(0.028, 0.048, r2) / sqrt(max(keep, 0.06));
    float a = r4 * 6.2831853; float3 side = float3(cos(a), 0, sin(a)); float3 toc = normalize(float3(F.cam.x - xz.x, 0.0, F.cam.z - xz.y)); float3 cs = cross(float3(0, 1, 0), toc); side = normalize(mix(side * sign(dot(side, cs) + 1e-4), cs, 0.55)); float3 fw = cross(side, float3(0, 1, 0)) * (r2 > 0.5 ? 1.0 : -1.0);
    // small flowers in groups, white or yellow: some blades end in a coloured diamond instead of a point. Only on grassland, never on sand, snow or crops.
    bool bloom = MEADOW && r2 > 0.80 && d + r3 * 22.0 < 58.0 && sp.x + sp.y > 0.85h && nq.b + (half(mid) - 0.5h) * 0.7h > 0.62h; if (bloom) ht = max(ht, 0.16 * vis);
    uint rows = (vpb - 1) / 2; uint row = min(k / 2, rows); float v = float(row) / rows; bool head = bloom && row + 1 == rows; /* near: a head on a stalk; from 16 m only the head, a stalk would colour with it */ if (bloom) v = rows < 3 ? mix(0.76, 1.0, v) : row == 0 ? 0 : mix(0.80, 1.0, float(row - 1) / float(rows - 1)); float sd = k == vpb - 1 ? 0 : (k & 1) ? 1.0 : -1.0; float lean = mix(0.12, 0.5, r3);
    float3 up = normalize(float3(tn) * 0.4 + float3(0, 1, 0)); float3 p = root + side * (sd * wid * (head ? 1.2 : bloom ? 0.45 : 1 - v * 0.75) * 0.5);
    // blades part around people: bent outwards and flattened within half a metre
    { float2 off = 0; float fl0 = 0; for (int q = 0; q < 8; q++) { if (push[q].w <= 0) break; float2 dv = xz - push[q].xz; float l = length(dv); float k0 = smoothstep(push[q].w, push[q].w * 0.35, l) * smoothstep(1.2, 0.4, abs(push[q].y - y)); off += dv / max(l, 0.05) * k0; fl0 = max(fl0, k0); } p.xz += off * ht * 0.8 * v; p.y -= ht * v * 0.72 * fl0; }
    // own lean and wind add up to one bend; the blade follows an arc of fixed length, so it curves over instead of stretching and folding at a joint
    float2 wd = F.wind.xy; float3 pc = p, pp = p; for (int q = 0; q < 2; q++) { float tm = q ? F.prev_cam.w : F.cam.w; float gu = noise.sample(s_rep, xz * 0.018 - wd * tm * 0.075, level(0)).r; float g = smoothstep(0.30, 0.75, gu); float fl = sin(tm * 6.0 + r4 * 30) * 0.05 + sin(tm * 2.3 + dot(xz, wd) * 0.8) * 0.10;
        float3 of = grass_arc((MEADOW ? fw.xz * 0.6 + own * 0.8 : fw.xz) * lean + wd * ((g * 1.05 + fl) * 0.9 * F.wind.z), v, up) * (ht * 0.88); if (q) pp += of; else pc += of; }
    o.pos = F.vp * float4(pc, 1); o.prev = (F.prev_vp * float4(pp, 1)).xyw;
    float wg = noise.sample(s_rep, xz * 0.018 - wd * F.cam.w * 0.075, level(0)).r; half3 c = (albT.sample(s_lin, r, grl.x, level(float(grl.z))).rgb * half(1 - meadow) + albT.sample(s_lin, r, grl.y, level(float(grl.z))).rgb * half(meadow)) * tint.rgb * 1.9922h * tone.c;
    half far = half(smoothstep(14.0, 48.0, d)); half3 tip = c * half3(1.16, 1.14, 1.02) * half(0.88 + 0.26 * r2) * half(1 + 0.22 * smoothstep(0.42, 0.72, wg)); o.col = mix(c * mix(0.74h, 0.97h, far), mix(tip, c * 1.05h, far), half(v)); if (bloom && (rows < 3 || row + 1 >= rows)) o.col = mid < 0.5 ? half3(0.80, 0.80, 0.74) : half3(0.80, 0.56, 0.06);
    float3 bn = normalize(cross(side, up * 1.0 + fw * v)); if (dot(bn, float3(F.cam.xyz - root)) < 0) bn = -bn; o.n = normalize(mix(half3(bn), tn, half(mix(0.72, 1.0, float(far))))); o.ao = mix(mix(0.78h, 1.0h, half(v)), 1.0h, far); o.tl = 0.28; return o;
}
fragment GB grass_fs(GO in [[stage_in]], constant Frame& F [[buffer(0)]]) { GB o; o.hdr = 0; o.alb = half4(in.col, in.ao); o.nrm = half4(oct_enc(normalize(in.n)), 0.85, 1.0 / 3.0); o.misc = half4(0, in.tl, 1, 0); o.mot = motion(F, in.pos.xy, in.prev); o.depth = in.pos.z; return o; }

// ---- projected decals (inside the G-buffer pass, reading tile memory) ----
struct DecU { float4 r0, r1, r2; float4 color; float4 misc; };   // world -> unit box rows, colour, (sprite, size, -, -)
struct DV { float4 pos [[position]]; uint id [[flat]]; };
vertex DV decal_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame& F [[buffer(0)]], const device DecU* D [[buffer(1)]]) {
    const uint ix[36] = { 0,1,3, 0,3,2, 4,6,7, 4,7,5, 0,4,5, 0,5,1, 2,3,7, 2,7,6, 0,2,6, 0,6,4, 1,5,7, 1,7,3 }; uint c = ix[vid]; float3 q = float3(c & 1, (c >> 1) & 1, c >> 2) - 0.5; DecU d = D[iid];
    float3x3 M = float3x3(d.r0.xyz, d.r1.xyz, d.r2.xyz); float3 t = float3(d.r0.w, d.r1.w, d.r2.w); float s = dot(d.r0.xyz, d.r0.xyz), s1 = dot(d.r1.xyz, d.r1.xyz), s2 = dot(d.r2.xyz, d.r2.xyz); float3 e = (q - t) / float3(s, s1, s2); float3 wp = M * e; DV o; o.pos = F.vp * float4(wp, 1); o.id = iid; return o; }
struct DO { half4 alb [[color(1)]]; half4 nrm [[color(2)]]; };
fragment DO decal_fs(DV in [[stage_in]], half4 alb [[color(1)]], half4 nrm [[color(2)]], half4 misc [[color(3)]], float depth [[color(5)]], constant Frame& F [[buffer(0)]], const device DecU* D [[buffer(1)]], texture2d<half> atlas [[texture(0)]]) {
    DO o; o.alb = alb; o.nrm = nrm; if (depth <= 0 || misc.z > 0.5h) return o; DecU d = D[in.id]; float3 wp = F.cam.xyz + px_ray(F, in.pos.xy) * (F.sun.w / depth); float4 q = float4(wp, 1); float3 l = float3(dot(d.r0, q), dot(d.r1, q), dot(d.r2, q)); if (any(abs(l) > 0.5)) return o;
    uint sp = uint(d.misc.x); float2 uv = (float2(sp % 8, sp / 8) + clamp(float2(l.x, -l.y) + 0.5, 0.01, 0.99)) / 8; half4 c = atlas.sample(s_lin, uv, level(0)); half a = c.a * half(d.color.a) * half(1 - smoothstep(0.3, 0.5, abs(l.z))); o.alb.rgb = mix(alb.rgb, c.rgb * half3(d.color.rgb), a); o.nrm.z = mix(nrm.z, 0.9h, a * 0.6h); return o; }
