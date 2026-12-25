// Every mesh: G-buffer, shadow maps, glass and build previews.
#include "common.slang"

// Switches, set when a pipeline is made. Order and numbers: `build_pipes` in lib.rs.
[[vk::constant_id(0)]] const bool K_DYN = false;
[[vk::constant_id(1)]] const bool K_SKIN = false;
[[vk::constant_id(2)]] const bool K_CUT = false;
[[vk::constant_id(3)]] const bool K_FX = false;   // dithered LOD fade, build-in dissolve, cracks, flash
[[vk::constant_id(4)]] const bool K_HERO = false; // own unique textures instead of the tiling set
#define K_FXV (K_FX && K_DYN)

struct Vtx
{
    float px, py, pz;
    uint nrm; // snorm 8, w = tangent angle of hero meshes
    float2 uv;
    uint col; // sRGB bytes, a = baked AO
    uint m;   // bytes: material, wind, emissive, flags
};
struct StaticInst
{
    float4 r0, r1, r2; // 3x4 rows
    uint tint;
    uint seed;
    float2 yr;
};
struct DynInst
{
    M4 xf, prev;
    float4 tint, tint2, fx; // tint.w = bone base, tint2.w = packed object-space y range
};
struct Skin
{
    uint j, w; // four bytes each
};

// Vertex stage
BUFFER(1) StructuredBuffer<Vtx> verts AT_T(1);
BUFFER(2) StructuredBuffer<uint> list AT_T(2); // bits 0..21 instance, 22 fade-in, 23 tint-all, 24..31 fade
BUFFER(3) StructuredBuffer<StaticInst> statics AT_T(3);
BUFFER(4) StructuredBuffer<DynInst> dyns AT_T(4);
BUFFER(5) StructuredBuffer<Skin> skins AT_T(5);
BUFFER(6) StructuredBuffer<M4> bones AT_T(6);
BUFFER(7) StructuredBuffer<M4> prev_bones AT_T(7);
BUFFER(8) ConstantBuffer<M4> shadow_vp AT_B(8);
BUFFER(9) StructuredBuffer<int16_t4> trace AT_T(9); // plants pushed aside, read only while F.wind.w > 0
// Fragment stage
BUFFER(1) StructuredBuffer<MatU> mats AT_T(1);
BUFFER(2) StructuredBuffer<float> heights AT_T(2);
BUFFER(3) ConstantBuffer<uint4> hero AT_B(3);
TEXTURE(0) Texture2DArray<half4> albT AT_T(0);
TEXTURE(1) Texture2DArray<half4> nrmT AT_T(1);
TEXTURE(2) Texture2D<half4> noise AT_T(2);
TEXTURE(3) DepthTexture2DArray sm AT_T(3);
TEXTURE(5) Texture2D<half4> spA AT_T(5);
TEXTURE(7) Texture2D<half4> tintT AT_T(7);
TEXTURE(11) Texture2DArray<half4> hAlb AT_T(11);
TEXTURE(12) Texture2DArray<half4> hNrm AT_T(12);
TEXTURE(13) Texture2DArray<half4> hOrm AT_T(13);
TEXTURE(14) Texture2DArray<half4> albH AT_T(14);
TEXTURE(15) Texture2DArray<half4> nrmH AT_T(15);

struct VO
{
    float4 pos : SV_Position;
    float3 prev : PREV;
    float2 uv : UV;
    Var3 nrm : NRM;
    Var3 col : COL;
    Var ao : AO;
    Var emis : EMIS;
    nointerpolation uint2 mt : MT; // material (8 bits), cloth group of people (3 bits), `inside` (from bit 16); fade code
    float3 tan : TAN;              // K_HERO only, like the next three for K_FXV
    float3 op : OP;
    nointerpolation Var4 fx : FX;
    nointerpolation float2 yr : YR;
};

// Mirror of pal_core::hero::tangent.
float3 hero_tan(float3 n, float w)
{
    float s = n.z >= 0 ? 1.0 : -1.0, a = -1 / (s + n.z), b = n.x * n.y * a;
    float th = w * PI;
    return float3(1 + s * n.x * n.x * a, s * b, -s * n.x) * cos(th) + float3(b, s + n.y * n.y * a, -n.y) * sin(th);
}

struct Placed
{
    float3 wp, pp; // world position now and in the last frame
    float3 n, t;
    half3 col;
    float3 op;
    half4 fx;
    float2 yr;
    uint fade;
    float lift;
    float inside; // 0..1: the watched actor stands inside this plant
    float tread;  // 0..1: how far the stalk lies over
};

