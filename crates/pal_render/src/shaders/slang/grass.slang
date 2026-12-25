// Grass blades: grown in the vertex stage from a tile number, one strip each, bent by wind and by people.
// Precision follows Metal's rules: a half vector times a float scalar is computed in half, two scalars in float. The casts below spell that out.
#include "common.slang"

struct GTile
{
    float2 o; // world origin
    float n;
    float segs;
};
struct Push
{
    float4 at[8]; // the nearest people: position, radius (0 = end of the list)
};

BUFFER(1) StructuredBuffer<GTile> tiles AT_T(1);
BUFFER(2) StructuredBuffer<float> heights AT_T(2);
BUFFER(3) ConstantBuffer<uint2> cfg AT_B(3); // level of detail, vertices per blade
BUFFER(4) ConstantBuffer<Push> push AT_B(4);
BUFFER(8) ConstantBuffer<uint4> grl AT_B(8); // layer of grass, layer of meadow, mip level
TEXTURE(0) Texture2DArray<half4> albT AT_T(0);
TEXTURE(2) Texture2D<half4> noise AT_T(2);
TEXTURE(4) Texture2D<half4> nmap AT_T(4);
TEXTURE(5) Texture2D<half4> spA AT_T(5);
TEXTURE(7) Texture2D<half4> tintT AT_T(7);

struct GO
{
    float4 pos : SV_Position;
    float3 prev : PREV;
    Var3 col : COL;
    Var3 n : NRM;
    Var ao : AO;
    Var tl : TL;
};

uint hash_u(uint x)
{
    x ^= x >> 16;
    x *= 0x7feb352du;
    x ^= x >> 15;
    x *= 0x846ca68bu;
    x ^= x >> 16;
    return x;
}

// One blade, before it is bent.
struct Blade
{
    float2 r;         // place of the root in the tile, 0..1; five blades share one
    float2 own;       // where this blade stands and leans within its tuft, -1..1
    float r2, r3, r4; // other random numbers of this blade
    float2 xz;
    float3 root;
    half4 tint;
    Tone tone;
    half3 tn; // normal of the ground
    float d;  // distance to the camera on the plane
    float meadow, ht, wid;
    bool bloom; // ends in a flower
    float mid;  // 42 m noise, 0..1: which flowers grow here
};

// Of the tile and a number in it: the start of one row of random numbers.
uint seed_of(uint n, uint factor, GTile t)
{
    return hash_u(n * factor + uint(int(t.o.x) * 73856093) + uint(int(t.o.y) * 19349663));
}

