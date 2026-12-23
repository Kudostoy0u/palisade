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
struct Placed { float3 wp, pp; float3 n, t; half3 col; float3 op; half4 fx; float2 yr; uint fade; };
// list entry: bits 0..21 instance, 22 fade-in, 23 tint-all, 24..31 fade
inline Placed place(uint vid, uint iid, constant Frame& F, const device Vtx* V, const device uint* list, const device StaticInst* SI, const device DynInst* DI, const device Skin* S, const device float4x4* B, const device float4x4* PB) {
    Placed o; const device Vtx& v = V[vid]; uint e = list[iid]; uint id = e & 0x3fffff; o.fade = e >> 22; bool all = (e >> 23) & 1;
    float3 p = float3(v.pos); float4 nw = unpack_snorm4x8_to_float(v.nrm); float3 n = nw.xyz; float3 pp = p; float3 tg = 0; if (K_HERO) { n = normalize(n); tg = hero_tan(n, nw.w); } o.t = 0; half3 c = to_lin(half3(v.col.xyz) / 255.0h); o.op = p; o.fx = half4(1, 0, 0, 0); o.yr = 0;
    bool b0 = all || (v.m.w & 1), b1 = v.m.w & 2; float wnd = v.m.y / 255.0;
    if (K_DYN) { const device DynInst& I = DI[id];
        if (K_SKIN) { uint base = as_type<uint>(I.tint.w); uchar4 j = S[vid].j; float4 w = float4(S[vid].w) / 255.0; w /= max(dot(w, 1.0), 1e-3); float4 q = float4(p, 1); float3 a = 0, b = 0, m = 0, tt = 0;
            for (int k = 0; k < 4; k++) if (w[k] > 0) { const device float4x4& M = B[base + j[k]]; a += (M * q).xyz * w[k]; b += (PB[base + j[k]] * q).xyz * w[k]; m += (M * float4(n, 0)).xyz * w[k]; if (K_HERO) tt += (M * float4(tg, 0)).xyz * w[k]; } p = a; pp = b; n = m; if (K_HERO) tg = tt; }
        float3 X = I.xf[0].xyz, Y = I.xf[1].xyz, Z = I.xf[2].xyz; o.wp = (I.xf * float4(p, 1)).xyz; o.pp = (I.prev * float4(pp, 1)).xyz;
        n = cross(Y, Z) * n.x + cross(Z, X) * n.y + cross(X, Y) * n.z; if (dot(cross(X, Y), Z) < 0) n = -n; if (K_HERO) o.t = normalize((I.xf * float4(tg, 0)).xyz + 1e-6);
        if (b0) c *= half3(I.tint.xyz); if (b1) c *= half3(I.tint2.xyz); o.fx = half4(I.fx); o.yr = unpack_unorm2x16_to_float(as_type<uint>(I.tint2.w)) * 64.0 - 32.0;
    } else { const device StaticInst& I = SI[id]; float4 q = float4(p, 1); o.wp = float3(dot(I.r0, q), dot(I.r1, q), dot(I.r2, q)); o.pp = o.wp; n = float3(dot(I.r0.xyz, n), dot(I.r1.xyz, n), dot(I.r2.xyz, n)); if (b0) c *= to_lin(half3(I.tint.xyz) / 255.0h); }
    if (wnd > 0) { float3 q = o.wp; o.wp += wind_off(F, q, wnd, F.cam.w); o.pp += wind_off(F, q, wnd, F.prev_cam.w); }
    o.n = normalize(n); o.col = c; return o;
}
vertex VO mesh_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame& F [[buffer(0)]], const device Vtx* V [[buffer(1)]], const device uint* list [[buffer(2)]],
    const device StaticInst* SI [[buffer(3)]], const device DynInst* DI [[buffer(4)]], const device Skin* S [[buffer(5)]], const device float4x4* B [[buffer(6)]], const device float4x4* PB [[buffer(7)]]) {
    Placed p = place(vid, iid, F, V, list, SI, DI, S, B, PB); const device Vtx& v = V[vid]; VO o; o.pos = F.vp * float4(p.wp, 1); o.prev = (F.prev_vp * float4(p.pp, 1)).xyw; o.uv = v.uv; o.nrm = half3(p.n); o.col = p.col; o.ao = v.col.w / 255.0h; o.emis = v.m.z / 255.0h;
    if (K_HERO) o.tan = p.t;
    o.mt = uint2(v.m.x, p.fade); if (K_FXV) { o.op = p.op; o.fx = p.fx; o.yr = p.yr; } return o;
}
// true = drop this pixel. Complementary halves of the dither pattern are used by the outgoing and incoming LOD.
inline bool lod_drop(uint code, float2 px, float frame) { uint f = code >> 2; if (f >= 63) return false; float t = (f + 0.5) / 63.0, n = ign(px, frame); return (code & 1) ? n > t : n <= t; }
struct Cracks { float line, shade; };
inline Cracks cracks(texture2d<half> noise, float3 op, float3 n, float dmg) { float3 a = abs(n); float2 u = a.y > max(a.x, a.z) ? op.xz : a.x > a.z ? op.zy : op.xy; float2 w = float2(noise.sample(s_rep, u * 0.11).r, noise.sample(s_rep, u * 0.11 + 0.5).r) - 0.5; half4 s = noise.sample(s_rep, u * 0.13 + w * 0.10); float m = noise.sample(s_rep, u * 0.05).r;
    float th = dmg * 0.085 * smoothstep(0.75 - dmg * 0.6, 0.95 - dmg * 0.5, m + 0.25); Cracks c; c.line = 1 - smoothstep(th * 0.55, th + 0.004, float(s.g)); c.line *= step(0.02, dmg); c.shade = 1 - 0.35 * dmg * smoothstep(0.3, 0.7, m); return c; }
