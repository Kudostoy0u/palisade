// What every shader shares: frame uniforms, G-buffer, samplers, wind, sky, haze, shadows, surface shading, terrain height.
// One source for Metal and Vulkan. docs/VULKAN.md says how it is compiled.
//
// Resources are global, and a buffer slot may mean one thing in a vertex shader and another in a fragment shader. That is safe because every entry point is
// compiled on its own (tools/slang/build.sh): it only gets what it uses.

#ifdef PAL_VULKAN
// 16 bit values may not cross shader stages on every Vulkan card.
typealias Var = float; typealias Var3 = float3; typealias Var4 = float4;
typealias Out1 = float; typealias Out2 = float2; typealias Out4 = float4;
typealias Tile1 = float4; typealias Tile2 = float4; typealias Tile4 = float4; // Vulkan reads attachments as four 32-bit numbers; take .x or .xy
// One descriptor set per stage (PAL_SET from build.sh: 0 vertex and compute, 1 fragment), in it one range per sort of resource; same numbers in gpu/vulkan/bind.rs.
#define BUFFER(n) [[vk::binding(n, PAL_SET)]]
#define TEXTURE(n) [[vk::binding(16 + n, PAL_SET)]]
#define SAMPLER(n) [[vk::binding(40 + n, PAL_SET)]]
#define TILE(n) [[vk::input_attachment_index(n)]] [[vk::binding(48 + n, PAL_SET)]]
#define AT_B(n)
#define AT_T(n)
#define AT_S(n)
#else
typealias Var = half; typealias Var3 = half3; typealias Var4 = half4;
typealias Out1 = half; typealias Out2 = half2; typealias Out4 = half4;
typealias Tile1 = float; typealias Tile2 = half2; typealias Tile4 = half4;
#define BUFFER(n)
#define TEXTURE(n)
#define SAMPLER(n)
#define TILE(n) [[vk::input_attachment_index(n)]]
#define AT_B(n) : register(b##n)
#define AT_T(n) : register(t##n)
#define AT_S(n) : register(s##n)
#endif

static const float PI = 3.14159265358979;

// Four columns, the way glam stores a Mat4. Not a Slang matrix: whether those are rows or columns in memory depends on the target.
struct M4
{
    float4 c0, c1, c2, c3;
};
[ForceInline] float4 operator*(M4 m, float4 v) { return m.c0 * v.x + m.c1 * v.y + m.c2 * v.z + m.c3 * v.w; }

// Mirrors `FrameU` in frame.rs. All vectors are float4 to keep layouts trivial.
struct Frame
{
    M4 vp, vp_nj, prev_vp, view;
    float4 cam, cam_r, cam_u, cam_f, prev_cam; // cam.w = time, prev_cam.w = previous time, cam_r/u scaled by tan(half fov)
    float4 size;     // render w,h, 1/w,1/h
    float4 alloc;    // attachment w,h, 1/w,1/h
    float4 jit;      // jitter ndc xy, mip bias, frame index
    float4 sun;      // direction to sun, near plane
    float4 sun_col, amb_sky, amb_hor, amb_gnd;
    float4 fog;      // density, height falloff, look check mode, outside-storm amount 0..1
    float4 storm;    // centre xz, radius, active
    float4 terr;     // origin xz, 1/spacing, samples per side
    float4 wind;     // dir xz, strength, 1 while plants are pushed aside
    float4 misc;     // cloud crossfade, point light count, ao strength, shadow quality
    float4 grass;    // density, radius, share of the blades, 1 / share
    float4 out_size; // output w,h,1/w,1/h
    M4 csm[5];       // world -> shadow uv/depth; [4] is the top-down sky-visibility map
    float4 csm_p[5]; // texel size m, depth range m, valid, filter radius texels
    float4 near;     // metres to the watched actor (0 off), radius of the cone kept free of solid things, brightness of unlit colours (1 by day), half the width of a watched vehicle (0 a person)
    uint4 movers[24]; // cascades 1 to 3: 32 x 32 cells, one bit each, set where the layer of the moving things (cascade + 3) has a caster
    float4 sky_zen, sky_mid, sky_hor, sky_low, glow, disc; // light.rs SkyU: sky overhead, half way, horizon, below it; around the sun; the sun itself
    float4 haze, haze_up, haze_sun;                        // far land: level, looking up or down, towards the sun
    float4 cloud_sun, cloud_low, cloud_top;
    float4 holes[3]; // house walls the view passes through: two planes (normal towards the lens and distance, both times 0..1), ball in which they count
};