// False where no blade grows.
bool grow(uint b, GTile t, out Blade o)
{
    o = (Blade)0;
    uint s = seed_of(b, 7919u, t);
    o.r.x = hash01(s);
    o.r.y = hash01(s);
    o.own = o.r * 2 - 1;
    if (MEADOW)
    {
        // tufts, not single blades strewn evenly
        uint u = seed_of(b / 5u, 104729u, t);
        o.r.x = hash01(u);
        o.r.y = hash01(u);
    }
    o.r2 = hash01(s);
    o.r3 = hash01(s);
    o.r4 = hash01(s);
    float2 xz = t.o + o.r * 4.0;
    half4 nq = noise.SampleLevel(s_rep, xz * (MEADOW ? 0.045 : 0.09), 0);
    float cl = nq.r;
    o.mid = MEADOW ? float(noise.SampleLevel(s_rep, xz * 0.0238, 0).r) : 0.0;
    float th = thick(half(cl), half(o.mid));
    if (MEADOW)
        xz += o.own * lerp(0.10, 0.32, th); // thin grass stands in tight tufts, thick grass closes; before the map is asked, so that no blade steps into a floor or a road
    o.xz = xz;
    float rank = (b + 0.5) / 640.0;
    if (F.grass.w != 1)
        rank *= F.grass.w;
    float inv = 1 / F.terr.w;
    float2 suv = ((xz - F.terr.xy) * F.terr.z + 0.5) * inv;
    o.tint = tintT.SampleLevel(s_lin, suv, 0);
    half4 sp = spA.SampleLevel(s_lin, suv, 0);
    float d = distance(xz, F.cam.xz);
    o.d = d;
    float keep;
    if (d < 14)
        keep = lerp(1.0, 0.58, d / 14);
    else if (d < 34)
        keep = lerp(0.58, 0.2, (d - 14) / 20);
    else
        keep = lerp(0.2, 0.035, saturate((d - 34) / (F.grass.y - 34)));
    float edge = 1 - smoothstep(F.grass.y * 0.72, F.grass.y, d);
    float dens = float(o.tint.a) * smoothstep(0.25, 0.65, float(sp.x + sp.y)) * F.grass.x * edge;
    float share = MEADOW ? lerp(lerp(0.25, 0.80, saturate(dens)), 1.65, th) : 0.55 + cl;
    float vis = smoothstep(0.0, 0.10, keep * min(dens * share, 1.0) - rank);
    if (vis <= 0.02)
        return false;
    float y = hgt_tri(heights, xz);
    if (y < 0.35)
        return false;
    // thin out and shorten towards every boundary so no edge reads as a cut
    float shore = smoothstep(0.35, 1.5, y) * smoothstep(0.05, 0.75, dens) * smoothfall(0.45, 1.0, saturate(d / F.grass.y));
    o.root = float3(xz.x, y, xz.y);
    o.tn = normalize(nmap.SampleLevel(s_lin, suv, 0).xyz * 2.0h - 1.0h);
    if (float(o.tn.y) < 0.78)
        return false;
    o.tone = grass_tone(noise, xz);
    float meadow = float(sp.y) / max(float(sp.x + sp.y), 0.01);
    meadow = saturate(meadow * 0.80 + 0.40 * float(o.tone.dry) * (1 - meadow));
    o.meadow = meadow;
    float tall = MEADOW ? th : smoothstep(0.30, 0.75, cl);
    float ht = lerp(0.17, 0.56, o.r3 * o.r3 * 0.5 + tall * 0.6) * (1 + 0.45 * meadow) * vis * lerp(0.30, 1.0, shore);
    if (d < 8)
    {
        // a blade in front of the lens or of the watched actor ducks
        ht *= leaf_view(o.root + float3(0, ht * 0.7, 0) - F.cam.xyz, 0);
        if (ht < 0.02)
            return false;
    }
    // small flowers in groups, white or yellow: some blades end in a coloured diamond instead of a point. Only on grassland, never on sand, snow or crops.
    o.bloom = MEADOW && o.r2 > 0.80 && d + o.r3 * 22.0 < 58.0 && sp.x + sp.y > 0.85h && nq.b + (half(o.mid) - 0.5h) * 0.7h > 0.62h;
    if (o.bloom)
        ht = max(ht, 0.16 * vis);
    o.ht = ht;
    o.wid = lerp(0.028, 0.048, o.r2) / sqrt(max(keep, 0.06));
    return true;
}

// blades part around people: bent outwards and flattened within half a metre
void part(Blade b, float v, inout float3 p)
{
    float2 off = 0;
    float fl0 = 0;
    for (int q = 0; q < 8; q++)
    {
        float4 who = push.at[q];
        if (who.w <= 0)
            break;
        float2 dv = b.xz - who.xz;
        float l = length(dv);
        float k0 = smoothfall(who.w * 0.35, who.w, l) * smoothfall(0.4, 1.2, abs(who.y - b.root.y));
        off += dv / max(l, 0.05) * k0;
        fl0 = max(fl0, k0);
    }
    p.xz += off * b.ht * 0.8 * v;
    p.y -= b.ht * v * 0.72 * fl0;
}

// Point at v (0 root, 1 tip) on a blade of length 1. bend = how far the tip is pushed sideways; it turns by at most about 85 degrees.
float3 grass_arc(float2 bend, float v, float3 up)
{
    float m = max(length(bend), 1e-3);
    float turn = 2 * m / (1 + 0.68 * m);
    turn = min(turn, 1.5);
    float a = turn * v;
    float2 dir = bend / m * ((1 - cos(a)) / turn);
    return up * (sin(a) / turn) + float3(dir.x, 0, dir.y);
}

// Own lean and wind at time `tm` add up to one bend: the blade curves over instead of stretching and folding at a joint.
float3 blow(Blade b, float2 lean, float v, float3 up, float tm)
{
    float2 wd = F.wind.xy;
    float gu = noise.SampleLevel(s_rep, b.xz * 0.018 - wd * tm * 0.075, 0).r;
    float g = smoothstep(0.30, 0.75, gu);
    float fl = sin(tm * 6.0 + b.r4 * 30) * 0.05 + sin(tm * 2.3 + dot(b.xz, wd) * 0.8) * 0.10;
    return grass_arc(lean + wd * ((g * 1.05 + fl) * 0.9 * F.wind.z), v, up) * (b.ht * 0.88);
}