// Bends position, normal and tangent by up to four bones.
void skin(uint vid, uint base, inout float3 p, inout float3 pp, inout float3 n, inout float3 tg)
{
    uint4 j = bytes(skins[vid].j);
    float4 w = float4(bytes(skins[vid].w)) / 255.0;
    w /= max(dot(w, float4(1.0)), 1e-3);
    float4 q = float4(p, 1);
    float3 a = 0, b = 0, m = 0, tt = 0;
    for (int k = 0; k < 4; k++)
    {
        if (w[k] > 0)
        {
            M4 M = bones[base + j[k]];
            a += (M * q).xyz * w[k];
            b += (prev_bones[base + j[k]] * q).xyz * w[k];
            m += (M * float4(n, 0)).xyz * w[k];
            if (K_HERO)
                tt += (M * float4(tg, 0)).xyz * w[k];
        }
    }
    p = a;
    pp = b;
    n = m;
    if (K_HERO)
        tg = tt;
}

Placed place(uint vid, uint iid)
{
    Placed o;
    Vtx v = verts[vid];
    uint e = list[iid], id = e & 0x3fffff;
    uint4 col = bytes(v.col), m = bytes(v.m);
    o.fade = e >> 22;
    bool all_tint = ((e >> 23) & 1) != 0;
    float3 p = float3(v.px, v.py, v.pz);
    float4 nw = unpackSnorm4x8ToFloat(v.nrm);
    float3 n = nw.xyz, pp = p, tg = 0;
    if (K_HERO)
    {
        n = normalize(n);
        tg = hero_tan(n, nw.w);
    }
    o.t = 0;
    half3 c = to_lin(half3(col.xyz) / 255.0h);
    o.op = p;
    o.fx = half4(1, 0, 0, 0);
    o.yr = 0;
    o.inside = 0;
    o.lift = 0;
    bool b0 = all_tint || (m.w & 1) != 0, b1 = (m.w & 2) != 0;
    float wnd = m.y / 255.0;
    if (K_DYN)
    {
        DynInst I = dyns[id];
        if (K_SKIN)
            skin(vid, asuint(I.tint.w), p, pp, n, tg);
        float3 X = I.xf.c0.xyz, Y = I.xf.c1.xyz, Z = I.xf.c2.xyz;
        o.wp = (I.xf * float4(p, 1)).xyz;
        o.pp = (I.prev * float4(pp, 1)).xyz;
        n = cross(Y, Z) * n.x + cross(Z, X) * n.y + cross(X, Y) * n.z;
        if (dot(cross(X, Y), Z) < 0)
            n = -n;
        if (K_HERO)
            o.t = normalize((I.xf * float4(tg, 0)).xyz + 1e-6);
        if (b0)
            c *= half3(I.tint.xyz);
        if (b1)
            c *= half3(I.tint2.xyz);
        o.fx = half4(I.fx);
        o.yr = unpackUnorm2x16ToFloat(asuint(I.tint2.w)) * 64.0 - 32.0;
    }
    else
    {
        StaticInst I = statics[id];
        float4 q = float4(p, 1);
        o.wp = float3(dot(I.r0, q), dot(I.r1, q), dot(I.r2, q));
        o.pp = o.wp;
        n = float3(dot(I.r0.xyz, n), dot(I.r1.xyz, n), dot(I.r2.xyz, n));
        if (wnd > 0 && F.near.x > 0.0)
        {
            float3 at = F.cam.xyz + F.cam_f.xyz * F.near.x - F.cam_r.xyz * 0.5;
            float tall = saturate((I.yr.y - 3.0) * 0.4); // a tree lets go of its needles over a wider ring than a bush
            o.inside = min(1 - smoothstep(1.2 + 1.2 * tall, 1.9 + 1.6 * tall, length(at.xz - float2(I.r0.w, I.r2.w))), 0.99);
            if (I.yr.x > 0)
                o.inside = 1;
            if (I.yr.x < 0)
                o.inside = 0; // airy tree
        }
        if (b0)
            c *= to_lin(half3(bytes(I.tint).xyz) / 255.0h);
    }
    float4 bend = 0;
    float crushed = 0;
    float up = 0;
    if (!K_DYN && wnd > 0 && F.wind.w > 0)
    {
        up = o.wp.y - statics[id].r1.w;
        float2 d = o.wp.xz - F.cam.xz;
        if (up > 0 && up < 3.4 && dot(d, d) < 62.0 * 62.0)
        {
            bend = trace_at(trace, o.wp.xz);
            crushed = wheels(bend, F.cam.w - F.prev_cam.w); // a wheel has been here (trace.rs, TOP)
            bend *= 1 + 0.24 * sin(o.wp.x * 9.1 + sin(o.wp.z * 7.3) * 2); // no two stalks answer alike
        }
        if (up > 0)
        {
            bend.xy *= smoothstep(0.10, 0.50, length(bend.xy));
            bend.zw *= smoothstep(0.10, 0.50, length(bend.zw));
        }
    }
    if (wnd > 0)
    {
        float3 q = o.wp;
        o.wp += wind_off(q, wnd, F.cam.w);
        o.pp += wind_off(q, wnd, F.prev_cam.w);
        o.wp += lean(bend.xy, up, wnd);
        o.pp += lean(bend.zw, up, wnd);
        if (up > 0) // into the soil: lying on it they would still cover it
        {
            float2 low = (max(float2(o.wp.y, o.pp.y) - (q.y - up), 0.0) + 0.25) * crushed;
            o.wp.y -= low.x;
            o.pp.y -= low.y;
        }
        if (!K_DYN)
        {
            float top = statics[id].yr.x, root = statics[id].r1.w;
            if (top > 0)
            {
                float d = max(q.y - root, 0.0) * (1 - duck(q, root, top));
                o.wp.y -= d;
                o.pp.y -= d;
                if (F.near.x > 0.0)
                    o.lift = dip(q);
            }
        }
    }
    o.tread = saturate(length(bend.xy) * 1.1); // stalks lying over show their shaded side
    o.n = normalize(n);
    o.col = c * half(1 - 0.44 * o.tread);
    return o;
}