BUFFER(0) ConstantBuffer<Frame> F AT_B(0);

struct MatU
{
    float tile, metal, spec, brk;
    uint flags;
    uint slot;  // layer, bit 7 = in the 2K array
    float look; // see person() in light.slang
    uint p2;
};
static const uint M_CUTOUT = 1, M_FOLIAGE = 2, M_GLASS = 4, M_EMISSIVE = 8, M_SKIN = 16, M_THIN = 64;

// What a surface writes into the G-buffer.
struct GB
{
    Out4 hdr : SV_Target0;  // emission in, lit colour out; a = ambient fraction (for AO)
    Out4 alb : SV_Target1;  // sRGB albedo, a = baked AO
    Out4 nrm : SV_Target2;  // oct normal, roughness, class (0 std, 1 foliage, 2 skin, 3 thin cloth)
    Out4 misc : SV_Target3; // metallic, spec/translucency, dynamic flag, look
    Out2 mot : SV_Target4;  // prev uv - cur uv
    float depth : SV_Target5;
};

// Bound by the renderer once per pass, in this order.
SAMPLER(0) SamplerState s_lin AT_S(0);              // clamp
SAMPLER(1) SamplerState s_rep AT_S(1);              // repeat
SAMPLER(2) SamplerState s_pt AT_S(2);               // nearest, clamp
SAMPLER(3) SamplerState s_ground AT_S(3);           // repeat, anisotropy 4
SAMPLER(4) SamplerState s_aniso AT_S(4);            // repeat, anisotropy 8
SAMPLER(5) SamplerComparisonState s_cmp AT_S(5);    // clamp, less or equal

float sq(float x) { return x * x; }
float luma(float3 c) { return dot(c, float3(0.2126, 0.7152, 0.0722)); }
half3 to_lin(half3 c) { return c * (c * (c * 0.305306011h + 0.682171111h) + 0.012522878h); }
uint4 bytes(uint x) { return uint4(x & 255, (x >> 8) & 255, (x >> 16) & 255, x >> 24); }
// 1 at `low` falling to 0 at `high`. smoothstep with its edges the wrong way round is undefined outside Apple's chips.
float smoothfall(float low, float high, float x) { return 1 - smoothstep(low, high, x); }
half smoothfall(half low, half high, half x) { return 1.0h - smoothstep(low, high, x); }

half2 oct_enc(half3 n)
{
    n /= (abs(n.x) + abs(n.y) + abs(n.z));
    half2 e = n.y >= 0 ? n.xz : (1.0h - abs(n.zx)) * select(n.xz >= 0.0h, half2(1), half2(-1));
    return e * 0.5h + 0.5h;
}
half3 oct_dec(half2 e)
{
    e = e * 2.0h - 1.0h;
    half3 n = half3(e.x, 1.0h - abs(e.x) - abs(e.y), e.y);
    half t = saturate(-n.y);
    n.xz += select(n.xz >= 0.0h, half2(-t), half2(t));
    return normalize(n);
}

// Interleaved gradient noise, moving with the frame number.
float ign(float2 p, float frame)
{
    p += 5.588238 * fmod(frame, 64.0);
    return frac(52.9829189 * frac(dot(p, float2(0.06711056, 0.00583715))));
}
float hash01(inout uint s)
{
    s = s * 747796405u + 2891336453u;
    uint w = ((s >> ((s >> 28) + 4u)) ^ s) * 277803737u;
    return float((w >> 22) ^ w) * 2.3283064e-10;
}

// Ray through a pixel centre, as long as one metre of view depth.
float3 px_ray(float2 px)
{
    float2 ndc = float2(px.x * F.size.z * 2 - 1, 1 - px.y * F.size.w * 2) - F.jit.xy;
    return F.cam_f.xyz + F.cam_r.xyz * ndc.x + F.cam_u.xyz * ndc.y;
}

