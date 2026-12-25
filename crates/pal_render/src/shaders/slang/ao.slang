// Ambient occlusion at half resolution: horizon search in the depth copy, then a small blur that respects depth. `ao2_cs` and `ao_blur2_cs` are what the game
// uses: the same with less memory traffic (their half-size depth comes from ao_half.slang).
#include "written.slang"
[[vk::image_format("rg16f")]] WRITTEN(1) WTexture2D<half2> dst; // occlusion, view depth
#include "common.slang"

TEXTURE(0) Texture2D<float> dt AT_T(0);   // ao_cs: depth of the scene
TEXTURE(0) Texture2D<half4> src AT_T(0);  // ao_blur_cs: occlusion, view depth
TEXTURE(0) Texture2D<float4> src_wide AT_T(0); // ao_blur2_cs: the same; Vulkan cannot gather into half
TEXTURE(2) Texture2D<float> zh AT_T(2);   // ao2_cs: half-size view depth in metres, 0 = sky

// Directions and samples per direction: two of four as designed, one of four, or three of six.
[[vk::constant_id(8)]] const bool AO_LESS = false;
[[vk::constant_id(9)]] const bool AO_MORE = false;

float3 vpos(float2 px, float z) { return px_ray(px) * z; } // camera-relative world position

[numthreads(8, 8, 1)]
[shader("compute")]
void ao_cs(uint2 id: SV_DispatchThreadID)
{
    float2 hs = floor(F.size.xy * 0.5);
    if (any(float2(id) >= hs))
        return;
    uint2 p = id * 2;
    int2 mx = int2(F.size.xy) - 1;
    float d0 = dt[p];
    if (d0 <= 0)
    {
        dst.Store(id, half2(1, 0));
        return;
    }
    float nr = F.sun.w;
    float z = nr / d0;
    float2 px = float2(p) + 0.5;
    float3 P = vpos(px, z);
    // normal from the closer neighbour on each axis
    float zl = nr / max(dt[uint2(clamp(int2(p) - int2(1, 0), int2(0), mx))], 1e-6);
    float zr = nr / max(dt[uint2(clamp(int2(p) + int2(1, 0), int2(0), mx))], 1e-6);
    float zu = nr / max(dt[uint2(clamp(int2(p) - int2(0, 1), int2(0), mx))], 1e-6);
    float zd = nr / max(dt[uint2(clamp(int2(p) + int2(0, 1), int2(0), mx))], 1e-6);
    float3 ex = abs(zl - z) < abs(zr - z) ? P - vpos(px - float2(1, 0), zl) : vpos(px + float2(1, 0), zr) - P;
    float3 ey = abs(zu - z) < abs(zd - z) ? P - vpos(px - float2(0, 1), zu) : vpos(px + float2(0, 1), zd) - P;
    float3 N = normalize(cross(ey, ex));
    float3 V = -normalize(P);
    if (dot(N, V) < 0)
        N = -N;
    float R = 1.1;
    float rp = min(R / (z * length(F.cam_u.xyz)) * F.size.y * 0.5, 90.0);
    if (rp < 2.5)
    {
        dst.Store(id, half2(1, half(z)));
        return;
    }
    float nz = ign(float2(id), F.jit.w), n2 = ign(float2(id.yx) + 17.0, F.jit.w);
    float vis = 0;
    for (int s = 0; s < 2; s++)
    {
        float a = (s + nz) * 1.5707963;
        float2 dir = float2(cos(a), sin(a));
        float3 D = normalize(normalize(F.cam_r.xyz) * dir.x - normalize(F.cam_u.xyz) * dir.y);
        float3 od = D - V * dot(D, V);
        float3 ax = normalize(cross(od, V));
        float3 pn = N - ax * dot(N, ax);
        float pl = max(length(pn), 1e-4);
        float cn = saturate(dot(pn, V) / pl);
        float g = sign(dot(od, pn)) * acos(cn);
        float hz[2];
        for (int k = 0; k < 2; k++)
        {
            float sg = k != 0 ? 1.0 : -1.0;
            float lo = cos(g + sg * 1.5707963);
            float h = lo;
            for (int i = 0; i < 4; i++)
            {
                float f = (i + n2) / 4;
                f = f * f + 1.5 / rp;
                float2 q = px + dir * (sg * f * rp);
                int2 qi = clamp(int2(q), int2(0), mx);
                float dq = dt[uint2(qi)];
                if (dq <= 0)
                    continue;
                float3 S = vpos(float2(qi) + 0.5, nr / dq) - P;
                float l = length(S);
                float c = dot(S, V) / max(l, 1e-4);
                float w = saturate(1 - sq(l / R));
                h = max(h, lerp(lo, c, w));
            }
            hz[k] = acos(clamp(h, -1.0, 1.0));
        }
        float h0 = g + max(-hz[0] - g, -1.5707963), h1 = g + min(hz[1] - g, 1.5707963);
        vis += pl * 0.25 * ((cn + 2 * h0 * sin(g) - cos(2 * h0 - g)) + (cn + 2 * h1 * sin(g) - cos(2 * h1 - g)));
    }
    dst.Store(id, half2(half(saturate(vis * 0.5)), half(min(z, 60000.0))));
}