// How much of a solid thing (lamp, handrail, post) between the lens and the actor stays. F.near.y is how wide the cone may be at the actor before it meets
// anything with a collider, so a wall never thins. Mirror of LENS_* in pal_move/camera.rs.
float lens_view(float3 rel)
{
    float z = dot(rel, F.cam_f.xyz), c = F.near.x, k = saturate(z / c), w = lerp(0.15, F.near.y, k);
    float3 q = rel - F.cam_f.xyz * z + normalize(F.cam_r.xyz) * (0.34 * k);
    return max(smoothstep(w * 0.7, w, length(q)), smoothstep(c - 0.6, c - 0.35, z));
}

[shader("vertex")]
VO mesh_vs(uint vid: SV_VulkanVertexID, uint iid: SV_VulkanInstanceID)
{
    Placed p = place(vid, iid);
    Vtx v = verts[vid];
    uint4 col = bytes(v.col), m = bytes(v.m);
    VO o;
    o.pos = F.vp * float4(p.wp, 1);
    o.prev = (F.prev_vp * float4(p.pp, 1)).xyw;
    o.uv = v.uv;
    o.nrm = Var3(half3(p.n));
    o.col = Var3(p.col);
    o.ao = Var(max(half(col.w) / 255.0h, half(0.86 * p.lift)));
    o.emis = Var(half(m.z) / 255.0h);
    o.tan = 0;
    o.op = 0;
    o.fx = 0;
    o.yr = 0;
    if (K_HERO)
        o.tan = p.t;
    // solid hearts and twigs of bushes (opaque, but swaying) go with the leaves around them
    if (!K_DYN && !K_CUT && m.y > 0 && statics[list[iid] & 0x3fffff].yr.y < 3.0 && statics[list[iid] & 0x3fffff].yr.x >= 0.0) // not a tub: there leaves and core go by the rule for solid things
    {
        float3 rel = p.wp - F.cam.xyz;
        if (dot(rel, F.cam_f.xyz) < max(F.near.x + LEAF_OUT, LEAF_NEAR) && leaf_view(rel, p.inside) < 0.5)
            o.pos = float4(asfloat(0x7fc00000u)); // not a number: the triangle is dropped
    }
    o.mt = uint2(m.x | (uint(p.inside * 255.0) << 16), p.fade);
    if (K_SKIN)
        o.mt.x |= ((m.w >> 2) & 7) << 8; // cloth group + 1, 0 = unknown
    if (K_FXV)
    {
        o.op = p.op;
        o.fx = Var4(p.fx);
        o.yr = p.yr;
    }
    return o;
}

// true = drop this pixel. Complementary halves of the dither pattern are used by the outgoing and incoming LOD.
bool lod_drop(uint code, float2 px, float frame)
{
    uint f = (code >> 2) & 63;
    if (f >= 63)
        return false;
    float t = (f + 0.5) / 63.0, n = ign(px, frame);
    return (code & 1) != 0 ? n > t : n <= t;
}

struct Cracks
{
    float line, shade;
};
Cracks cracks(float3 op, float3 n, float dmg)
{
    float3 a = abs(n);
    float2 u = a.y > max(a.x, a.z) ? op.xz : a.x > a.z ? op.zy : op.xy;
    float2 w = float2(noise.Sample(s_rep, u * 0.11).r, noise.Sample(s_rep, u * 0.11 + 0.5).r) - 0.5;
    half4 s = noise.Sample(s_rep, u * 0.13 + w * 0.10);
    float m = noise.Sample(s_rep, u * 0.05).r;
    float th = dmg * 0.085 * smoothstep(0.75 - dmg * 0.6, 0.95 - dmg * 0.5, m + 0.25);
    Cracks c;
    c.line = 1 - smoothstep(th * 0.55, th + 0.004, float(s.g));
    c.line *= step(0.02, dmg);
    c.shade = 1 - 0.35 * dmg * smoothstep(0.3, 0.7, m);
    return c;
}