// How much of a leaf stays visible at `rel` (camera to pixel): none between the camera and the watched actor (F.near.x metres ahead) around the line of
// sight, and little right in front of any lens (scopes too). What stands behind the actor, or beside the view, is untouched. `inside`: the actor stands
// inside this very plant; then the leaves round his body and in the middle of the picture go too, also a little behind him; aiming clears the whole way out.
// A hedge he only stands behind stays closed.
static const float LEAF_NEAR = 1.5, LEAF_OUT = 2.9;
float leaf_view(float3 rel, float inside)
{
    float z = dot(rel, F.cam_f.xyz), c = F.near.x;
    float lens = smoothstep(0.8, LEAF_NEAR, z);
    if (c <= 0.0)
        return lens;
    if (inside > 0.998)
        return smoothstep(0.3, 0.7, z); // 1 = a low crop: it ducks below the lens (see below)
    float k = saturate(z / c);
    float aim = saturate((2.6 - c) / 0.8) * inside;
    float past = saturate((z - c) / 0.8);
    float w = lerp(0.28, 1.05 + 0.40 * inside, k) - 0.2 * past * (1 - inside) + F.near.w * k * (1 - past);
    // a cone from the lens to the actor, who stands left of the view line; a vehicle stands on it
    float3 q = rel - F.cam_f.xyz * z + F.cam_r.xyz * (F.near.w > 0 ? 0.0 : 0.40 * k * (1 - past));
    float r = length(q);
    float e = c + 0.3 * saturate((2.6 - c) / 0.8) + max((LEAF_OUT - 0.3) * aim, 1.9 * inside);
    return min(lens, max(smoothstep(w, w * 1.5, r), smoothstep(e - 0.9, e - 0.2, z)));
}

// Low crops do not vanish in front of the watched actor, they duck: `top` metres tall at height `root`, the plant at `wp` keeps this share of its height.
// The field gets a dip whose tips stay in the light and whose ground stays covered. Free are the figure from the hip up and the line of sight; at the lens
// every stalk stays below the eye.
float duck(float3 wp, float root, float top)
{
    float c = F.near.x, fl = length(F.cam_f.xz);
    float2 e = wp.xz - F.cam.xz;
    if (c <= 0.0 || fl < 0.2 || dot(e, e) > (c + 4) * (c + 4))
        return 1;
    float2 f = F.cam_f.xz / fl;
    float z = dot(e, f), x = dot(e, float2(-f.y, f.x)), C = c * fl, k = saturate(z / C);
    float line = F.cam.y + F.cam_f.y / fl * z - root;
    float far = C + LEAF_OUT * saturate((2.6 - c) / 0.8);
    float front = smoothstep(-0.3, 0.3, z);
    float wide = F.near.w; // half a vehicle
    float body = (1 - smoothstep(C + 0.10 + wide, C + 1.30 + wide, z)) * (1 - smoothstep(0.40, 1.60, abs(x + (wide > 0 ? 0.0 : 0.72) * k) - wide * k)) * front;
    float view = (1 - smoothstep(far + 0.15, far + 0.9, z)) * (1 - smoothstep(0.25, 1.30, abs(x))) * front;
    float lens = 1 - smoothstep(0.9, 1.9, length(e));
    float low = min(lerp(top, line - 0.25, view), lerp(top, F.cam.y - root - 0.45, lens));
    float h = min(top, min(lerp(top, line - 0.35 - 0.20 * k, body), low));
    return clamp(h / top, 0.40, 1.0);
}

// 0..1: how close a stalk stands to the dip. Its lower half, usually hidden and baked dark, is in view there and gets the light of an open edge.
float dip(float3 wp)
{
    float2 f = F.cam_f.xz * F.near.x, e = wp.xz - F.cam.xz;
    return 1 - smoothstep(0.9, 3.0, length(e - f * saturate(dot(e, f) / max(dot(f, f), 1e-3))));
}

half2 motion(float2 px, float3 prev)
{
    float2 cur = px * F.size.zw - float2(F.jit.x, -F.jit.y) * 0.5;
    float2 p = prev.xy / prev.z;
    return half2(float2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5) - cur);
}

// 0..1: a wheel has gone over this spot, 0.9 m beside the middle of the lane (trace.rs, TOP and SLOPE), and the stalks have come to rest: down to the soil
float wheels(float4 b, float dt)
{
    // m/s: gone before the middle, which stands up through the same lean, gets there
    return (1 - smoothstep(0.048, 0.068, abs(length(b.xy) - 1.35))) * (1 - smoothstep(0.03, 0.30, length(b.xy - b.zw) / max(dt, 1e-3)));
}

