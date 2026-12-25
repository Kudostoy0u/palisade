constant bool K_DYN [[function_constant(0)]];
constant bool K_SKIN [[function_constant(1)]];
constant bool K_CUT [[function_constant(2)]];
constant bool K_FX [[function_constant(3)]];    // dithered LOD fade, build-in dissolve, cracks, flash
constant bool K_HERO_ [[function_constant(4)]];                                    // own unique textures instead of the tiling set
constant bool K_HERO = is_function_constant_defined(K_HERO_) && K_HERO_;
constant bool K_FXV = K_FX && K_DYN;

struct StaticInst { float4 r0, r1, r2; uchar4 tint; uint seed; float2 yr; };       // 3x4 rows
struct DynInst { float4x4 xf, prev; float4 tint, tint2, fx; };                    // tint.w = bone base, tint2.w = packed object-space y range
struct VO {
    float4 pos [[position]]; float3 prev; float2 uv; half3 nrm; half3 col; half ao; half emis;
    uint2 mt [[flat]];            // material, fade code
    float3 tan [[function_constant(K_HERO)]];
    float3 op [[function_constant(K_FXV)]]; half4 fx [[flat, function_constant(K_FXV)]]; float2 yr [[flat, function_constant(K_FXV)]];
};
// Mirror of pal_core::hero::tangent.
inline float3 hero_tan(float3 n, float w) { float s = n.z >= 0 ? 1.0 : -1.0, a = -1 / (s + n.z), b = n.x * n.y * a; float th = w * M_PI_F; return float3(1 + s * n.x * n.x * a, s * b, -s * n.x) * cos(th) + float3(b, s + n.y * n.y * a, -n.y) * sin(th); }
struct Placed { float3 wp, pp; float3 n, t; half3 col; float3 op; half4 fx; float2 yr; uint fade; float lift; float in; /* 0..1: the watched actor stands inside this plant */  float tread = 0; };
// list entry: bits 0..21 instance, 22 fade-in, 23 tint-all, 24..31 fade
inline Placed place(uint vid, uint iid, constant Frame& F, const device Vtx* V, const device uint* list, const device StaticInst* SI, const device DynInst* DI, const device Skin* S, const device float4x4* B, const device float4x4* PB, const device short4* TR) {
    Placed o; const device Vtx& v = V[vid]; uint e = list[iid]; uint id = e & 0x3fffff; o.fade = e >> 22; bool all = (e >> 23) & 1;
    float3 p = float3(v.pos); float4 nw = unpack_snorm4x8_to_float(v.nrm); float3 n = nw.xyz; float3 pp = p; float3 tg = 0; if (K_HERO) { n = normalize(n); tg = hero_tan(n, nw.w); } o.t = 0; half3 c = to_lin(half3(v.col.xyz) / 255.0h); o.op = p; o.fx = half4(1, 0, 0, 0); o.yr = 0; o.in = 0; o.lift = 0;
    bool b0 = all || (v.m.w & 1), b1 = v.m.w & 2; float wnd = v.m.y / 255.0;
    if (K_DYN) { const device DynInst& I = DI[id];
        if (K_SKIN) { uint base = as_type<uint>(I.tint.w); uchar4 j = S[vid].j; float4 w = float4(S[vid].w) / 255.0; w /= max(dot(w, 1.0), 1e-3); float4 q = float4(p, 1); float3 a = 0, b = 0, m = 0, tt = 0;
            for (int k = 0; k < 4; k++) if (w[k] > 0) { const device float4x4& M = B[base + j[k]]; a += (M * q).xyz * w[k]; b += (PB[base + j[k]] * q).xyz * w[k]; m += (M * float4(n, 0)).xyz * w[k]; if (K_HERO) tt += (M * float4(tg, 0)).xyz * w[k]; } p = a; pp = b; n = m; if (K_HERO) tg = tt; }
        float3 X = I.xf[0].xyz, Y = I.xf[1].xyz, Z = I.xf[2].xyz; o.wp = (I.xf * float4(p, 1)).xyz; o.pp = (I.prev * float4(pp, 1)).xyz;
        n = cross(Y, Z) * n.x + cross(Z, X) * n.y + cross(X, Y) * n.z; if (dot(cross(X, Y), Z) < 0) n = -n; if (K_HERO) o.t = normalize((I.xf * float4(tg, 0)).xyz + 1e-6);
        if (b0) c *= half3(I.tint.xyz); if (b1) c *= half3(I.tint2.xyz); o.fx = half4(I.fx); o.yr = unpack_unorm2x16_to_float(as_type<uint>(I.tint2.w)) * 64.0 - 32.0;
    } else { const device StaticInst& I = SI[id]; float4 q = float4(p, 1); o.wp = float3(dot(I.r0, q), dot(I.r1, q), dot(I.r2, q)); o.pp = o.wp; n = float3(dot(I.r0.xyz, n), dot(I.r1.xyz, n), dot(I.r2.xyz, n)); if (wnd > 0 && F.near.x > 0.0) { float3 at = F.cam.xyz + F.cam_f.xyz * F.near.x - F.cam_r.xyz * 0.5; float tall = saturate((I.yr.y - 3.0) * 0.4); o.in = 1 - smoothstep(1.2 + 1.2 * tall, 1.9 + 1.6 * tall, length(at.xz - float2(I.r0.w, I.r2.w))); o.in = min(o.in, 0.99f); if (I.yr.x > 0) o.in = 1; if (I.yr.x < 0) o.in = 0; /* airy tree */ } if (b0) c *= to_lin(half3(I.tint.xyz) / 255.0h); }
    float4 bend = 0; float crushed = 0; float up = 0; if (!K_DYN && wnd > 0 && F.wind.w > 0) { up = o.wp.y - SI[id].r1.w; float2 e = o.wp.xz - F.cam.xz; if (up > 0 && up < 3.4 && dot(e, e) < 62.0 * 62.0) { bend = trace_at(TR, o.wp.xz); /* a wheel has been here (trace.rs, TOP) */ crushed = wheels(bend, F.cam.w - F.prev_cam.w); bend *= (1 + 0.24 * sin(o.wp.x * 9.1 + sin(o.wp.z * 7.3) * 2)); } /* no two stalks answer alike */ if (up > 0) { bend.xy *= smoothstep(0.10, 0.50, length(bend.xy)); bend.zw *= smoothstep(0.10, 0.50, length(bend.zw)); } }
    if (wnd > 0) { float3 q = o.wp; o.wp += wind_off(F, q, wnd, F.cam.w); o.pp += wind_off(F, q, wnd, F.prev_cam.w); o.wp += lean(bend.xy, up, wnd); o.pp += lean(bend.zw, up, wnd); if (up > 0) { /* into the soil: lying on it they would still cover it */ float2 low = (max(float2(o.wp.y, o.pp.y) - (q.y - up), 0.0f) + 0.25) * crushed; o.wp.y -= low.x; o.pp.y -= low.y; } if (!K_DYN) { float top = SI[id].yr.x, root = SI[id].r1.w; if (top > 0) { float d = max(q.y - root, 0.0f) * (1 - duck(F, q, root, top)); o.wp.y -= d; o.pp.y -= d; if (F.near.x > 0.0) o.lift = dip(F, q); } } }
    /* stalks lying over show their shaded side */ o.tread = saturate(length(bend.xy) * 1.1); o.n = normalize(n); o.col = c * half(1 - 0.44 * o.tread); return o;
}
// The same for solid things (lamps, handrails, posts): F.near.y is how wide the cone may be at the actor before it meets anything with a collider, so a wall never thins.
// Mirror of LENS_* in pal_move/camera.rs.
inline float lens_view(constant Frame& F, float3 rel) {
    float z = dot(rel, F.cam_f.xyz), c = F.near.x, k = saturate(z / c), w = mix(0.15, F.near.y, k); float3 q = rel - F.cam_f.xyz * z + normalize(F.cam_r.xyz) * (0.34 * k);
    return max(smoothstep(w * 0.7, w, length(q)), smoothstep(c - 0.6, c - 0.35, z));
}
// 0..1: how much stays of a solid thing on the lens's side of an open house wall. Mirror of CameraRig::holes.
inline float hole_view(constant Frame& F, float3 rel) {
    float3 p = F.cam.xyz + rel; float r = 1.0 - smoothstep(F.holes[2].w - 0.5, F.holes[2].w, distance(p, F.holes[2].xyz)), gone = 0.0;
    for (int i = 0; i < 2; i++) if (dot(F.holes[i].xyz, p) + F.holes[i].w > 0.0) gone = max(gone, length(F.holes[i].xyz));
    return 1.0 - gone * r;
}
vertex VO mesh_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame& F [[buffer(0)]], const device Vtx* V [[buffer(1)]], const device uint* list [[buffer(2)]],
    const device StaticInst* SI [[buffer(3)]], const device DynInst* DI [[buffer(4)]], const device Skin* S [[buffer(5)]], const device float4x4* B [[buffer(6)]], const device float4x4* PB [[buffer(7)]], const device short4* TR [[buffer(9)]]) {
    Placed p = place(vid, iid, F, V, list, SI, DI, S, B, PB, TR); const device Vtx& v = V[vid]; VO o; o.pos = F.vp * float4(p.wp, 1); o.prev = (F.prev_vp * float4(p.pp, 1)).xyw; o.uv = v.uv; o.nrm = half3(p.n); o.col = p.col; o.ao = max(v.col.w / 255.0h, half(0.86 * p.lift)); o.emis = v.m.z / 255.0h;
    if (K_HERO) o.tan = p.t;
    // solid hearts and twigs of bushes (opaque, but swaying) go with the leaves around them
    if (!K_DYN && !K_CUT && v.m.y > 0 && SI[list[iid] & 0x3fffff].yr.y < 3.0 && SI[list[iid] & 0x3fffff].yr.x >= 0.0 /* a tub: leaves and core by the rule for solid things */) { float3 rel = p.wp - F.cam.xyz; if (dot(rel, F.cam_f.xyz) < max(F.near.x + LEAF_OUT, LEAF_NEAR) && leaf_view(F, rel, p.in) < 0.5) o.pos = float4(NAN); }
    o.mt = uint2(v.m.x | (uint(p.in * 255.0) << 16), p.fade); if (K_SKIN) o.mt.x |= uint((v.m.w >> 2) & 7) << 8; if (K_FXV) { o.op = p.op; o.fx = p.fx; o.yr = p.yr; } return o;
}
// true = drop this pixel. Complementary halves of the dither pattern are used by the outgoing and incoming LOD.
inline bool lod_drop(uint code, float2 px, float frame) { uint f = (code >> 2) & 63; if (f >= 63) return false; float t = (f + 0.5) / 63.0, n = ign(px, frame); return (code & 1) ? n > t : n <= t; }
struct Cracks { float line, shade; };
inline Cracks cracks(texture2d<half> noise, float3 op, float3 n, float dmg) { float3 a = abs(n); float2 u = a.y > max(a.x, a.z) ? op.xz : a.x > a.z ? op.zy : op.xy; float2 w = float2(noise.sample(s_rep, u * 0.11).r, noise.sample(s_rep, u * 0.11 + 0.5).r) - 0.5; half4 s = noise.sample(s_rep, u * 0.13 + w * 0.10); float m = noise.sample(s_rep, u * 0.05).r;
    float th = dmg * 0.085 * smoothstep(0.75 - dmg * 0.6, 0.95 - dmg * 0.5, m + 0.25); Cracks c; c.line = 1 - smoothstep(th * 0.55, th + 0.004, float(s.g)); c.line *= step(0.02, dmg); c.shade = 1 - 0.35 * dmg * smoothstep(0.3, 0.7, m); return c; }
