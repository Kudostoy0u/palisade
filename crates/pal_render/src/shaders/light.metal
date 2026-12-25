// Deferred resolve inside the G-buffer pass, point lights, and the half-res ambient occlusion compute passes.
struct LO { half4 hdr [[color(0)]]; half2 mot [[color(4)]]; };
vertex FsQ fs_vs(uint v [[vertex_id]]) { FsQ o; o.uv = float2((v << 1) & 2, v & 2); o.pos = float4(o.uv.x * 2 - 1, 1 - o.uv.y * 2, 0, 1); return o; }
inline float2 oct_hemi(float3 d) { d /= (abs(d.x) + abs(d.y) + abs(d.z)); return float2(d.x + d.z, d.x - d.z) * 0.5 + 0.5; }
// People only. `look` (misc.w) says what the surface is made of: 0.05..0.6 cloth with that much fuzz, 0.8 hair, 1.0 eye, 0 anything else.
inline float3 person(constant Frame& F, Surf s, float3 v, float sh, float look) {
    float ndv = saturate(dot(s.n, v)), ndl = dot(s.n, F.sun.xyz); float3 sun = F.sun_col.xyz * sh, sky = F.amb_sky.xyz * s.ao; float3 c = 0;
    if (s.cls == 2) { float e = sh * (1 - sh) * 4; c += s.alb * F.sun_col.xyz * float3(0.20, 0.045, 0.02) * e * saturate(ndl + 0.3); /* light bleeds red through the edge of a shadow */ float3 h = normalize(v + F.sun.xyz); c += sun * (pow(saturate(dot(s.n, h)), 34.0) * 0.050 + pow(saturate(dot(s.n, h)), 9.0) * 0.022) * saturate(ndl * 2); }
    else if (look > 0.9) { float3 h = normalize(v + normalize(F.sun.xyz + float3(0, 0.35, 0) + v * 0.6)); c += (F.sun_col.xyz * mix(0.35, 1.0, sh)) * pow(saturate(dot(s.n, h)), 240.0) * 1.6 + sky * pow(1 - ndv, 4.0) * 0.5; /* a catch light even in shade: eyes must read */ }
    else if (look > 0.7) { float3 up = abs(s.n.y) > 0.97 ? float3(0, 0, 1) : float3(0, 1, 0); float3 t = normalize(up - s.n * dot(s.n, up)); float j = luma(s.alb) * 0.35 - 0.06; float3 h = normalize(v + F.sun.xyz);
        float a = dot(normalize(t + s.n * (j + 0.10)), h), b = dot(normalize(t + s.n * (j - 0.16)), h); float k = saturate(ndl * 0.8 + 0.3); c += sun * k * (pow(sqrt(saturate(1 - a * a)), 90.0) * 0.16 + sqrt(s.alb) * pow(sqrt(saturate(1 - b * b)), 24.0) * 0.16) + sky * sqrt(s.alb) * pow(1 - ndv, 3.0) * 0.20; }
    else if (look > 0.03) { float f = pow(1 - ndv, 2.6) * look; c += (sun * saturate(ndl * 0.6 + 0.4) * 0.34 + sky * 0.42) * f * mix(s.alb, sqrt(s.alb), 0.6); /* fibres standing up at the silhouette */ }
    return c;
}
// Preserve terrain relief in cool shades. Limit the sky and specular highlights to the same cold palette.
inline float3 thermal_cold(float3 c) {
    float y = max(luma(c), 0.0f);
    return mix(float3(0.006, 0.016, 0.076), float3(0.18, 0.66, 1.45), y / (y + 0.48));
}
fragment LO light_fs(FsQ in [[stage_in]], half4 hdr [[color(0)]], half4 alb [[color(1)]], half4 nrm [[color(2)]], half4 misc [[color(3)]], half2 mot [[color(4)]], float depth [[color(5)]], constant Frame& F [[buffer(0)]],
    texture2d<half> noise [[texture(2)]], depth2d_array<float> sm [[texture(3)]], depth2d<float> top [[texture(8)]], texture2d<half> cloudA [[texture(9)]], texture2d<half> cloudB [[texture(10)]]) {
    LO o; float3 ray = px_ray(F, in.pos.xy);
    if (depth <= 0 && F.fog.z != 0) { o.hdr = 0; o.mot = mot; return o; }
    if (depth <= 0) { float3 d = normalize(ray); float3 c = sky_grad(F, d); float s = dot(d, F.sun.xyz); float2 cu = oct_hemi(normalize(float3(d.x, max(d.y, 0.0), d.z))); half4 cl = mix(cloudA.sample(s_lin, cu), cloudB.sample(s_lin, cu), half(F.misc.x)); float hz = smoothstep(0.0, 0.05, d.y);
        c += F.disc.xyz * (smoothstep(0.99955, 0.99985, s) * 14.0 + pow(saturate(s), 900.0) * 2.2) * float(cl.a); c = c * mix(1.0, float(cl.a), hz) + float3(cl.rgb) * hz;
        if (F.fog.w > 0) { float cl2 = float(noise.sample(s_rep, d.xz / (abs(d.y) + 0.25) * 0.12 + F.cam.w * 0.006).r); c = mix(c, SQUALL_FOG * F.near.z * (0.70 + 1.1 * cl2), F.fog.w * 0.93); }
        if (F.cam_f.w > 0) c = mix(c, thermal_cold(c), F.cam_f.w);
        float4 pc = F.prev_vp * float4(F.prev_cam.xyz + d * 1000.0, 1); o.hdr = half4(half3(c), 0); o.mot = motion(F, in.pos.xy, pc.xyw); return o; }
    float vz = F.sun.w / depth; float3 wp = F.cam.xyz + ray * vz; float3 v = -normalize(ray); Surf s; s.alb = float3(alb.rgb); s.n = float3(oct_dec(nrm.xy)); s.rough = clamp(float(nrm.z), 0.08, 1.0); s.metal = misc.x; s.spec = misc.y; s.ao = alb.a; s.cls = uint(nrm.w * 3.0h + 0.5h);
    float nz = ign(in.pos.xy, F.jit.w); float ndl = saturate(dot(s.n, F.sun.xyz)); float sh = (s.cls == 0 && ndl <= 0) ? 0 : shadow_at(F, sm, wp, s.n, ndl, nz, int(F.misc.w)); sh *= cloud_shadow(F, noise, wp); if (wp.y < 0) { float ca = noise.sample(s_rep, wp.xz * 0.11 + F.cam.w * 0.02).g * noise.sample(s_rep, wp.xz * 0.083 - F.cam.w * 0.017).g; sh *= 0.75 + 2.2 * ca * saturate(-wp.y * 2); }
    if (s.cls == 0 && misc.z < 0.4h) s.cls = misc.z > 0.1h ? 3 : misc.w > 0.5h ? 4 : 0;    // the ground, and meshes with a colour of their own (rock, tar, setts): see shade_fill
    float sv = sky_vis(F, top, wp, s.n, nz, s.cls == 1); Lit l = shade(F, s, wp, v, sh, sv); float3 c = l.c + float3(hdr.rgb); 
    // class mask for the look check: red = what it is, green = sunlit, blue = facing up
    if (F.fog.z > 1.5) { o.hdr = half4(1, 1, 1, 0); o.mot = mot; return o; }
    if (F.fog.z > 0.5) { bool leaf = s.cls == 1; bool rock = misc.z > 0.1h && misc.z < 0.4h && s.n.y < 0.72; float id = leaf ? (misc.z > 0.5h ? 0.8 : 0.4) : misc.z > 0.9h ? 1.0 : rock ? 0.5 : misc.z > 0.1h && misc.z < 0.4h ? 0.6 : 0.2; if (vz > 150) id = 0.1; o.hdr = half4(half(id), half(sh * (leaf ? saturate(ndl * 2) : ndl)), half(s.n.y * 0.5 + 0.5), 0); o.mot = mot; return o; }
    // characters: a soft sky rim plus a small lift that grows with distance, so a figure separates from the ground at 60 m
    if (misc.z > 0.9h && s.cls != 1) { c += person(F, s, v, sh, float(misc.w)); float nv = saturate(dot(s.n, v)); float far = smoothstep(8.0, 60.0, vz); float rim = pow(1 - nv, 3.2) * (0.35 + 0.65 * saturate(s.n.y * 0.6 + 0.55)); c = c * (1.07 + 0.16 * far) + (F.amb_sky.xyz * 0.42 + F.sun_col.xyz * 0.10 * sh) * rim * mix(0.30, 1.0, s.ao) * (0.35 + 0.65 * sqrt(s.alb)); }
    float4 ae = aerial(F, wp); /* far land keeps its hue: what the haze takes in contrast is given back as colour */ float3 lit = max(mix(float3(luma(c)), c, 1 + 1.1 * (1 - ae.w) * (1 - F.fog.w)), 0.0) * ae.w + ae.xyz;
    if (F.cam_f.w > 0) {
        float3 image = thermal_cold(lit);
        if (misc.z > 0.93h && misc.z < 0.97h) {
            float heat = saturate(dot(s.n, v)) * 0.70 + (s.cls == 2 ? 0.30 : 0.0);
            image = mix(float3(3.5, 0.14, 0.012), float3(6.0, 3.7, 0.58), heat * heat);
        }
        lit = mix(lit, image, F.cam_f.w);
    }
    o.hdr = half4(half3(lit), half(saturate(l.amb * luma(l.c) * ae.w / max(luma(lit), 1e-4)))); o.mot = mot; return o;
}
struct PL { float4 p; float4 c; };
struct PV { float4 pos [[position]]; uint id [[flat]]; };
vertex PV plight_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame& F [[buffer(0)]], const device PL* L [[buffer(1)]]) { const uint ix[36] = { 0,1,3, 0,3,2, 4,6,7, 4,7,5, 0,4,5, 0,5,1, 2,3,7, 2,7,6, 0,2,6, 0,6,4, 1,5,7, 1,7,3 }; uint c = ix[vid]; float3 q = float3(c & 1, (c >> 1) & 1, c >> 2) * 2 - 1; PV o; o.pos = F.vp * float4(L[iid].p.xyz + q * L[iid].p.w, 1); o.id = iid; return o; }
struct PO { half4 hdr [[color(0)]]; };
fragment PO plight_fs(PV in [[stage_in]], half4 hdr [[color(0)]], half4 alb [[color(1)]], half4 nrm [[color(2)]], half4 misc [[color(3)]], float depth [[color(5)]], constant Frame& F [[buffer(0)]], const device PL* L [[buffer(1)]]) {
    PO o; o.hdr = hdr; if (depth <= 0) return o; float3 ray = px_ray(F, in.pos.xy); float3 wp = F.cam.xyz + ray * (F.sun.w / depth); PL l = L[in.id]; float3 d = l.p.xyz - wp; float r2 = dot(d, d), R = l.p.w; if (r2 > R * R) return o; float dist = sqrt(r2); d /= max(dist, 1e-3); float3 n = float3(oct_dec(nrm.xy)); float at = sq(saturate(1 - sq(r2 / (R * R)))) / (r2 + 0.35); float nl = dot(n, d);
    float w = saturate(nl * 0.8 + 0.2); float3 v = -normalize(ray); float rough = clamp(float(nrm.z), 0.15, 1.0); float3 sp = ggx(n, v, d, rough, saturate(nl), saturate(dot(n, v))) * saturate(nl) * mix(float3(0.04), float3(alb.rgb), float(misc.x)); o.hdr.rgb += half3((float3(alb.rgb) * (1 - 0.7 * misc.x) * w + min(sp, 4.0)) * l.c.rgb * at); return o; }