[numthreads(8, 8, 1)]
[shader("compute")]
void ao_blur_cs(uint2 id: SV_DispatchThreadID)
{
    int2 hs = int2(F.size.xy * 0.5);
    if (any(int2(id) >= hs))
        return;
    half2 c = src[id].rg;
    float s = 0, w = 0;
    for (int y = -2; y <= 1; y++)
        for (int x = -2; x <= 1; x++)
        {
            half2 q = src[uint2(clamp(int2(id) + int2(x, y), int2(0), hs - 1))].rg;
            float k = saturate(1 - abs(float(q.g - c.g)) / (0.04 * float(c.g) + 0.02)) + 1e-3;
            s += q.r * k;
            w += k;
        }
    dst.Store(id, half2(half(s / w), c.g));
}

// Depth of a neighbour of pixel `p`, for the normal.
float beside(uint2 p, int2 step, int2 last) { return F.sun.w / max(dt[uint2(clamp(int2(p) + step, int2(0), last))], 1e-6); }

// Highest thing (as a cosine to the view) along one side of a slice, `along` in half-size pixels per step length.
float horizon(uint2 id, float2 along, float lowest, float reach, float jitter, int steps, float3 P, half3 Vh)
{
    const float R = 1.1;
    int2 last = int2(floor(F.size.xy * 0.5)) - 1;
    half lo = half(lowest), h = lo;
    for (int i = 0; i < steps; i++)
    {
        float f = (i + jitter) / steps;
        int2 qi = clamp(int2(float2(id) + 0.5 + along * (f * f * reach * 0.5 + 1.0)), int2(0), last);
        float zq = zh[uint2(qi)];
        if (zq <= 0 || all(qi == int2(id)))
            continue;
        float3 S = vpos(float2(qi) * 2 + 0.5, zq) - P;
        float l2 = dot(S, S);
        if (l2 > R * R)
            continue;
        half il = half(rsqrt(max(l2, 1e-8)));
        half c = dot(half3(S), Vh) * il;
        half w = half(1 - l2 / (R * R));
        h = max(h, lerp(lo, c, w));
    }
    return acos(clamp(float(h), -1.0, 1.0));
}