struct MatS { half4 alb; half3 n; half rough, ao; };
inline half3 cot_normal(float3 N, float3 dpx, float3 dpy, float2 ux, float2 uy, float2 t) {
    float3 p2 = cross(dpy, N), p1 = cross(N, dpx); float3 T = p2 * ux.x + p1 * uy.x, B = p2 * ux.y + p1 * uy.y; t *= dot(dpx, p2) < 0 ? -1.0f : 1.0f; float k = rsqrt(max(max(dot(T, T), dot(B, B)), 1e-20)); return half3(normalize(T * (t.x * k) + B * (t.y * k) + N * sqrt(max(1 - dot(t, t), 0.05))));
}
// Wheel lines, ruts and ragged edges lie a little above the ground and are full of holes. For everything that reads the depth later they
// count as the ground itself: from a low angle the step at every hole looked like a cliff to the occlusion, and dark clouds lay on the tar.
constant uint ROAD_WEAR = 64;                       // Mat::RoadWear
constant float LIE_TAR = 0.01, LIE_GROUND = 0.025;  // metres above it, as material.rs asks for
inline float lying_depth(float depth, uint mat, float above) { float lift = mat == ROAD_WEAR ? LIE_TAR : LIE_GROUND; return above > 0.1 ? depth * above / (above + lift) : depth; }
// Leaves close to the lens go in clumps. Off switch: false, then they thin out as single dots again.
constant bool LEAF_CLUMPS = true;
// ---- colourways of people: mirror of pal_core::colourway::recolour. The table lies behind the materials in the same buffer, 8 words a row; mats[0].p2 >> 8 is where it starts.
inline half3 way_col(uint w) { return to_lin(half3(uint3(w, w >> 8, w >> 16) & 255) / 255.0h); }
inline half3 way_shift(half3 a, half3 from, half3 to) { const half3 L = half3(0.2126h, 0.7152h, 0.0722h); half r = clamp((dot(a, L) + 0.004h) / (dot(from, L) + 0.004h), 0.0h, 2.2h); return saturate(to * r + (a - from * r) * 0.35h); }
half3 recolour(half3 a, uint code, uint cls, uint group, half metal, float y, constant MatU* mats) {
    constant uint* T = (constant uint*)(mats + (mats[0].p2 >> 8)); uint row = code & 127, who = code >> 7;               // OUTFITS * WAYS = 128
    if (cls == 2 || cls == 3) { if (who == 0) return a; constant uint* made = T + (128 + (row >> 3)) * 8; constant uint* p = T + (144 + who) * 8; return cls == 2 ? saturate(a * way_col(p[0]) / max(way_col(made[0]), 0.01h)) : way_shift(a, way_col(made[1]), way_col(p[1])); }
    if ((row & 7) == 0 || metal > 0.5h) return a; constant uint* R = T + row * 8; const float3 LUM = float3(0.2126, 0.7152, 0.0722); float la = dot(float3(a), LUM) + 0.004; float3 ra = sqrt(float3(a)), sum = 0; float all = 0, best = 9; float4 far; half3 key[4];
    const float foot = float(R[0] >> 24) * 0.01, tight = cls == 4 ? 110.0 : 55.0, reach = cls == 4 ? 2.2 : 3.0;
    for (int g = 0; g < 4; g++) { half3 f = way_col(R[g]); key[g] = f; float lf = dot(float3(f), LUM) + 0.004; float3 h = ra * sqrt(clamp(lf / la, 0.4, 2.5)) - sqrt(float3(f)); float l = sqrt(la) - sqrt(lf); float d = 0.40 * l * l + 2.7 * dot(h, h); /* at_home: darker than the cloth it was made in is dirt or a fold */ if (group == uint(g + 1)) d = mix(max(d - 0.06, 0.0), d * 0.015, saturate((1 - la / lf) * 4)); else if (g == 3 && group > 0) d += 0.3; far[g] = d; best = min(best, far[g]); }
    for (int g = 0; g < 4; g++) { half3 f = key[g]; float w = exp((best - far[g]) * 300.0); half3 to = g == 0 && y < foot ? to_lin(half3(uint3(R[1], R[2], R[3]) >> 24) / 255.0h) : (g & 1) && y < foot * 0.4 ? f : way_col(R[4 + g]); sum += float3(way_shift(a, f, to)) * w; all += w; }
    return mix(a, half3(sum / all), half(min(exp(-best * tight) * reach, 1.0)));
}
fragment GB mesh_fs(VO in [[stage_in]], bool front [[front_facing]], constant Frame& F [[buffer(0)]], constant MatU* mats [[buffer(1)]], texture2d_array<half> albT [[texture(0)]], texture2d_array<half> nrmT [[texture(1)]], texture2d<half> noise [[texture(2)]],
    const device float* H [[buffer(2)]], texture2d<half> spA [[texture(5)]], texture2d<half> tintT [[texture(7)]],
    texture2d_array<half> albH [[texture(14)]], texture2d_array<half> nrmH [[texture(15)]], constant uint4& hero [[buffer(3), function_constant(K_HERO)]], texture2d_array<half> hAlb [[texture(11), function_constant(K_HERO)]], texture2d_array<half> hNrm [[texture(12), function_constant(K_HERO)]], texture2d_array<half> hOrm [[texture(13), function_constant(K_HERO)]]) {
    if (K_FX && lod_drop(in.mt.y, in.pos.xy, F.jit.w)) discard_fragment();
    if (K_FX && !K_DYN && !K_CUT && !(in.mt.y & 256u) /* slim.rs: goes whole */ && F.near.y > 0.0 && in.pos.w * F.near.x > 1.0 /* pos.w is 1 / depth */ && ign(in.pos.xy, F.jit.w) >= lens_view(F, px_ray(F, in.pos.xy) / in.pos.w)) discard_fragment(); // ign < 1, so 1 keeps every pixel
    if (K_FX && !K_DYN && F.holes[2].w > 0.0 && ign(in.pos.xy, F.jit.w) >= hole_view(F, px_ray(F, in.pos.xy) / in.pos.w)) discard_fragment();
    if (K_FXV && in.fx.z < -0.004h && ign(in.pos.xy, F.jit.w) < -float(in.fx.z)) discard_fragment(); // camera inside the player's own space: see-through by dither, the temporal pass turns it into an even veil
    MatU M = mats[in.mt.x & 0xff]; uint L = M.slot & 127; bool hi = M.slot & 128; /* flat per triangle, so derivatives survive the branch */ float mb = F.jit.z; half4 a = 1; if (K_HERO) { uint way = 0; if (K_FXV && !K_SKIN) /* people: fx.y is a colourway, below */ way = min(uint(max(-in.fx.y, 0.0h) + 0.5h), hero.x - 1); a = hAlb.sample(s_aniso, in.uv, way, bias(mb)); } else if (hi) a = albH.sample(s_aniso, in.uv, L, bias(mb)); else a = albT.sample(s_aniso, in.uv, L, bias(mb));
    if (K_CUT) { if (a.a < 0.5h) discard_fragment(); if (!K_SKIN && in.pos.w * max(F.near.x + LEAF_OUT, LEAF_NEAR) > 1.0 && (M.flags & M_FOLIAGE)) {
        float3 rel = px_ray(F, in.pos.xy) / in.pos.w; float keep = leaf_view(F, rel, float(in.mt.x >> 16) / 255.0), at = ign(in.pos.xy, F.jit.w);
        if (LEAF_CLUMPS && keep < 0.999) { // clumps of about 25 cm, fixed in the world so that nothing swims; only their rims are dithered
            float3 q = F.cam.xyz + rel; float clump = saturate((float(noise.sample(s_rep, (q.xz + q.y * float2(0.71, -0.53)) * 0.1, level(0)).a) - 0.24) * 1.9); at = mix(clump, at, 0.22); }
        if (at >= keep) discard_fragment(); } }
    half4 t; half3 orm = 0; if (K_HERO) { half2 q = hNrm.sample(s_aniso, in.uv, 0, bias(mb)).rg; orm = hOrm.sample(s_aniso, in.uv, 0, bias(mb)).rgb; t = half4(q, orm.g, orm.r); } else if (hi) t = nrmH.sample(s_aniso, in.uv, L, bias(mb)); else t = nrmT.sample(s_aniso, in.uv, L, bias(mb)); float3 ray = px_ray(F, in.pos.xy);
    if (!K_CUT && !K_HERO && M.brk > 0) { float3 q = K_FXV ? in.op : F.cam.xyz + ray / in.pos.w; float2 q2 = q.xz + q.y * float2(0.71, -0.53); half4 nb = noise.sample(s_rep, q2 * 0.021); float2 u2 = float2(in.uv.x * 0.81 - in.uv.y * 0.586, in.uv.x * 0.586 + in.uv.y * 0.81) * 0.43 + 0.17; half4 a2, t2; if (hi) { a2 = albH.sample(s_aniso, u2, L, bias(mb)); t2 = nrmH.sample(s_aniso, u2, L, bias(mb)); } else { a2 = albT.sample(s_aniso, u2, L, bias(mb)); t2 = nrmT.sample(s_aniso, u2, L, bias(mb)); } half2 m2 = t2.xy - 0.5h; t2.xy = half2(m2.x * 0.81h + m2.y * 0.586h, -m2.x * 0.586h + m2.y * 0.81h) + 0.5h;
        half k = smoothstep(0.38h, 0.62h, nb.r + (a2.a - a.a) * 0.25h) * 0.8h; a = mix(a, a2, k); t = mix(t, t2, k); a.rgb *= 0.88h + 0.24h * nb.b; }
    half3 N = normalize(in.nrm); bool fol = M.flags & M_FOLIAGE; if (!front && !fol) N = -N;
    float3 wp = F.cam.xyz + ray / in.pos.w; float3 dpx = dfdx(ray / in.pos.w), dpy = dfdy(ray / in.pos.w);
    float2 tn = float2(t.xy) * 2 - 1; half3 n; if (K_HERO) { float3 hn = float3(in.nrm) * (front ? 1.0 : -1.0); n = half3(normalize(tn.x * in.tan + tn.y * cross(float3(in.nrm), in.tan) + sqrt(max(1 - dot(tn, tn), 0.0)) * hn)); } else n = cot_normal(float3(N), dpx, dpy, dfdx(in.uv), dfdy(in.uv), tn * (fol ? 0.5 : 1.0));
    half3 alb = a.rgb * in.col; half rough = t.b, ao = in.ao * mix(0.35h, 1.0h, t.a); half metal = K_HERO ? orm.b : M.metal; half3 em = in.col * in.emis * 8.0h * (K_HERO ? a.rgb : mix(a.rgb, half3(1), 0.5h)); /* baked: the colour of the lamp is in the texture */ if (M.flags & M_EMISSIVE) em += (K_HERO ? alb : in.col) * 1.5h;
    if (K_SKIN && K_FXV && in.fx.y < -0.5h) { uint wc = M.p2 & 255; if (wc) { alb = recolour(alb, uint(-in.fx.y + 0.5h), wc, (in.mt.x >> 8) & 7, metal, in.yr.y - in.yr.x > 1.2 ? in.op.y : 9.0 /* a cape lies flat in its own space: no feet */, mats); } }
    half cls = fol ? 1 : (M.flags & M_SKIN) ? 2 : 0; half spec = M.spec;
    if (fol) { /* leaves: open the darks but keep the hue, and let the crown self-shadow without going black */ half m = max3(alb.r, alb.g, alb.b); alb *= min(pow(max(m, 0.004h), -0.34h) * 0.60h, 3.2h); ao = 0.42h + 0.58h * ao; }
    if (K_FXV) { float y = (in.op.y - in.yr.x) / max(in.yr.y - in.yr.x, 0.1);
        if (in.fx.x < 0.999h) { float2 u = abs(in.nrm.y) > 0.7h ? in.op.xz : float2(in.op.x + in.op.z, in.op.y); float pl = (u.x + u.y * 0.09) * 3.1, pi_ = floor(pl); uint ps = uint(int(pi_) + 512) * 7919u; float r0 = hash01(ps), r1 = hash01(ps); float cell = r0 * 0.75 + (r1 > 0.5 ? fract(pl) : 1 - fract(pl)) * 0.45 * r1; /* splintered plank ends, each with its own length and slant */ float edge = in.fx.x * 1.42 - y - cell * 0.34; if (edge < 0) discard_fragment(); em += half3(1.0, 0.62, 0.26) * half(3.0 * smoothstep(0.10, 0.0, edge) * (1 - in.fx.x)); }
        if (in.fx.z > 0.01h && !fol) { /* above 1: the mesh itself shows the wear from a third lost on; hairlines say "hit" before that and grow no further */ bool worn = in.fx.z > 1; float dm = worn ? float(in.fx.z) - 1 : float(in.fx.z), dl = worn ? min(dm, 0.33) * 0.7 : dm; /* the pattern lies in the mesh's own space, so its face direction must too: with the world normal every turned wall got stripes */ float3 on = cross(dfdx(in.op), dfdy(in.op)); Cracks c = cracks(noise, in.op, on * rsqrt(max(dot(on, on), 1e-20)), dl); c.shade = 1 - (1 - c.shade) * dm / max(dl, 1e-3); alb *= half(mix(c.shade, worn ? 0.5 : 0.12, c.line)); c.line *= worn ? 0.5 : 1.0; rough = mix(rough, 0.95h, half(c.line)); spec *= half(1 - c.line); }
        em += K_SKIN ? half3(1.0, 0.95, 0.85) * in.fx.w * 0.9h : (alb * half3(0.62, 0.56, 0.46) + half3(0.045, 0.040, 0.032)) * in.fx.w; /* things that are hit light up in their own colour: under automatic fire the flash never fades, plain white hid the material */ }
    // where the world meets the ground: a thin, uneven line of earth on everything upright; grass only creeps onto the flat parts of rocks lying in it
    if (!K_DYN && !K_CUT && !fol && F.terr.x > -9e4) { bool rock = (in.mt.x & 0xff) == 5; /* Mat::Rock */ float hg = wp.y - hgt_tri(H, F, wp.xz); float up = rock ? smoothstep(0.72, 0.95, float(N.y)) : 0; if (hg < 0.8 && hg > -0.5 && (up > 0 || (hg < 0.3 && N.y < 0.6h))) {
        float nb = float(noise.sample(s_rep, wp.xz * 0.31 + wp.y * 0.23).r) - 0.5; half lo = half(smoothstep(0.17, 0.0, hg + nb * 0.22) * (1 - up) * 0.55); alb *= mix(half3(1), half3(0.50, 0.42, 0.33), lo); rough = mix(rough, 0.95h, lo);
        half k = half(smoothstep(0.62, 0.0, hg + nb * 0.55) * up * 0.85); if (k > 0.01h) { float2 suv = ((wp.xz - F.terr.xy) * F.terr.z + 0.5) / F.terr.w; half4 sp = spA.sample(s_lin, suv); half3 tc = tintT.sample(s_lin, suv).rgb * 1.9922h;
            half3 gc = (half3(0.165, 0.33, 0.055) * grass_tone(noise, wp.xz).c * 1.25h * sp.x + half3(0.45, 0.42, 0.13) * sp.y + half3(0.24, 0.155, 0.085) * sp.z + half3(0.70, 0.54, 0.30) * sp.w) / max(sp.x + sp.y + sp.z + sp.w, 0.2h) * tc; alb = mix(alb, gc, k); rough = mix(rough, 0.95h, k); n = normalize(mix(n, half3(0, 1, 0), k * 0.5h)); } } }
    GB o; o.hdr = half4(em, 0); o.alb = half4(alb, ao); o.nrm = half4(oct_enc(n), rough, cls / 3.0h); o.misc = half4(metal, spec, K_SKIN ? 1.0 : K_DYN ? 0.75 : 0.0, K_SKIN || K_DYN ? half(M.look) : (M.flags & 32) != 0 ? 1.0h : 0.0h); // Keep the person class (> 0.9), reserving 0.95 for living bodies. Only the nearest fragment survives.
    if (K_SKIN && K_FXV && in.fx.x > 1.5h) o.misc.z = 0.95h;
    o.mot = motion(F, in.pos.xy, in.prev); o.depth = K_CUT && !K_DYN && !fol && N.y > 0.7h ? lying_depth(in.pos.z, in.mt.x & 0xffff, F.cam.y - wp.y) : in.pos.z; return o;
}