// ---- GTAO, half resolution ----
inline float3 vpos(constant Frame& F, float2 px, float z) { return px_ray(F, px) * z; }                 // camera-relative world position
kernel void ao_cs(uint2 id [[thread_position_in_grid]], constant Frame& F [[buffer(0)]], texture2d<float> dt [[texture(0)]], texture2d<half, access::write> out [[texture(1)]]) {
    float2 hs = floor(F.size.xy * 0.5); if (any(float2(id) >= hs)) return; uint2 p = id * 2; int2 mx = int2(F.size.xy) - 1; float d0 = dt.read(p).r; if (d0 <= 0) { out.write(half4(1, 0, 0, 0), id); return; } float nr = F.sun.w; float z = nr / d0; float2 px = float2(p) + 0.5; float3 P = vpos(F, px, z);
    // normal from the closer neighbour on each axis
    float zl = nr / max(dt.read(uint2(clamp(int2(p) - int2(1, 0), 0, mx))).r, 1e-6), zr = nr / max(dt.read(uint2(clamp(int2(p) + int2(1, 0), 0, mx))).r, 1e-6), zu = nr / max(dt.read(uint2(clamp(int2(p) - int2(0, 1), 0, mx))).r, 1e-6), zd = nr / max(dt.read(uint2(clamp(int2(p) + int2(0, 1), 0, mx))).r, 1e-6);
    float3 ex = abs(zl - z) < abs(zr - z) ? P - vpos(F, px - float2(1, 0), zl) : vpos(F, px + float2(1, 0), zr) - P; float3 ey = abs(zu - z) < abs(zd - z) ? P - vpos(F, px - float2(0, 1), zu) : vpos(F, px + float2(0, 1), zd) - P; float3 N = normalize(cross(ey, ex)); float3 V = -normalize(P); if (dot(N, V) < 0) N = -N;
    float R = 1.1; float rp = min(R / (z * length(F.cam_u.xyz)) * F.size.y * 0.5, 90.0); if (rp < 2.5) { out.write(half4(1, half(z), 0, 0), id); return; } float nz = ign(float2(id), F.jit.w), n2 = ign(float2(id.yx) + 17.0, F.jit.w); float vis = 0;
    for (int s = 0; s < 2; s++) { float a = (s + nz) * 1.5707963; float2 dir = float2(cos(a), sin(a)); float3 D = normalize(F.cam_r.xyz * (F.size.w / F.size.z) * 0 + normalize(F.cam_r.xyz) * dir.x - normalize(F.cam_u.xyz) * dir.y); float3 od = D - V * dot(D, V); float3 ax = normalize(cross(od, V)); float3 pn = N - ax * dot(N, ax); float pl = max(length(pn), 1e-4); float cn = saturate(dot(pn, V) / pl); float g = sign(dot(od, pn)) * acos(cn); float hz[2];
        for (int k = 0; k < 2; k++) { float sg = k ? 1.0 : -1.0; float lo = cos(g + sg * 1.5707963); float h = lo; for (int i = 0; i < 4; i++) { float f = (i + n2) / 4; f = f * f + 1.5 / rp; float2 q = px + dir * (sg * f * rp); int2 qi = clamp(int2(q), 0, mx); float dq = dt.read(uint2(qi)).r; if (dq <= 0) continue; float3 S = vpos(F, float2(qi) + 0.5, nr / dq) - P; float l = length(S); float c = dot(S, V) / max(l, 1e-4); float w = saturate(1 - sq(l / R)); h = max(h, mix(lo, c, w)); } hz[k] = acos(clamp(h, -1.0, 1.0)); }
        float h0 = g + max(-hz[0] - g, -1.5707963), h1 = g + min(hz[1] - g, 1.5707963); vis += pl * 0.25 * ((cn + 2 * h0 * sin(g) - cos(2 * h0 - g)) + (cn + 2 * h1 * sin(g) - cos(2 * h1 - g))); }
    out.write(half4(half(saturate(vis * 0.5)), half(min(z, 60000.0)), 0, 0), id);
}
kernel void ao_blur_cs(uint2 id [[thread_position_in_grid]], constant Frame& F [[buffer(0)]], texture2d<half> in [[texture(0)]], texture2d<half, access::write> out [[texture(1)]]) {
    int2 hs = int2(F.size.xy * 0.5); if (any(int2(id) >= hs)) return; half2 c = in.read(id).rg; float s = 0, w = 0; for (int y = -2; y <= 1; y++) for (int x = -2; x <= 1; x++) { half2 q = in.read(uint2(clamp(int2(id) + int2(x, y), 0, hs - 1))).rg; float k = saturate(1 - abs(float(q.g - c.g)) / (0.04 * float(c.g) + 0.02)) + 1e-3; s += q.r * k; w += k; } out.write(half4(half(s / w), c.g, 0, 0), id); }