// Tangent frame from screen derivatives. The sign test makes it independent of which way y runs on the screen.
half3 cot_normal(float3 N, float3 dpx, float3 dpy, float2 ux, float2 uy, float2 t)
{
    float3 p2 = cross(dpy, N), p1 = cross(N, dpx);
    float3 T = p2 * ux.x + p1 * uy.x, B = p2 * ux.y + p1 * uy.y;
    t *= dot(dpx, p2) < 0 ? -1.0 : 1.0;
    float k = rsqrt(max(max(dot(T, T), dot(B, B)), 1e-20));
    return half3(normalize(T * (t.x * k) + B * (t.y * k) + N * sqrt(max(1 - dot(t, t), 0.05))));
}

// 0..1: how much stays of a solid thing on the lens's side of an open house wall. Mirror of CameraRig::holes.
float hole_view(float3 rel)
{
    float3 p = F.cam.xyz + rel;
    float r = 1.0 - smoothstep(F.holes[2].w - 0.5, F.holes[2].w, distance(p, F.holes[2].xyz)), gone = 0.0;
    for (int i = 0; i < 2; i++)
        if (dot(F.holes[i].xyz, p) + F.holes[i].w > 0.0)
            gone = max(gone, length(F.holes[i].xyz));
    return 1.0 - gone * r;
}

// Pixels that give way: LOD dither, things between lens and actor, the player's own see-through body.
bool hidden(VO i)
{
    float n = ign(i.pos.xy, F.jit.w); // < 1, so 1 keeps every pixel
    if (K_FX && lod_drop(i.mt.y, i.pos.xy, F.jit.w))
        return true;
    // pos.w is 1 / depth; bit 8 of the fade code: a slender thing, slim.rs decides about all of it
    if (K_FX && !K_DYN && !K_CUT && (i.mt.y & 256u) == 0 && F.near.y > 0.0 && i.pos.w * F.near.x > 1.0 && n >= lens_view(px_ray(i.pos.xy) / i.pos.w))
        return true;
    if (K_FX && !K_DYN && F.holes[2].w > 0.0 && n >= hole_view(px_ray(i.pos.xy) / i.pos.w))
        return true;
    // camera inside the player's own space: see-through by dither, the temporal pass turns it into an even veil
    return K_FXV && i.fx.z < -0.004h && n < -float(i.fx.z);
}

struct Base
{
    half4 alb;
    half4 nrm;
};
Base tiling(bool hi, float2 uv, uint layer)
{
    float3 at = float3(uv, layer);
    float bias = F.jit.z;
    Base b;
    // flat per triangle, so derivatives survive the branch
    if (hi)
    {
        b.alb = albH.SampleBias(s_aniso, at, bias);
        b.nrm = nrmH.SampleBias(s_aniso, at, bias);
    }
    else
    {
        b.alb = albT.SampleBias(s_aniso, at, bias);
        b.nrm = nrmT.SampleBias(s_aniso, at, bias);
    }
    return b;
}
half2 rot36(half2 v) { return half2(v.x * 0.81h + v.y * 0.586h, -v.x * 0.586h + v.y * 0.81h); }

struct Paint
{
    half3 alb, em;
    half rough, spec;
};
// Build-in dissolve, cracks and the flash of a hit.
void wear(VO i, bool fol, inout Paint p)
{
    float y = (i.op.y - i.yr.x) / max(i.yr.y - i.yr.x, 0.1);
    if (i.fx.x < 0.999h)
    {
        // splintered plank ends, each with its own length and slant
        float2 u = abs(i.nrm.y) > 0.7h ? i.op.xz : float2(i.op.x + i.op.z, i.op.y);
        float pl = (u.x + u.y * 0.09) * 3.1;
        uint ps = uint(int(floor(pl)) + 512) * 7919u;
        float r0 = hash01(ps), r1 = hash01(ps);
        float cell = r0 * 0.75 + (r1 > 0.5 ? frac(pl) : 1 - frac(pl)) * 0.45 * r1;
        float edge = i.fx.x * 1.42 - y - cell * 0.34;
        if (edge < 0)
            discard;
        p.em += half3(1.0h, 0.62h, 0.26h) * half(3.0 * smoothfall(0.0, 0.10, edge) * (1 - i.fx.x));
    }
    if (i.fx.z > 0.01h && !fol)
    {
        // above 1: the mesh itself shows the wear from a third lost on; hairlines say "hit" before that and grow no further
        bool worn = i.fx.z > 1;
        float dm = worn ? float(i.fx.z) - 1 : float(i.fx.z), dl = worn ? min(dm, 0.33) * 0.7 : dm;
        // the pattern lies in the mesh's own space, so its face direction must too: with the world normal every turned wall got stripes
        float3 on = cross(ddx(i.op), ddy(i.op));
        Cracks c = cracks(i.op, on * rsqrt(max(dot(on, on), 1e-20)), dl);
        c.shade = 1 - (1 - c.shade) * dm / max(dl, 1e-3);
        p.alb *= half(lerp(c.shade, worn ? 0.5 : 0.12, c.line));
        c.line *= worn ? 0.5 : 1.0;
        p.rough = lerp(p.rough, 0.95h, half(c.line));
        p.spec *= half(1 - c.line);
    }
    // things that are hit light up in their own colour: under automatic fire the flash never fades, plain white hid the material
    half3 flash = K_SKIN ? half3(0.90h, 0.855h, 0.765h) : p.alb * half3(0.62h, 0.56h, 0.46h) + half3(0.045h, 0.040h, 0.032h);
    p.em += flash * half(i.fx.w);
}