struct MatS { half4 alb; half3 n; half rough, ao; };
inline half3 cot_normal(float3 N, float3 dpx, float3 dpy, float2 ux, float2 uy, float2 t) {
    float3 p2 = cross(dpy, N), p1 = cross(N, dpx); float3 T = p2 * ux.x + p1 * uy.x, B = p2 * ux.y + p1 * uy.y; t *= dot(dpx, p2) < 0 ? -1.0f : 1.0f; float k = rsqrt(max(max(dot(T, T), dot(B, B)), 1e-20)); return half3(normalize(T * (t.x * k) + B * (t.y * k) + N * sqrt(max(1 - dot(t, t), 0.05))));
}
fragment GB mesh_fs(VO in [[stage_in]], bool front [[front_facing]], constant Frame& F [[buffer(0)]], constant MatU* mats [[buffer(1)]], texture2d_array<half> albT [[texture(0)]], texture2d_array<half> nrmT [[texture(1)]], texture2d<half> noise [[texture(2)]],
    const device float* H [[buffer(2)]], texture2d<half> spA [[texture(5)]], texture2d<half> tintT [[texture(7)]],
    texture2d_array<half> albH [[texture(14)]], texture2d_array<half> nrmH [[texture(15)]], constant uint4& hero [[buffer(3), function_constant(K_HERO)]], texture2d_array<half> hAlb [[texture(11), function_constant(K_HERO)]], texture2d<half> hNrm [[texture(12), function_constant(K_HERO)]], texture2d<half> hOrm [[texture(13), function_constant(K_HERO)]]) {
    if (K_FX && lod_drop(in.mt.y, in.pos.xy, F.jit.w)) discard_fragment();
    if (K_FXV && in.fx.z < -0.004h && ign(in.pos.xy, F.jit.w) < -float(in.fx.z)) discard_fragment(); // camera inside the player's own space: see-through by dither, the temporal pass turns it into an even veil
    MatU M = mats[in.mt.x]; uint L = M.slot & 127; bool hi = M.slot & 128; /* flat per triangle, so derivatives survive the branch */ float mb = F.jit.z; half4 a = 1; if (K_HERO) { uint way = 0; if (K_FXV) way = min(uint(max(-in.fx.y, 0.0h) + 0.5h), hero.x - 1); a = hAlb.sample(s_aniso, in.uv, way, bias(mb)); } else if (hi) a = albH.sample(s_aniso, in.uv, L, bias(mb)); else a = albT.sample(s_aniso, in.uv, L, bias(mb));
    if (K_CUT) { if (a.a < 0.5h) discard_fragment(); }
    half4 t; half3 orm = 0; if (K_HERO) { half2 q = hNrm.sample(s_aniso, in.uv, bias(mb)).rg; orm = hOrm.sample(s_aniso, in.uv, bias(mb)).rgb; t = half4(q, orm.g, orm.r); } else if (hi) t = nrmH.sample(s_aniso, in.uv, L, bias(mb)); else t = nrmT.sample(s_aniso, in.uv, L, bias(mb)); float3 ray = px_ray(F, in.pos.xy);
    if (!K_CUT && !K_HERO && M.brk > 0) { float3 q = K_FXV ? in.op : F.cam.xyz + ray / in.pos.w; float2 q2 = q.xz + q.y * float2(0.71, -0.53); half4 nb = noise.sample(s_rep, q2 * 0.021); float2 u2 = float2(in.uv.x * 0.81 - in.uv.y * 0.586, in.uv.x * 0.586 + in.uv.y * 0.81) * 0.43 + 0.17; half4 a2, t2; if (hi) { a2 = albH.sample(s_aniso, u2, L, bias(mb)); t2 = nrmH.sample(s_aniso, u2, L, bias(mb)); } else { a2 = albT.sample(s_aniso, u2, L, bias(mb)); t2 = nrmT.sample(s_aniso, u2, L, bias(mb)); } half2 m2 = t2.xy - 0.5h; t2.xy = half2(m2.x * 0.81h + m2.y * 0.586h, -m2.x * 0.586h + m2.y * 0.81h) + 0.5h;
        half k = smoothstep(0.38h, 0.62h, nb.r + (a2.a - a.a) * 0.25h) * 0.8h; a = mix(a, a2, k); t = mix(t, t2, k); a.rgb *= 0.88h + 0.24h * nb.b; }
    half3 N = normalize(in.nrm); bool fol = M.flags & M_FOLIAGE; if (!front && !fol) N = -N;
    float3 wp = F.cam.xyz + ray / in.pos.w; float3 dpx = dfdx(ray / in.pos.w), dpy = dfdy(ray / in.pos.w);
    float2 tn = float2(t.xy) * 2 - 1; half3 n; if (K_HERO) { float3 hn = float3(in.nrm) * (front ? 1.0 : -1.0); n = half3(normalize(tn.x * in.tan + tn.y * cross(float3(in.nrm), in.tan) + sqrt(max(1 - dot(tn, tn), 0.0)) * hn)); } else n = cot_normal(float3(N), dpx, dpy, dfdx(in.uv), dfdy(in.uv), tn * (fol ? 0.5 : 1.0));
    half3 alb = a.rgb * in.col; half rough = t.b, ao = in.ao * mix(0.35h, 1.0h, t.a); half metal = K_HERO ? orm.b : M.metal; half3 em = in.col * in.emis * 8.0h * mix(a.rgb, half3(1), 0.5h); if (M.flags & M_EMISSIVE) em += in.col * 1.5h;
    half cls = fol ? 1 : (M.flags & M_SKIN) ? 2 : 0; half spec = M.spec;
    if (fol) { /* leaves: open the darks but keep the hue, and let the crown self-shadow without going black */ half m = max3(alb.r, alb.g, alb.b); alb *= min(pow(max(m, 0.004h), -0.34h) * 0.60h, 3.2h); ao = 0.42h + 0.58h * ao; }
    if (K_FXV) { float y = (in.op.y - in.yr.x) / max(in.yr.y - in.yr.x, 0.1);
        if (in.fx.x < 0.999h) { float2 u = abs(in.nrm.y) > 0.7h ? in.op.xz : float2(in.op.x + in.op.z, in.op.y); float pl = (u.x + u.y * 0.09) * 3.1, pi_ = floor(pl); uint ps = uint(int(pi_) + 512) * 7919u; float r0 = hash01(ps), r1 = hash01(ps); float cell = r0 * 0.75 + (r1 > 0.5 ? fract(pl) : 1 - fract(pl)) * 0.45 * r1; /* splintered plank ends, each with its own length and slant */ float edge = in.fx.x * 1.42 - y - cell * 0.34; if (edge < 0) discard_fragment(); em += half3(1.0, 0.62, 0.26) * half(3.0 * smoothstep(0.10, 0.0, edge) * (1 - in.fx.x)); }
        if (in.fx.z > 0.01h) { Cracks c = cracks(noise, in.op, float3(in.nrm), in.fx.z); alb *= half(mix(c.shade, 0.12, c.line)); rough = mix(rough, 0.95h, half(c.line)); spec *= half(1 - c.line); }
        em += half3(1.0, 0.95, 0.85) * in.fx.w * 0.9h; }
    // where the world meets the ground: earth and grass climb a little, unevenly, up rocks and walls
    if (!K_DYN && !K_CUT && !fol && F.terr.x > -9e4) { bool rock = in.mt.x == 5; /* Mat::Rock */ float hg = wp.y - hgt_tri(H, F, wp.xz); if (hg < 0.8 && hg > -0.5 && (rock || N.y < 0.6h)) {
        half nb = noise.sample(s_rep, wp.xz * 0.31 + wp.y * 0.23).r; float k = smoothstep(rock ? 0.62 : 0.34, 0.0, hg + (float(nb) - 0.5) * 0.55); float2 suv = ((wp.xz - F.terr.xy) * F.terr.z + 0.5) / F.terr.w; half4 sp = spA.sample(s_lin, suv); half3 tc = tintT.sample(s_lin, suv).rgb * 1.9922h;
        half3 gc = (half3(0.165, 0.33, 0.055) * grass_tone(noise, wp.xz).c * 1.25h * sp.x + half3(0.45, 0.42, 0.13) * sp.y + half3(0.24, 0.155, 0.085) * sp.z + half3(0.70, 0.54, 0.30) * sp.w) / max(sp.x + sp.y + sp.z + sp.w, 0.2h) * tc; if (!rock) gc = mix(alb * half3(0.62, 0.58, 0.52), gc, 0.45h);
        alb = mix(alb, gc, half(k) * (rock ? 0.85h : 0.75h)); rough = mix(rough, 0.95h, half(k)); n = normalize(mix(n, half3(0, 1, 0), half(k) * (rock ? 0.5h : 0.0h))); } }
    GB o; o.hdr = half4(em, 0); o.alb = half4(alb, ao); o.nrm = half4(oct_enc(n), rough, cls / 3.0h); o.misc = half4(metal, spec, K_SKIN ? 1.0 : K_DYN ? 0.75 : 0.0, half(M.look)); o.mot = motion(F, in.pos.xy, in.prev); o.depth = in.pos.z; return o;
}