// Directions and samples per direction: two of four as designed, one of four, or three of six.
constant bool AO_LESS_ [[function_constant(8)]]; constant bool AO_MORE_ [[function_constant(9)]];
constant bool AO_LESS = is_function_constant_defined(AO_LESS_) && AO_LESS_; constant bool AO_MORE = is_function_constant_defined(AO_MORE_) && AO_MORE_;
constant int AO_DIRS = AO_LESS ? 1 : AO_MORE ? 3 : 2; constant int AO_STEPS = AO_MORE ? 6 : 4;
constant float AO_TURN = AO_LESS ? 3.1415927 : AO_MORE ? 1.0471976 : 1.5707963; constant float AO_SHARE = AO_LESS ? 1.0 : AO_MORE ? 0.33333333 : 0.5;
// The same occlusion for less memory traffic: the far steps read a half-size copy of the depth (`ao_half_cs`, metres, 0 = sky) instead of single texels
// spread over the full-size one. Normal and centre still come from full resolution.
kernel void ao_half_cs(uint2 id [[thread_position_in_grid]], constant Frame& F [[buffer(0)]], texture2d<float> dt [[texture(0)]], texture2d<float, access::write> out [[texture(1)]]) {
    if (any(float2(id) >= floor(F.size.xy * 0.5))) return; float d = dt.read(id * 2).r; out.write(float4(d > 0 ? F.sun.w / d : 0), id); }