// Where the world meets the ground: a thin, uneven line of earth on everything upright; grass only creeps onto the flat parts of rocks lying in it.
void ground_line(float3 wp, half3 N, bool rock, inout half3 alb, inout half rough, inout half3 n)
{
    float hg = wp.y - hgt_tri(heights, wp.xz);
    float up = rock ? smoothstep(0.72, 0.95, float(N.y)) : 0;
    if (!(hg < 0.8 && hg > -0.5 && (up > 0 || (hg < 0.3 && N.y < 0.6h))))
        return;
    float nb = float(noise.Sample(s_rep, wp.xz * 0.31 + wp.y * 0.23).r) - 0.5;
    half lo = half(smoothfall(0.0, 0.17, hg + nb * 0.22) * (1 - up) * 0.55);
    alb *= lerp(half3(1), half3(0.50h, 0.42h, 0.33h), half3(lo));
    rough = lerp(rough, 0.95h, lo);
    half k = half(smoothfall(0.0, 0.62, hg + nb * 0.55) * up * 0.85);
    if (k <= 0.01h)
        return;
    float2 suv = ((wp.xz - F.terr.xy) * F.terr.z + 0.5) / F.terr.w;
    half4 sp = spA.Sample(s_lin, suv);
    half3 tc = tintT.Sample(s_lin, suv).rgb * 1.9922h;
    half3 gc = half3(0.165h, 0.33h, 0.055h) * grass_tone(noise, wp.xz).c * 1.25h * sp.x + half3(0.45h, 0.42h, 0.13h) * sp.y;
    gc += half3(0.24h, 0.155h, 0.085h) * sp.z + half3(0.70h, 0.54h, 0.30h) * sp.w;
    gc = gc / max(sp.x + sp.y + sp.z + sp.w, 0.2h) * tc;
    alb = lerp(alb, gc, half3(k));
    rough = lerp(rough, 0.95h, k);
    n = normalize(lerp(n, half3(0, 1, 0), half3(k * 0.5h)));
}

// ---- colourways of people: mirror of pal_core::colourway::recolour ----
// The table lies behind the materials in the same buffer, 8 words a row; mats[0].p2 >> 8 is where it starts. One row is one MatU, read as plain words.
struct WayRow
{
    uint w[8];
};
WayRow way_row(uint row)
{
    MatU m = mats[(mats[0].p2 >> 8) + row];
    WayRow r;
    r.w[0] = asuint(m.tile);
    r.w[1] = asuint(m.metal);
    r.w[2] = asuint(m.spec);
    r.w[3] = asuint(m.brk);
    r.w[4] = m.flags;
    r.w[5] = m.slot;
    r.w[6] = asuint(m.look);
    r.w[7] = m.p2;
    return r;
}
half3 way_col(uint w) { return to_lin(half3(uint3(w, w >> 8, w >> 16) & 255) / 255.0h); }
half3 way_shift(half3 a, half3 from, half3 to)
{
    const half3 L = half3(0.2126h, 0.7152h, 0.0722h);
    half r = clamp((dot(a, L) + 0.004h) / (dot(from, L) + 0.004h), 0.0h, 2.2h);
    return saturate(to * r + (a - from * r) * 0.35h);
}
// `group`: cloth group of the vertex + 1, 0 = unknown
half3 recolour(half3 a, uint code, uint cls, uint group, half metal, float y)
{
    uint row = code & 127, who = code >> 7; // OUTFITS * WAYS = 128
    if (cls == 2 || cls == 3) // skin and hair
    {
        if (who == 0)
            return a;
        WayRow made = way_row(128 + (row >> 3)), p = way_row(144 + who);
        if (cls == 2)
            return saturate(a * way_col(p.w[0]) / max(way_col(made.w[0]), 0.01h));
        return way_shift(a, way_col(made.w[1]), way_col(p.w[1]));
    }
    if ((row & 7) == 0 || metal > 0.5h)
        return a;
    WayRow R = way_row(row);
    const float3 LUM = float3(0.2126, 0.7152, 0.0722);
    float la = dot(float3(a), LUM) + 0.004;
    float3 ra = sqrt(float3(a)), sum = 0;
    float all = 0, best = 9;
    float4 far = 0;
    half3 key[4];
    const float foot = float(R.w[0] >> 24) * 0.01, tight = cls == 4 ? 110.0 : 55.0, reach = cls == 4 ? 2.2 : 3.0;
    for (int g = 0; g < 4; g++)
    {
        half3 f = way_col(R.w[g]);
        key[g] = f;
        float lf = dot(float3(f), LUM) + 0.004;
        float3 h = ra * sqrt(clamp(lf / la, 0.4, 2.5)) - sqrt(float3(f));
        float l = sqrt(la) - sqrt(lf);
        float d = 0.40 * l * l + 2.7 * dot(h, h);
        if (group == uint(g + 1))
            d = lerp(max(d - 0.06, 0.0), d * 0.015, saturate((1 - la / lf) * 4)); // at home: darker than the cloth it was made in is dirt or a fold
        else if (g == 3 && group > 0)
            d += 0.3;
        far[g] = d;
        best = min(best, far[g]);
    }
    for (int k = 0; k < 4; k++)
    {
        half3 f = key[k];
        float w = exp((best - far[k]) * 300.0);
        half3 to = way_col(R.w[4 + k]);
        if (k == 0 && y < foot)
            to = to_lin(half3(uint3(R.w[1], R.w[2], R.w[3]) >> 24) / 255.0h);
        else if ((k & 1) != 0 && y < foot * 0.4)
            to = f;
        sum += float3(way_shift(a, f, to)) * w;
        all += w;
    }
    return lerp(a, half3(sum / all), half(min(exp(-best * tight) * reach, 1.0)));
}