// ---- shadows ----
struct SO { float4 pos [[position]]; float2 uv [[function_constant(K_CUT)]]; uint mt [[flat, function_constant(K_CUT)]]; };
vertex SO shadow_vs(uint vid [[vertex_id]], uint iid [[instance_id]], constant Frame& F [[buffer(0)]], const device Vtx* V [[buffer(1)]], const device uint* list [[buffer(2)]], const device StaticInst* SI [[buffer(3)]], const device DynInst* DI [[buffer(4)]],
    const device Skin* S [[buffer(5)]], const device float4x4* B [[buffer(6)]], const device float4x4* PB [[buffer(7)]], constant float4x4& SVP [[buffer(8)]]) {
    Placed p = place(vid, iid, F, V, list, SI, DI, S, B, PB); SO o; if (K_DYN && !K_SKIN && p.fx.x < 0.999h) p.wp.y -= max(0.0f, (p.op.y - p.yr.x) - (p.yr.y - p.yr.x) * float(p.fx.x) * 1.1f); o.pos = SVP * float4(p.wp, 1); if (K_CUT) { o.uv = V[vid].uv; o.mt = V[vid].m.x; } return o;
}
fragment void shadow_fs(SO in [[stage_in]], constant MatU* mats [[buffer(1)]], texture2d_array<half> albT [[texture(0)]]) { if (K_CUT && albT.sample(s_rep, in.uv, mats[in.mt].slot & 127).a < 0.5h) discard_fragment(); }