kernel void ao2_cs(uint2 id [[thread_position_in_grid]], constant Frame& F [[buffer(0)]], texture2d<float> dt [[texture(0)]], texture2d<half, access::write> out [[texture(1)]], texture2d<float> zh [[texture(2)]]) {
    float2 hs = floor(F.size.xy * 0.5); if (any(float2(id) >= hs)) return; uint2 p = id * 2; int2 mx = int2(F.size.xy) - 1, hm = int2(hs) - 1; float d0 = dt.read(p).r; if (d0 <= 0) { out.write(half4(1, 0, 0, 0), id); return; } float nr = F.sun.w; float z = nr / d0; float2 px = float2(p) + 0.5; float3 P = vpos(F, px, z);
    float zl = nr / max(dt.read(uint2(clamp(int2(p) - int2(1, 0), 0, mx))).r, 1e-6), zr = nr / max(dt.read(uint2(clamp(int2(p) + int2(1, 0), 0, mx))).r, 1e-6), zu = nr / max(dt.read(uint2(clamp(int2(p) - int2(0, 1), 0, mx))).r, 1e-6), zd = nr / max(dt.read(uint2(clamp(int2(p) + int2(0, 1), 0, mx))).r, 1e-6);
    float3 ex = abs(zl - z) < abs(zr - z) ? P - vpos(F, px - float2(1, 0), zl) : vpos(F, px + float2(1, 0), zr) - P; float3 ey = abs(zu - z) < abs(zd - z) ? P - vpos(F, px - float2(0, 1), zu) : vpos(F, px + float2(0, 1), zd) - P; float3 N = normalize(cross(ey, ex)); float3 V = -normalize(P); if (dot(N, V) < 0) N = -N;
    float R = 1.1; float rp = min(R / (z * length(F.cam_u.xyz)) * F.size.y * 0.5, 90.0); if (rp < 2.5) { out.write(half4(1, half(z), 0, 0), id); return; } float nz = ign(float2(id), F.jit.w), n2 = ign(float2(id.yx) + 17.0, F.jit.w); float vis = 0; float3 cr = normalize(F.cam_r.xyz), cu = normalize(F.cam_u.xyz); half3 Vh = half3(V);
    for (int s = 0; s < AO_DIRS; s++) { float a = (s + nz) * AO_TURN; float ca, sa = sincos(a, ca); float2 dir = float2(ca, sa); float3 D = cr * dir.x - cu * dir.y; float3 od = D - V * dot(D, V); float3 ax = normalize(cross(od, V)); float3 pn = N - ax * dot(N, ax); float pl = max(length(pn), 1e-4); float cn = saturate(dot(pn, V) / pl); float g = sign(dot(od, pn)) * acos(cn); float sg0 = sin(g); float hz[2];
        for (int k = 0; k < 2; k++) { float sg = k ? 1.0 : -1.0; half lo = half(-sg * sg0), h = lo; for (int i = 0; i < AO_STEPS; i++) { float f = (i + n2) / AO_STEPS; float2 q = float2(id) + 0.5 + dir * (sg * (f * f * rp * 0.5 + 1.0)); int2 qi = clamp(int2(q), 0, hm); float zq = zh.read(uint2(qi)).r; if (zq <= 0 || all(qi == int2(id))) continue; float3 S = vpos(F, float2(qi) * 2 + 0.5, zq) - P; float l2 = dot(S, S); if (l2 > R * R) continue; half il = half(rsqrt(max(l2, 1e-8))); half c = dot(half3(S), Vh) * il; half w = half(1 - l2 / (R * R)); h = max(h, mix(lo, c, w)); } hz[k] = acos(clamp(float(h), -1.0, 1.0)); }
        float h0 = g + max(-hz[0] - g, -1.5707963), h1 = g + min(hz[1] - g, 1.5707963); vis += pl * 0.25 * ((cn + 2 * h0 * sg0 - cos(2 * h0 - g)) + (cn + 2 * h1 * sg0 - cos(2 * h1 - g))); }
    out.write(half4(half(saturate(vis * AO_SHARE)), half(min(z, 60000.0)), 0, 0), id);
}
// `ao_blur_cs` with four gathers per channel instead of sixteen reads.
kernel void ao_blur2_cs(uint2 id [[thread_position_in_grid]], constant Frame& F [[buffer(0)]], texture2d<half> in [[texture(0)]], texture2d<half, access::write> out [[texture(1)]]) {
    int2 hs = int2(F.size.xy * 0.5); if (any(int2(id) >= hs)) return; half2 c = in.read(id).rg; if (c.g <= 0) { out.write(half4(1, c.g, 0, 0), id); return; } half s = 0, w = 0, ik = 1.0h / (0.04h * c.g + 0.02h); float2 k = 1.0 / float2(in.get_width(), in.get_height()), top = float2(hs) - 1.0;
    for (int y = 0; y < 2; y++) for (int x = 0; x < 2; x++) { float2 uv = clamp(float2(id) + float2(x, y) * 2 - 1.0, 1.0, top) * k; half4 a = in.gather(s_pt, uv, int2(0), component::x), z = in.gather(s_pt, uv, int2(0), component::y); half4 q = saturate(1.0h - abs(z - c.g) * ik) + 1e-3h; s += dot(a, q); w += dot(q, half4(1)); }
    out.write(half4(s / w, c.g, 0, 0), id); }