// Wheel lines, ruts and ragged edges lie a little above the ground and are full of holes. For everything that reads the depth later they
// count as the ground itself: from a low angle the step at every hole looked like a cliff to the occlusion, and dark clouds lay on the tar.
static const uint ROAD_WEAR = 64;                    // Mat::RoadWear
static const float LIE_TAR = 0.01, LIE_GROUND = 0.025; // metres above it, as material.rs asks for
float lying_depth(float depth, uint mat, float above)
{
    float lift = mat == ROAD_WEAR ? LIE_TAR : LIE_GROUND;
    return above > 0.1 ? depth * above / (above + lift) : depth;
}
// Leaves close to the lens go in clumps. Off switch: false, then they thin out as single dots again.
static const bool LEAF_CLUMPS = true;

[shader("fragment")]
GB mesh_fs(VO i, bool front: SV_IsFrontFace)
{
    if (hidden(i))
        discard;
    MatU M = mats[i.mt.x & 0xff];
    uint layer = M.slot & 127;
    bool hi = (M.slot & 128) != 0;
    float mb = F.jit.z;
    Base b;
    half3 orm = 0;
    if (K_HERO)
    {
        uint way = K_FXV && !K_SKIN ? min(uint(max(-half(i.fx.y), 0.0h) + 0.5h), hero.x - 1) : 0;
        b.alb = hAlb.SampleBias(s_aniso, float3(i.uv, way), mb);
        half2 q = hNrm.SampleBias(s_aniso, float3(i.uv, 0), mb).rg;
        orm = hOrm.SampleBias(s_aniso, float3(i.uv, 0), mb).rgb;
        b.nrm = half4(q, orm.g, orm.r);
    }
    else
        b = tiling(hi, i.uv, layer);
    float3 ray = px_ray(i.pos.xy);
    if (K_CUT)
    {
        if (b.alb.a < 0.5h)
            discard;
        if (!K_SKIN && i.pos.w * max(F.near.x + LEAF_OUT, LEAF_NEAR) > 1.0 && (M.flags & M_FOLIAGE) != 0)
        {
            float3 rel = ray / i.pos.w;
            float keep = leaf_view(rel, float(i.mt.x >> 16) / 255.0), at = ign(i.pos.xy, F.jit.w);
            if (LEAF_CLUMPS && keep < 0.999) // clumps of about 25 cm, fixed in the world so that nothing swims; only their rims are dithered
            {
                float3 q = F.cam.xyz + rel;
                float clump = saturate((float(noise.SampleLevel(s_rep, (q.xz + q.y * float2(0.71, -0.53)) * 0.1, 0).a) - 0.24) * 1.9);
                at = lerp(clump, at, 0.22);
            }
            if (at >= keep)
                discard;
        }
    }
    float3 wp = F.cam.xyz + ray / i.pos.w;
    if (!K_CUT && !K_HERO && M.brk > 0)
    {
        // a second, turned and larger copy in patches hides the repeat
        float3 q = K_FXV ? i.op : wp;
        half4 nb = noise.Sample(s_rep, (q.xz + q.y * float2(0.71, -0.53)) * 0.021);
        float2 u2 = float2(i.uv.x * 0.81 - i.uv.y * 0.586, i.uv.x * 0.586 + i.uv.y * 0.81) * 0.43 + 0.17;
        Base b2 = tiling(hi, u2, layer);
        b2.nrm.xy = rot36(b2.nrm.xy - 0.5h) + 0.5h;
        half k = smoothstep(0.38h, 0.62h, nb.r + (b2.alb.a - b.alb.a) * 0.25h) * 0.8h;
        b.alb = lerp(b.alb, b2.alb, half4(k));
        b.nrm = lerp(b.nrm, b2.nrm, half4(k));
        b.alb.rgb *= 0.88h + 0.24h * nb.b;
    }
    half3 N = normalize(half3(i.nrm));
    bool fol = (M.flags & M_FOLIAGE) != 0;
    if (!front && !fol)
        N = -N;
    float2 tn = float2(b.nrm.xy) * 2 - 1;
    half3 n;
    if (K_HERO)
    {
        float3 hn = float3(i.nrm) * (front ? 1.0 : -1.0);
        n = half3(normalize(tn.x * i.tan + tn.y * cross(float3(i.nrm), i.tan) + sqrt(max(1 - dot(tn, tn), 0.0)) * hn));
    }
    else
    {
        float3 at = ray / i.pos.w;
        n = cot_normal(float3(N), ddx(at), ddy(at), ddx(i.uv), ddy(i.uv), tn * (fol ? 0.5 : 1.0));
    }
    half3 col = half3(i.col);
    Paint p;
    p.alb = b.alb.rgb * col;
    p.rough = b.nrm.b;
    p.spec = half(M.spec);
    // baked: the colour of the lamp is in the texture
    half3 lamp = b.alb.rgb;
    if (!K_HERO)
        lamp = lerp(lamp, half3(1), half3(0.5h));
    p.em = col * half(i.emis) * 8.0h * lamp;
    if ((M.flags & M_EMISSIVE) != 0)
        p.em += (K_HERO ? p.alb : col) * 1.5h;
    half ao = half(i.ao) * lerp(0.35h, 1.0h, b.nrm.a);
    half metal = K_HERO ? orm.b : half(M.metal);
    if (K_SKIN && K_FXV && i.fx.y < -0.5h && (M.p2 & 255) != 0)
    {
        float y = i.yr.y - i.yr.x > 1.2 ? i.op.y : 9.0; // a cape lies flat in its own space: no feet
        p.alb = recolour(p.alb, uint(-i.fx.y + 0.5h), M.p2 & 255, (i.mt.x >> 8) & 7, metal, y);
    }
    half cls = fol ? 1.0h : (M.flags & M_SKIN) != 0 ? 2.0h : K_DYN && !K_SKIN && (M.flags & M_THIN) != 0 ? 3.0h : 0.0h;
    if (fol)
    {
        // leaves: open the darks but keep the hue, and let the crown self-shadow without going black
        half m = max(max(p.alb.r, p.alb.g), p.alb.b);
        p.alb *= min(pow(max(m, 0.004h), -0.34h) * 0.60h, 3.2h);
        ao = 0.42h + 0.58h * ao;
    }
    if (K_FXV)
        wear(i, fol, p);
    if (!K_DYN && !K_CUT && !fol && F.terr.x > -9e4)
        ground_line(wp, N, (i.mt.x & 0xff) == 5 /* Mat::Rock */, p.alb, p.rough, n);
    GB o;
    o.hdr = Out4(half4(p.em, 0));
    o.alb = Out4(half4(p.alb, ao));
    o.nrm = Out4(half4(oct_enc(n), p.rough, cls / 3.0h));
    o.misc = Out4(half4(metal, p.spec, K_SKIN ? 1.0h : K_DYN ? 0.75h : 0.0h, K_SKIN || K_DYN ? half(M.look) : (M.flags & 32) != 0 ? 1.0h : 0.0h));
    o.mot = Out2(motion(i.pos.xy, i.prev));
    o.depth = i.pos.z;
    if (K_CUT && !K_DYN && !fol && N.y > 0.7h)
        o.depth = lying_depth(i.pos.z, i.mt.x & 0xffff, F.cam.y - wp.y);
    return o;
}