// ---- shadows ----
struct SO { float4 pos [[position]]; float2 uv [[function_constant(K_CUT)]]; uint mt [[flat, function_constant(K_CUT)]]; };
vertex SO shadow_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame& F [[buffer(0)]], const device Vtx* V [[buffer(1)]], const device uint* list [[buffer(2)]], const device StaticInst* SI [[buffer(3)]], const device DynInst* DI [[buffer(4)]],
    const device Skin* S [[buffer(5)]], const device float4x4* B [[buffer(6)]], const device float4x4* PB [[buffer(7)]], const device short4* TR [[buffer(9)]], constant float4x4& SVP [[buffer(8)]]) {
    Placed p = place(vid, iid, F, V, list, SI, DI, S, B, PB, TR); SO o; if (K_DYN && !K_SKIN && p.fx.x < 0.999h) p.wp.y -= max(0.0f, (p.op.y - p.yr.x) - (p.yr.y - p.yr.x) * float(p.fx.x) * 1.1f); o.pos = SVP * float4(p.wp, 1); if (K_CUT) { o.uv = V[vid].uv; o.mt = V[vid].m.x; } return o;
}
fragment void shadow_fs(SO in [[stage_in]], constant MatU* mats [[buffer(1)]], texture2d_array<half> albT [[texture(0)]]) { if (K_CUT && albT.sample(s_rep, in.uv, mats[in.mt].slot & 127).a < 0.5h) discard_fragment(); }