// Main sway travels as gust fronts, flutter is per leaf.
// Plants pushed aside by whoever moves through them (trace.rs): one spring per metre, xy now, zw last frame, in metres.
float4 trace_at(StructuredBuffer<int16_t4> TR, float2 p)
{
    float2 q = floor(p), f = p - q;
    f = f * f * (3 - 2 * f);
    int2 i = int2(q), a = i & 127, b = (i + 1) & 127;
    float4 n = lerp(float4(TR[a.y * 128 + a.x]), float4(TR[a.y * 128 + b.x]), f.x);
    float4 s = lerp(float4(TR[b.y * 128 + a.x]), float4(TR[b.y * 128 + b.x]), f.x);
    return lerp(n, s, f.y) * (1.5 / 32767.0);
}
// h: height above the root. The stalk leans over, so the tip sinks as it moves out.
float3 lean(float2 o, float h, float w)
{
    float m = length(o);
    if (m < 1e-4)
        return 0;
    float a = min(m * 1.25, 1.35) * saturate(w * 2.4) * smoothfall(2.4, 3.4, h), r = min(h, 1.3);
    float2 d = o / m * (r * sin(a));
    return float3(d.x, r * (cos(a) - 1), d.y);
}
float3 wind_off(float3 wp, float w, float t)
{
    if (w <= 0)
        return 0;
    float2 d = F.wind.xy;
    float ph = dot(wp.xz, d);
    float gust = 0.55 + 0.45 * sin(ph * 0.09 - t * 1.1) * sin(ph * 0.031 + wp.x * 0.02 - t * 0.47);
    float sway = (sin(t * 1.7 - ph * 0.35) * 0.35 + 0.65) * gust;
    float3 q = wp * 2.7;
    float3 fl = float3(sin(t * 5.1 + q.y + q.z), sin(t * 4.3 + q.x) * 0.6, sin(t * 5.7 + q.x + q.y)) * 0.022;
    return (float3(d.x, -0.12, d.y) * sway * 0.20 * w * w + fl * w * gust) * F.wind.z;
}

// ---- atmosphere ----
static const float3 SQUALL_FOG = float3(0.060, 0.082, 0.138); // slate between #4A5670 and #2C344C, never violet
float3 sky_grad(float3 d)
{
    float y = max(d.y, 0.0);
    float s = saturate(dot(d, F.sun.xyz));
    float3 zen = F.sky_zen.xyz, mid = F.sky_mid.xyz, hor = F.sky_hor.xyz;
    float3 c = lerp(hor, mid, smoothstep(0.0, 0.26, y));
    c = lerp(c, zen, smoothstep(0.12, 0.95, y));
    c += F.glow.xyz * (0.10 * pow(s, 6.0) + 0.22 * pow(s, 48.0)) * (1 - 0.5 * y);
    if (d.y < 0)
        c = lerp(c, F.sky_low.xyz, saturate(-d.y * 3));
    return c * F.amb_hor.w;
}

// Height fog with sun in-scatter. Returns (inscatter, transmittance).
// Art bible curve: none before 60 m, 12 % at 200 m, 35 % at 500 m, 60 % at 1000 m; #BFE0F2, warmed to #F3E3C4 near the sun.
float4 aerial(float3 wp)
{
    float3 v = wp - F.cam.xyz;
    float dist = length(v);
    float3 d = v / max(dist, 1e-3);
    float k = F.fog.y;
    float dy = d.y * dist * k;
    float hterm = exp(-max(F.cam.y, 0.0) * k) * (abs(dy) > 1e-3 ? (1 - exp(-dy)) / dy : 1.0);
    float od = F.fog.x * max(dist - 60.0, 0.0) * clamp(hterm, 0.10, 1.0);
    float T = exp(-od);
    float s = saturate(dot(d, F.sun.xyz));
    float3 col = lerp(F.haze_up.xyz, F.haze.xyz, exp(-abs(d.y) * 5));
    col = lerp(col, F.haze_sun.xyz, 0.75 * smoothstep(0.86, 0.995, s)) * F.amb_hor.w * 0.92;
    float o = F.fog.w;
    if (o > 0)
    {
        float To = exp(-dist * 0.014 * o);
        col = lerp(col, SQUALL_FOG * F.near.z, o);
        T *= To;
    }
    return float4(col * (1 - T), T);
}