// Height of a row on a flower. Near: a head on a stalk. From 16 m on only the head, a stalk would colour with it.
float flower_row(uint row, uint rows)
{
    if (rows < 3)
        return lerp(0.76, 1.0, float(row) / float(rows));
    return row == 0 ? 0.0 : lerp(0.80, 1.0, float(row - 1) / float(rows - 1));
}

[shader("vertex")]
GO grass_vs(uint vid: SV_VulkanVertexID, uint iid: SV_VulkanInstanceID)
{
    GO o;
    o.pos = float4(0, 0, -1, 1);
    o.prev = 0;
    o.col = 0;
    o.n = 0;
    o.ao = 0;
    o.tl = 0;
    uint vpb = cfg.y;
    uint k = vid % vpb;
    Blade b;
    if (!grow(vid / vpb, tiles[iid], b))
        return o;
    float a = b.r4 * 6.2831853;
    float3 side = float3(cos(a), 0, sin(a));
    float3 toc = normalize(float3(F.cam.x - b.xz.x, 0.0, F.cam.z - b.xz.y));
    float3 cs = cross(float3(0, 1, 0), toc);
    side = normalize(lerp(side * sign(dot(side, cs) + 1e-4), cs, 0.55));
    float3 fw = cross(side, float3(0, 1, 0)) * (b.r2 > 0.5 ? 1.0 : -1.0);
    uint rows = (vpb - 1) / 2;
    uint row = min(k / 2, rows);
    bool head = b.bloom && row + 1 == rows;
    float v = b.bloom ? flower_row(row, rows) : float(row) / float(rows);
    float broad = head ? 1.2 : b.bloom ? 0.45 : 1 - v * 0.75;
    float sd = k == vpb - 1 ? 0.0 : (k & 1) != 0 ? 1.0 : -1.0;
    float2 lean = (MEADOW ? fw.xz * 0.6 + b.own * 0.8 : fw.xz) * lerp(0.12, 0.5, b.r3);
    float3 up = normalize(float3(b.tn) * 0.4 + float3(0, 1, 0));
    float3 p = b.root + side * (sd * b.wid * broad * 0.5);
    part(b, v, p);
    float3 pc = p + blow(b, lean, v, up, F.cam.w);
    float3 pp = p + blow(b, lean, v, up, F.prev_cam.w);
    o.pos = F.vp * float4(pc, 1);
    o.prev = (F.prev_vp * float4(pp, 1)).xyw;

    float wg = noise.SampleLevel(s_rep, b.xz * 0.018 - F.wind.xy * F.cam.w * 0.075, 0).r;
    float mip = float(grl.z);
    half3 c = albT.SampleLevel(s_lin, float3(b.r, grl.x), mip).rgb * half(1 - b.meadow);
    c += albT.SampleLevel(s_lin, float3(b.r, grl.y), mip).rgb * half(b.meadow);
    c = c * b.tint.rgb * 1.9922h * b.tone.c;
    half far = half(smoothstep(14.0, 48.0, b.d));
    half3 tip = c * half3(1.16h, 1.14h, 1.02h) * half(0.88 + 0.26 * b.r2) * half(1 + 0.22 * smoothstep(0.42, 0.72, wg));
    o.col = Var3(lerp(c * lerp(0.74h, 0.97h, far), lerp(tip, c * 1.05h, half3(far)), half3(half(v))));
    if (b.bloom && (rows < 3 || row + 1 >= rows))
        o.col = Var3(b.mid < 0.5 ? half3(0.80h, 0.80h, 0.74h) : half3(0.80h, 0.56h, 0.06h));
    float3 bn = normalize(cross(side, up * 1.0 + fw * v));
    if (dot(bn, F.cam.xyz - b.root) < 0)
        bn = -bn;
    o.n = Var3(normalize(lerp(half3(bn), b.tn, half3(half(lerp(0.72, 1.0, float(far)))))));
    o.ao = Var(lerp(lerp(0.78h, 1.0h, half(v)), 1.0h, far));
    o.tl = Var(0.28h);
    return o;
}

[shader("fragment")]
GB grass_fs(GO i)
{
    GB o;
    o.hdr = 0;
    o.alb = Out4(half4(half3(i.col), half(i.ao)));
    o.nrm = Out4(half4(oct_enc(normalize(half3(i.n))), 0.85h, half(1.0 / 3.0)));
    o.misc = Out4(half4(0, half(i.tl), 1, 0));
    o.mot = Out2(motion(i.pos.xy, i.prev));
    o.depth = i.pos.z;
    return o;
}