// ---- forward: glass and build previews ----
struct TOut { half4 c [[color(0)]]; half react [[color(1)]]; };
fragment TOut glass_fs(VO in [[stage_in]], bool front [[front_facing]], constant Frame& F [[buffer(0)]], depth2d_array<float> sm [[texture(3)]], texture2d<half> noise [[texture(2)]]) {
    float3 ray = px_ray(F, in.pos.xy); float3 wp = F.cam.xyz + ray / in.pos.w; float3 v = -normalize(ray); float3 n = normalize(float3(in.nrm)); if (!front) n = -n; n = normalize(n + (float3(noise.sample(s_rep, wp.xy * 0.13 + wp.z * 0.13).rgb) - 0.5) * 0.02);
    float ndv = saturate(dot(n, v)); float fr = 0.05 + 0.95 * pow(1 - ndv, 5.0); float3 r = reflect(-v, n); float3 env = sky_grad(F, r); if (r.y < 0.05) env = mix(env, float3(0.16, 0.22, 0.12) * F.near.z, smoothstep(0.05, -0.1, r.y));
    float streak = smoothstep(0.35, 0.6, fract(dot(wp, float3(0.31, 0.42, 0.31)))) * 0.12; float sh = shadow_at(F, sm, wp, n, 0.5, 0.5, 1); float sp = pow(saturate(dot(r, F.sun.xyz)), 400.0) * 30 * sh;
    float3 c = env * (fr + 0.10 + streak) + F.sun_col.xyz * sp + float3(in.col) * 0.05; float a = saturate(0.24 + fr * 0.7 + streak); float4 ae = aerial(F, wp); c = c * ae.w + ae.xyz * a; if (F.near.x > 0.0) { float k = mix(0.2, 1.0, smoothstep(F.near.x - 0.7, F.near.x - 0.2, 1.0 / in.pos.w)); c *= k; a *= k; } /* a pane between the lens and the actor hardly shows */ if (F.holes[2].w > 0.0) { float k = hole_view(F, ray / in.pos.w); c *= k; a *= k; } TOut o; o.c = half4(half3(c), a); o.react = 0.2; return o;
}
// Build preview: chalk outline over an aqua wash; blocked = coral diagonal hatch; editing = amber wash. (ART_BIBLE: no lattice, no plain blue ghost.)
fragment TOut holo_fs(VO in [[stage_in]], bool front [[front_facing]], constant Frame& F [[buffer(0)]], texture2d<half> noise [[texture(2)]]) {
    float3 ray = px_ray(F, in.pos.xy); float3 v = -normalize(ray); float3 n = normalize(float3(in.nrm)); if (!front) n = -n; float fr = pow(1 - saturate(dot(n, v)), 2.5); float mode = in.fx.y; float y0 = in.yr.x, y1 = in.yr.y;
    float3 on = abs(normalize(cross(dfdx(in.op), dfdy(in.op)) + 1e-9)); /* the side we look at in the mesh's own space: with the world normal a wall turned by 90 degrees lost its side lines */ float2 u = on.y > 0.7 ? in.op.xz : float2(on.x > on.z ? in.op.z : in.op.x, in.op.y); float2 fw = max(fwidth(u), 1e-4); half4 nz = noise.sample(s_rep, u * 0.23), nf = noise.sample(s_rep, u * 1.7);
    float ex = 2.5 - max(abs(in.op.x), abs(in.op.z)); if (on.y <= 0.7) ex = 2.5 - abs(u.x); float ey = min(in.op.y - y0, y1 - in.op.y); if (on.y > 0.7) ey = 9; float e = min(ex, y1 - y0 > 0.5 ? ey : 9.0f) + (float(nz.r) - 0.5) * 0.035; // hand-drawn wobble
    float w = 0.045 + 0.5 * max(fw.x, fw.y); float chalk = smoothstep(w, w * 0.45, abs(e - 0.05)) * smoothstep(0.20, 0.45, float(nf.r) + 0.12); float3 wash = mode < 1.5 ? float3(0.159, 0.745, 0.658) : mode < 2.5 ? float3(1.0, 0.147, 0.069) : float3(1.0, 0.462, 0.063); float a = 0.34, k = 0;
    if (mode > 1.5 && mode < 2.5) { float h = abs(fract((u.x + u.y) * 1.15) - 0.5); float hw = fwidth((u.x + u.y) * 1.15); k = smoothstep(0.17 + hw, 0.17 - hw, h) * (0.75 + 0.25 * float(nf.g)); a = 0.15; }
    a += 0.16 * fr; float3 line = mode < 1.5 ? float3(0.93, 0.90, 0.80) : mode < 2.5 ? float3(1.0, 0.42, 0.30) : float3(1.0, 0.86, 0.60); float3 c = wash * (0.85 + 0.3 * fr) * a + wash * k * 0.42; a += k * 0.42 * (1 - a); { float weak = saturate(float(in.fx.z)); c *= 1 - weak; a *= 1 - weak; chalk *= 1 - 0.77 * weak; } /* fx.z: how much fainter; the outline stays readable */ c = mix(c, line * 1.05, chalk * 0.92); a = mix(a, 1.0, chalk * 0.92);
    TOut o; o.c = half4(half3(c), half(saturate(a))); o.react = 0.6; return o;
}