// The same occlusion as `ao_cs`; the far steps read the half-size depth instead of single texels spread over the full-size one. Normal and centre still come
// from full resolution.
[numthreads(8, 8, 1)]
[shader("compute")]
void ao2_cs(uint2 id: SV_DispatchThreadID)
{
    int dirs = AO_LESS ? 1 : AO_MORE ? 3 : 2;
    int steps = AO_MORE ? 6 : 4;
    float slice = AO_LESS ? 3.1415927 : AO_MORE ? 1.0471976 : 1.5707963;
    float share = AO_LESS ? 1.0 : AO_MORE ? 0.33333333 : 0.5;
    if (any(float2(id) >= floor(F.size.xy * 0.5)))
        return;
    uint2 p = id * 2;
    int2 mx = int2(F.size.xy) - 1;
    float d0 = dt[p];
    if (d0 <= 0)
    {
        dst.Store(id, half2(1, 0));
        return;
    }
    float z = F.sun.w / d0;
    float2 px = float2(p) + 0.5;
    float3 P = vpos(px, z);
    // normal from the closer neighbour on each axis
    float zl = beside(p, int2(-1, 0), mx), zr = beside(p, int2(1, 0), mx);
    float zu = beside(p, int2(0, -1), mx), zd = beside(p, int2(0, 1), mx);
    float3 ex = abs(zl - z) < abs(zr - z) ? P - vpos(px - float2(1, 0), zl) : vpos(px + float2(1, 0), zr) - P;
    float3 ey = abs(zu - z) < abs(zd - z) ? P - vpos(px - float2(0, 1), zu) : vpos(px + float2(0, 1), zd) - P;
    float3 N = normalize(cross(ey, ex));
    float3 V = -normalize(P);
    if (dot(N, V) < 0)
        N = -N;
    float rp = min(1.1 / (z * length(F.cam_u.xyz)) * F.size.y * 0.5, 90.0);
    if (rp < 2.5)
    {
        dst.Store(id, half2(1, half(z)));
        return;
    }
    float nz = ign(float2(id), F.jit.w), n2 = ign(float2(id.yx) + 17.0, F.jit.w);
    float vis = 0;
    float3 cr = normalize(F.cam_r.xyz), cu = normalize(F.cam_u.xyz);
    half3 Vh = half3(V);
    for (int s = 0; s < dirs; s++)
    {
        float a = (s + nz) * slice;
        float2 dir = float2(cos(a), sin(a));
        float3 D = cr * dir.x - cu * dir.y;
        float3 od = D - V * dot(D, V);
        float3 ax = normalize(cross(od, V));
        float3 pn = N - ax * dot(N, ax);
        float pl = max(length(pn), 1e-4);
        float cn = saturate(dot(pn, V) / pl);
        float g = sign(dot(od, pn)) * acos(cn);
        float sg0 = sin(g);
        float hz0 = horizon(id, -dir, sg0, rp, n2, steps, P, Vh);
        float hz1 = horizon(id, dir, -sg0, rp, n2, steps, P, Vh);
        float h0 = g + max(-hz0 - g, -1.5707963), h1 = g + min(hz1 - g, 1.5707963);
        vis += pl * 0.25 * ((cn + 2 * h0 * sg0 - cos(2 * h0 - g)) + (cn + 2 * h1 * sg0 - cos(2 * h1 - g)));
    }
    dst.Store(id, half2(half(saturate(vis * share)), half(min(z, 60000.0))));
}

// `ao_blur_cs` with four gathers per channel instead of sixteen reads.
[numthreads(8, 8, 1)]
[shader("compute")]
void ao_blur2_cs(uint2 id: SV_DispatchThreadID)
{
    int2 hs = int2(F.size.xy * 0.5);
    if (any(int2(id) >= hs))
        return;
    half2 c = half2(src_wide[id].rg);
    if (c.g <= 0)
    {
        dst.Store(id, half2(1, c.g));
        return;
    }
    half s = 0, w = 0, ik = 1.0h / (0.04h * c.g + 0.02h);
    uint wide, high;
    src_wide.GetDimensions(wide, high);
    float2 k = 1.0 / float2(wide, high), top = float2(hs) - 1.0;
    for (int y = 0; y < 2; y++)
        for (int x = 0; x < 2; x++)
        {
            float2 uv = clamp(float2(id) + float2(x, y) * 2 - 1.0, float2(1.0), top) * k;
            half4 a = half4(src_wide.GatherRed(s_pt, uv)), z = half4(src_wide.GatherGreen(s_pt, uv));
            half4 q = saturate(1.0h - abs(z - c.g) * ik) + 1e-3h;
            s += dot(a, q);
            w += dot(q, half4(1));
        }
    dst.Store(id, half2(s / w, c.g));
}