// Large-scale colour life of grassland, shared by ground and blades: tufts, dry crowns, cool hollows.
struct Tone
{
    half3 c;
    half dry;
    half mid; // 42 m noise, 0..1
};
Tone grass_tone(Texture2D<half4> noise, float2 xz)
{
    half a = noise.SampleLevel(s_rep, xz * 0.0061, 0).r;
    half b = noise.SampleLevel(s_rep, xz * 0.0017 + 0.31, 0).r;
    half m = noise.SampleLevel(s_rep, xz * 0.0238, 0).r;
    Tone t;
    t.mid = m;
    t.c = half3(0.36h + 0.17h * a, 0.52h + 0.13h * a, 0.22h + 0.15h * a) * (0.90h + 0.20h * m);
    t.dry = smoothstep(0.52h, 0.72h, b * 0.65h + m * 0.35h);
    half cool = smoothfall(0.26h, 0.46h, b);
    t.c *= lerp(half3(1), half3(1.30h, 1.04h, 0.90h), t.dry * 0.55h);
    t.c *= lerp(half3(1), half3(0.78h, 0.92h, 1.10h), cool * 0.8h);
    return t;
}

// Meadows live in patches of 3 to 8 m: thick, tall and cool green, or thin, short and dry. Blades and ground read the same value, so they change together.
// Off switch: false, then the blades stand evenly again. `fine` is the noise at 0.045 per metre (22 m), `mid` that at 0.0238 (42 m): together they repeat
// only after 380 m.
static const bool MEADOW = true;
half thick(half fine, half mid)
{
    return smoothstep(0.42h, 0.58h, fine * 0.55h + mid * 0.45h);
}

// ---- shadows ----
static const float2 VOGEL[12] = {
    {0.2, -0.0}, {-0.33, 0.31}, {0.05, -0.61}, {0.45, 0.60}, {-0.80, -0.15}, {0.75, -0.47}, {-0.23, 0.90}, {-0.45, -0.86},
    {0.94, 0.20}, {-0.40, -0.32}, {-0.74, 0.58}, {0.36, -0.92}
};
float2 turn(float ca, float sa, float2 v) { return float2(ca, sa) * v.x + float2(-sa, ca) * v.y; }

// Coverage in metres, combed along the wind so groups read as bands.
float cloud_cover(Texture2D<half4> noise, float2 w)
{
    float2 u = float2(w.x * 0.83 + w.y * 0.557, w.y * 0.83 - w.x * 0.557) * float2(1.0 / 13000.0, 1.0 / 6800.0);
    return float(noise.SampleLevel(s_rep, u, 4).r) * 0.74 + float(noise.SampleLevel(s_rep, u * 2.0 + 0.37, 4).r) * 0.26;
}
float cloud_shadow(Texture2D<half4> noise, float3 wp)
{
    float2 p = wp.xz + F.sun.xz / F.sun.y * (1500.0 - wp.y) + F.wind.xy * F.cam.w * 6.0;
    return 1.0 - 0.26 * smoothstep(0.55, 0.66, cloud_cover(noise, p));
}

float shadow_at(DepthTexture2DArray sm, float3 wp, float3 n, float ndl, float noise, int taps)
{
    float a = noise * 6.2831853;
    float ca = cos(a), sa = sin(a);
    for (uint c = 0; c < 4; c++)
    {
        if (F.csm_p[c].z == 0)
            continue;
        float tx = F.csm_p[c].x;
        float3 p = wp + n * tx * (1.1 + 1.6 * (1 - ndl));
        float3 q = (F.csm[c] * float4(p, 1)).xyz;
        float m = F.csm_p[c].w / 2048.0 + 0.002;
        // dither the hand-over to the next cascade
        float e = max(abs(q.x - 0.5), abs(q.y - 0.5)) * 2;
        if (e > 1 - m * 2 || (c < 3 && e > 0.88 + noise * 0.1) || (c < 3 && q.z > 1) || q.z < 0)
            continue;
        float r = F.csm_p[c].w / 2048.0;
        float s = 0;
        // ground below the last map: whatever that map holds is nearer to the sun, seen from the Courier
        float z = min(q.z, 1.0) - 0.02 / F.csm_p[c].y;
        uint2 cell = min(uint2(q.xy * 32), uint2(31));
        bool mover = c >= 1 && ((F.movers[(c - 1) * 8 + (cell.y >> 2)][cell.y & 3] >> cell.x) & 1) != 0;
        for (int i = 0; i < taps; i++)
        {
            float2 at = q.xy + turn(ca, sa, VOGEL[i]) * r;
            float t = sm.SampleCmpLevelZero(s_cmp, float3(at, c), z);
            if (mover)
                t = min(t, sm.SampleCmpLevelZero(s_cmp, float3(at, c + 3), z));
            s += t;
        }
        s /= taps;
        if (c == 3)
            s = lerp(s, 1.0, smoothstep(0.85, 0.98, e));
        return s;
    }
    return 1;
}