// ---- shadows ----
struct SO
{
    float4 pos : SV_Position;
    float2 uv : UV; // both for K_CUT only
    nointerpolation uint mt : MT;
};

[shader("vertex")]
SO shadow_vs(uint vid: SV_VulkanVertexID, uint iid: SV_VulkanInstanceID)
{
    Placed p = place(vid, iid);
    SO o;
    if (K_DYN && !K_SKIN && p.fx.x < 0.999h) // a piece that is still growing throws the shadow of what is there
        p.wp.y -= max(0.0, (p.op.y - p.yr.x) - (p.yr.y - p.yr.x) * float(p.fx.x) * 1.1);
    o.pos = shadow_vp * float4(p.wp, 1);
    o.uv = 0;
    o.mt = 0;
    if (K_CUT)
    {
        o.uv = verts[vid].uv;
        o.mt = verts[vid].m & 255;
    }
    return o;
}

[shader("fragment")]
void shadow_fs(SO i)
{
    if (K_CUT && albT.Sample(s_rep, float3(i.uv, mats[i.mt].slot & 127)).a < 0.5h)
        discard;
}

// ---- forward: glass and build previews ----
struct TOut
{
    Out4 c : SV_Target0;
    Out1 react : SV_Target1;
};

[shader("fragment")]
TOut glass_fs(VO i, bool front: SV_IsFrontFace)
{
    float3 ray = px_ray(i.pos.xy);
    float3 wp = F.cam.xyz + ray / i.pos.w;
    float3 v = -normalize(ray);
    float3 n = normalize(float3(i.nrm));
    if (!front)
        n = -n;
    n = normalize(n + (float3(noise.Sample(s_rep, wp.xy * 0.13 + wp.z * 0.13).rgb) - 0.5) * 0.02);
    float ndv = saturate(dot(n, v));
    float fr = 0.05 + 0.95 * pow(1 - ndv, 5.0);
    float3 r = reflect(-v, n);
    float3 env = sky_grad(r);
    if (r.y < 0.05)
        env = lerp(env, float3(0.16, 0.22, 0.12) * F.near.z, smoothfall(-0.1, 0.05, r.y));
    float streak = smoothstep(0.35, 0.6, frac(dot(wp, float3(0.31, 0.42, 0.31)))) * 0.12;
    float sh = shadow_at(sm, wp, n, 0.5, 0.5, 1);
    float sp = pow(saturate(dot(r, F.sun.xyz)), 400.0) * 30 * sh;
    float3 c = env * (fr + 0.10 + streak) + F.sun_col.xyz * sp + float3(i.col) * 0.05;
    float a = saturate(0.24 + fr * 0.7 + streak);
    float4 ae = aerial(wp);
    c = c * ae.w + ae.xyz * a;
    if (F.near.x > 0.0)
    {
        // a pane between the lens and the actor hardly shows
        float k = lerp(0.2, 1.0, smoothstep(F.near.x - 0.7, F.near.x - 0.2, 1.0 / i.pos.w));
        c *= k;
        a *= k;
    }
    if (F.holes[2].w > 0.0)
    {
        float k = hole_view(ray / i.pos.w);
        c *= k;
        a *= k;
    }
    TOut o;
    o.c = Out4(half4(half3(c), half(a)));
    o.react = 0.2;
    return o;
}