// ---- forward: glass and build previews ----
struct TOut { half4 c [[color(0)]]; half react [[color(1)]]; };
fragment TOut glass_fs(VO in [[stage_in]], bool front [[front_facing]], constant Frame& F [[buffer(0)]], depth2d_array<float> sm [[texture(3)]], texture2d<half> noise [[texture(2)]]) {
    float3 ray = px_ray(F, in.pos.xy); float3 wp = F.cam.xyz + ray / in.pos.w; float3 v = -normalize(ray); float3 n = normalize(float3(in.nrm)); if (!front) n = -n; n = normalize(n + (float3(noise.sample(s_rep, wp.xy * 0.13 + wp.z * 0.13).rgb) - 0.5) * 0.02);
    float ndv = saturate(dot(n, v)); float fr = 0.05 + 0.95 * pow(1 - ndv, 5.0); float3 r = reflect(-v, n); float3 env = sky_grad(F, r); if (r.y < 0.05) env = mix(env, float3(0.16, 0.22, 0.12), smoothstep(0.05, -0.1, r.y));
    float streak = smoothstep(0.35, 0.6, fract(dot(wp, float3(0.31, 0.42, 0.31)))) * 0.12; float sh = shadow_at(F, sm, wp, n, 0.5, 0.5, 1); float sp = pow(saturate(dot(r, F.sun.xyz)), 400.0) * 30 * sh;
    float3 c = env * (fr + 0.10 + streak) + F.sun_col.xyz * sp + float3(in.col) * 0.05; float a = saturate(0.24 + fr * 0.7 + streak); float4 ae = aerial(F, wp); c = c * ae.w + ae.xyz * a; TOut o; o.c = half4(half3(c), a); o.react = 0.2; return o;
}
// Build preview: chalk outline over an aqua wash; blocked = coral diagonal hatch; editing = amber wash. (ART_BIBLE: no lattice, no plain blue ghost.)
fragment TOut holo_fs(VO in [[stage_in]], bool front [[front_facing]], constant Frame& F [[buffer(0)]], texture2d<half> noise [[texture(2)]]) {
    float3 ray = px_ray(F, in.pos.xy); float3 v = -normalize(ray); float3 n = normalize(float3(in.nrm)); if (!front) n = -n; float fr = pow(1 - saturate(dot(n, v)), 2.5); float mode = in.fx.y; float y0 = in.yr.x, y1 = in.yr.y;
    float2 u = abs(n.y) > 0.7 ? in.op.xz : float2(abs(n.x) > abs(n.z) ? in.op.z : in.op.x, in.op.y); float2 fw = max(fwidth(u), 1e-4); half4 nz = noise.sample(s_rep, u * 0.23), nf = noise.sample(s_rep, u * 1.7);
    float ex = 2.5 - max(abs(in.op.x), abs(in.op.z)); if (abs(n.y) <= 0.7) ex = 2.5 - abs(u.x); float ey = min(in.op.y - y0, y1 - in.op.y); if (abs(n.y) > 0.7) ey = 9; float e = min(ex, y1 - y0 > 0.5 ? ey : 9.0f) + (float(nz.r) - 0.5) * 0.035; // hand-drawn wobble
    float w = 0.045 + 0.5 * max(fw.x, fw.y); float chalk = smoothstep(w, w * 0.45, abs(e - 0.05)) * smoothstep(0.20, 0.45, float(nf.r) + 0.12); float3 wash = mode < 1.5 ? float3(0.159, 0.745, 0.658) : mode < 2.5 ? float3(1.0, 0.147, 0.069) : float3(1.0, 0.462, 0.063); float a = 0.22, k = 0;
    if (mode > 1.5 && mode < 2.5) { float h = abs(fract((u.x + u.y) * 1.15) - 0.5); float hw = fwidth((u.x + u.y) * 1.15); k = smoothstep(0.17 + hw, 0.17 - hw, h) * (0.75 + 0.25 * float(nf.g)); a = 0.15; }
    a += 0.16 * fr; float3 line = mode < 1.5 ? float3(0.93, 0.90, 0.80) : mode < 2.5 ? float3(1.0, 0.42, 0.30) : float3(1.0, 0.86, 0.60); float3 c = wash * (0.85 + 0.3 * fr) * a + wash * k * 0.42; a += k * 0.42 * (1 - a); c = mix(c, line * 1.05, chalk * 0.92); a = mix(a, 1.0, chalk * 0.92);
    TOut o; o.c = half4(half3(c), half(saturate(a))); o.react = 0.6; return o;
}