// Broad overhead occlusion: is there a roof or canopy above? 1 = open sky.
// ROOF_SLACK: metres of roof above a wall or ceiling that still count as open sky; ground, floors, roofs and leaves need the old 0.45.
static const float ROOF_SLACK = 0.08;
float sky_vis(DepthTexture2D top, float3 wp, float3 n, float noise, bool leaf)
{
    if (F.csm_p[4].z == 0)
        return 1;
    float3 q = (F.csm[4] * float4(wp + n * 0.35, 1)).xyz;
    float e = max(abs(q.x - 0.5), abs(q.y - 0.5)) * 2;
    if (e > 0.98)
        return 1;
    float a = noise * 6.2831853;
    float ca = cos(a), sa = sin(a);
    float r = F.csm_p[4].w;
    float s = 0;
    float slack = leaf ? 0.45 : lerp(ROOF_SLACK, 0.45, saturate(n.y * 1.5));
    float z = q.z - slack / F.csm_p[4].y;
    for (int i = 0; i < 6; i++)
        s += top.SampleCmpLevelZero(s_cmp, q.xy + turn(ca, sa, VOGEL[i]) * r, z);
    return lerp(s / 6, 1.0, smoothstep(0.8, 0.98, e));
}

// ---- surface shading ----
float2 env_brdf(float rough, float ndv)
{
    float4 r = rough * float4(-1, -0.0275, -0.572, 0.022) + float4(1, 0.0425, 1.04, -0.04);
    float a = min(r.x * r.x, exp2(-9.28 * ndv)) * r.x + r.y;
    return float2(-1.04, 1.04) * a + r.zw;
}
float ggx(float3 n, float3 v, float3 l, float rough)
{
    float a = max(rough * rough, 0.02);
    float3 h = normalize(v + l);
    float nh = saturate(dot(n, h)), lh = saturate(dot(l, h));
    float a2 = a * a;
    float d = nh * nh * (a2 - 1) + 1;
    return a2 / (d * d * 4 * max(lh * lh, 0.1) * (rough + 0.5));
}

struct Surf
{
    float3 alb, n;
    float rough, metal, spec, ao;
    uint cls;
};
// Light that comes through thin cloth to the side away from the sun. `lit` = sun on the far side. The dye tints it once more, dark dyes less than twice.
static const float CLOTH_SUN = 1.1, CLOTH_SKY = 0.75, CLOTH_AGLOW = 1.3; // the last: how much more when the sun stands right behind it
float3 through_cloth(Surf s, float3 wp, float lit)
{
    float3 dye = s.alb * (0.4 + 0.6 * sqrt(s.alb));
    float behind = saturate(dot(normalize(wp - F.cam.xyz), F.sun.xyz));
    lit *= 1 + CLOTH_AGLOW * behind * behind * behind;
    return dye * (F.sun_col.xyz * (CLOTH_SUN * lit * saturate(-dot(s.n, F.sun.xyz))) + F.amb_sky.xyz * (CLOTH_SKY * saturate(-s.n.y))) * s.ao;
}
struct Lit
{
    float3 c;
    float amb;
};

// Light in the shade. Every real surface throws back a little of the sky whatever its paint; without it black paint, gun metal and dark cloth became holes as soon as the sun was gone.
// It counts on dark paint only, is weaker under a roof and dies in contact shadows. `false` = as before.
static const bool SHADE_FILL = true;
static const float SHEEN = 0.012, SHEEN_EDGE = 0.010; // share of the sky given back: looking straight at it, more at the edges
static const float SKIN_FILL = 1.18, SKIN_ROOF = 0.57; // skin: fill in open shade, and what is left of the sky under a roof
float3 sheen(float3 dif, float3 amb, float open, float ndv, float ao)
{
    if (!SHADE_FILL)
        return float3(0);
    float3 hue = 0.5 + 0.65 * dif / (max(dif.r, max(dif.g, dif.b)) + 0.004); // half the colour of the paint: navy stays navy
    float share = open * ao / (1 + sq(sq(luma(dif) * 22.0))) * (SHEEN + SHEEN_EDGE * pow(1 - ndv, 4.0));
    return lerp(float3(luma(amb)), amb, 0.4) * hue * share;
}
float3 skin_fill(float3 amb, float open, float sv)
{
    if (!SHADE_FILL)
        return amb;
    amb *= lerp(float3(1), SKIN_FILL * float3(1.07, 0.98, 0.84), open * smoothstep(0.25, 0.75, sv));
    return lerp(float3(luma(amb)) * float3(1.12, 0.98, 0.80) * 0.98, amb, smoothstep(0.05, 0.55, sv));
}