// Build preview: chalk outline over an aqua wash; blocked = coral diagonal hatch; editing = amber wash. (ART_BIBLE: no lattice, no plain blue ghost.)
[shader("fragment")]
TOut holo_fs(VO i, bool front: SV_IsFrontFace)
{
    float3 v = -normalize(px_ray(i.pos.xy));
    float3 n = normalize(float3(i.nrm));
    if (!front)
        n = -n;
    float fr = pow(1 - saturate(dot(n, v)), 2.5);
    float mode = i.fx.y, y0 = i.yr.x, y1 = i.yr.y;
    bool blocked = mode > 1.5 && mode < 2.5, edit = mode >= 2.5;
    // the side we look at in the mesh's own space: with the world normal a wall turned by 90 degrees lost its side lines
    float3 on = abs(normalize(cross(ddx(i.op), ddy(i.op)) + 1e-9));
    bool flat_side = on.y > 0.7;
    float2 u = flat_side ? i.op.xz : float2(on.x > on.z ? i.op.z : i.op.x, i.op.y);
    float2 fw = max(fwidth(u), 1e-4);
    half4 nz = noise.Sample(s_rep, u * 0.23), nf = noise.Sample(s_rep, u * 1.7);
    float ex = flat_side ? 2.5 - max(abs(i.op.x), abs(i.op.z)) : 2.5 - abs(u.x);
    float ey = flat_side ? 9 : min(i.op.y - y0, y1 - i.op.y);
    float e = min(ex, y1 - y0 > 0.5 ? ey : 9.0) + (float(nz.r) - 0.5) * 0.035; // hand-drawn wobble
    float w = 0.045 + 0.5 * max(fw.x, fw.y);
    float chalk = smoothfall(w * 0.45, w, abs(e - 0.05)) * smoothstep(0.20, 0.45, float(nf.r) + 0.12);
    float3 wash = blocked ? float3(1.0, 0.147, 0.069) : edit ? float3(1.0, 0.462, 0.063) : float3(0.159, 0.745, 0.658);
    float3 line = blocked ? float3(1.0, 0.42, 0.30) : edit ? float3(1.0, 0.86, 0.60) : float3(0.93, 0.90, 0.80);
    float a = 0.34, k = 0;
    if (blocked)
    {
        float h = abs(frac((u.x + u.y) * 1.15) - 0.5);
        float hw = fwidth((u.x + u.y) * 1.15);
        k = smoothfall(0.17 - hw, 0.17 + hw, h) * (0.75 + 0.25 * float(nf.g));
        a = 0.15;
    }
    a += 0.16 * fr;
    float3 c = wash * (0.85 + 0.3 * fr) * a + wash * k * 0.42;
    a += k * 0.42 * (1 - a);
    // fx.z: how much fainter; the outline stays readable
    float weak = saturate(float(i.fx.z));
    c *= 1 - weak;
    a *= 1 - weak;
    chalk *= 1 - 0.77 * weak;
    c = lerp(c, line * 1.05, chalk * 0.92);
    a = lerp(a, 1.0, chalk * 0.92);
    TOut o;
    o.c = Out4(half4(half3(c), half(saturate(a))));
    o.react = 0.6;
    return o;
}