Lit shade_leaf(Surf s, float3 v, float sh, float sv, float ndl)
{
    float3 sun = F.sun_col.xyz * sh;
    float d = saturate((ndl + 0.45) / 1.45);
    float back = pow(saturate(dot(-v, normalize(F.sun.xyz + s.n * 0.35))), 3.0);
    float3 trans = s.alb * float3(1.16, 1.12, 0.46) * (0.30 * saturate(-ndl * 0.6 + 0.45) + 0.75 * back) * sh * F.sun_col.xyz * s.spec;
    float3 amb = lerp(F.amb_gnd.xyz * 1.15, F.amb_sky.xyz, s.n.y * 0.5 + 0.5) * lerp(0.62, 1.28, s.ao) * lerp(0.80, 1.0, sv);
    amb += F.amb_sky.xyz * float3(0.74, 0.95, 0.46) * 0.84;
    amb *= lerp(float3(1), float3(1.26, 1.32, 2.05), 1 - sh);
    float3 ambc = s.alb * amb;
    float3 sp = F.sun_col.xyz * sh * ggx(s.n, v, F.sun.xyz, max(s.rough, 0.45)) * saturate(ndl) * 0.03;
    Lit o;
    o.c = s.alb * d * sun * lerp(0.62, 1.0, s.ao) + trans * lerp(0.35, 1.0, s.ao) + ambc + sp;
    o.amb = luma(ambc) / max(luma(o.c), 1e-4);
    return o;
}

Lit shade_skin(Surf s, float3 v, float sh, float sv, float ndl, float ndv)
{
    float3 sun = F.sun_col.xyz * sh;
    float3 w = saturate((ndl + float3(0.38, 0.20, 0.14)) / float3(1.38, 1.20, 1.14));
    float3 amb = lerp(F.amb_gnd.xyz, F.amb_sky.xyz, s.n.y * 0.5 + 0.5) * s.ao * lerp(SHADE_FILL ? SKIN_ROOF : 0.45, 1.0, sv);
    amb += pow(1 - ndv, 3.0) * F.amb_sky.xyz * 0.35 * s.ao;
    amb = skin_fill(amb, 1 - sh * smoothstep(0.0, 0.40, ndl), sv);
    float3 ambc = s.alb * amb;
    Lit o;
    o.c = s.alb * w * sun + ambc + F.sun_col.xyz * sh * ggx(s.n, v, F.sun.xyz, s.rough) * saturate(ndl) * 0.035;
    o.amb = luma(ambc) / max(luma(o.c), 1e-4);
    return o;
}

// Open shade is a colour: brighter fill, leaning blue-violet. Bare ground (class 3) and grey stone or tar (class 4) take less of the blue, steep faces least: with all of it rock looked violet.
static const bool GROUND_FILL = true; // `false` = the same fill for everything
float3 shade_fill(Surf s)
{
    float3 full = float3(1.50, 1.52, 2.00);
    if (!GROUND_FILL || s.cls < 3)
        return full;
    float hi = max(s.alb.r, max(s.alb.g, s.alb.b)), lo = min(s.alb.r, min(s.alb.g, s.alb.b));
    float grey = s.cls == 3 ? 1.0 : 1 - smoothstep(0.25, 0.45, (hi - lo) / (hi + 0.001));
    float3 less = lerp(float3(1.593, 1.616, 1.40), float3(1.544, 1.564, 1.60), smoothstep(0.5, 0.9, s.n.y));
    return lerp(full, less, grey * (1 - smoothstep(0.45, 0.65, luma(s.alb)))); // snow keeps its blue
}

// Sun + sky + bounce. `sh` = sun visibility, `sv` = sky visibility.
Lit shade(Surf s, float3 v, float sh, float sv)
{
    float ndl = dot(s.n, F.sun.xyz), ndv = saturate(dot(s.n, v));
    if (s.cls == 1)
        return shade_leaf(s, v, sh, sv, ndl);
    if (s.cls == 2)
        return shade_skin(s, v, sh, sv, ndl, ndv);
    float3 f0 = lerp(float3(0.04 * s.spec), s.alb, s.metal);
    float3 dif = s.alb * (1 - s.metal);
    float3 sun = F.sun_col.xyz * sh;
    float d = saturate(ndl);
    float3 r = reflect(-v, s.n);
    float up = s.n.y * 0.5 + 0.5;
    float3 amb = lerp(F.amb_gnd.xyz, F.amb_sky.xyz, smoothstep(0.0, 1.0, up));
    // light bounced back from sunlit surroundings
    amb += F.sun_col.xyz * 0.055 * saturate(dot(s.n, float3(-F.sun.x, 0.25, -F.sun.z)));
    // open shade is a colour: brighter fill, leaning blue-violet
    amb *= lerp(float3(1), shade_fill(s), (1 - sh * smoothstep(0.0, 0.40, ndl)) * smoothstep(0.25, 0.75, sv));
    // under a roof the light has bounced off boards and plaster
    amb = lerp(float3(luma(amb)) * float3(1.12, 0.98, 0.80) * 0.98, amb, smoothstep(0.05, 0.55, sv));
    float av = s.ao * lerp(0.66, 1.0, sv);
    float3 ambc = dif * amb * av + sheen(dif, amb, 1 - sh * smoothstep(0.0, 0.25, ndl), ndv, s.ao * lerp(0.75, 1.0, sv) * (1 - s.metal));
    float2 eb = env_brdf(s.rough, ndv);
    float3 env = sky_grad(normalize(lerp(r, s.n, s.rough * s.rough)));
    env = lerp(env, F.amb_gnd.xyz * 0.9, smoothfall(-0.35, 0.1, r.y));
    float so = saturate(pow(ndv + av, exp2(-16 * s.rough - 1)) - 1 + av);
    float3 spec_a = env * (f0 * eb.x + eb.y * saturate(s.spec)) * so;
    float3 F0 = f0 + (1 - f0) * pow(1 - saturate(dot(v, normalize(v + F.sun.xyz))), 5.0) * saturate(s.spec);
    float3 spec_d = sun * d * min(ggx(s.n, v, F.sun.xyz, s.rough), 24.0) * F0;
    Lit o;
    o.c = dif * d * sun + ambc + spec_a + spec_d;
    o.amb = luma(ambc + spec_a) / max(luma(o.c), 1e-4);
    return o;
}

// ---- terrain height ----
float hgt(StructuredBuffer<float> H, int2 i)
{
    int n = int(F.terr.w);
    i = clamp(i, 0, n - 1);
    return H[i.y * n + i.x];
}
// Height on the very triangle that is drawn.
float hgt_tri(StructuredBuffer<float> H, float2 xz)
{
    float2 p = (xz - F.terr.xy) * F.terr.z;
    float2 f = floor(p), q = p - f;
    int2 i = int2(f);
    float a = hgt(H, i), b = hgt(H, i + int2(1, 0)), c = hgt(H, i + int2(0, 1)), d = hgt(H, i + 1);
    return q.x > q.y ? a + (b - a) * q.x + (d - b) * q.y : a + (d - c) * q.x + (c - a) * q.y;
}

// ---- small geometry ----
struct Quad
{
    float4 pos : SV_Position;
    float2 uv : UV;
};
// One triangle that covers the screen, uv 0..1 from the top left.
Quad screen(uint v)
{
    Quad o;
    o.uv = float2((v << 1) & 2, v & 2);
    o.pos = float4(o.uv.x * 2 - 1, 1 - o.uv.y * 2, 0, 1);
    return o;
}
// Corner (0..1) of vertex 0..35 of a box, faces outwards counter-clockwise.
static const uint BOX[36] = {0, 1, 3, 0, 3, 2, 4, 6, 7, 4, 7, 5, 0, 4, 5, 0, 5, 1, 2, 3, 7, 2, 7, 6, 0, 2, 6, 0, 6, 4, 1, 5, 7, 1, 7, 3};
float3 box_corner(uint vid)
{
    uint c = BOX[vid];
    return float3(c & 1, (c >> 1) & 1, c >> 2);
}

// ---- the G-buffer read back in the pass that wrote it (tile memory on Apple's chips) ----
TILE(0) SubpassInput<Tile4> t_hdr;
TILE(1) SubpassInput<Tile4> t_alb;
TILE(2) SubpassInput<Tile4> t_nrm;
TILE(3) SubpassInput<Tile4> t_misc;
TILE(4) SubpassInput<Tile2> t_mot;
TILE(5) SubpassInput<Tile1> t_depth;
