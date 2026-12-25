// Our own temporal upscaler: this frame's samples plus the history, held to what its neighbourhood allows.
#include "written.slang"
[[vk::image_format("rgba16f")]] WRITTEN(4) WTexture2D<half4> dst;
#include "common.slang"

struct TaaU
{
    float4 a; // x = 1: forget the history
};
BUFFER(1) ConstantBuffer<TaaU> U AT_B(1);
TEXTURE(0) Texture2D<half4> col AT_T(0);
TEXTURE(1) Texture2D<float4> mot AT_T(1);
TEXTURE(2) Texture2D<float> dt AT_T(2);
TEXTURE(3) Texture2D<half4> hist AT_T(3);
TEXTURE(5) Texture2D<half4> react AT_T(5);

half largest(half3 c) { return max(max(c.r, c.g), c.b); }
// Tone mapped brightness and two colour differences, and back.
half3 tm_ycc(half3 c)
{
    c = c / (1.0h + largest(c));
    return half3(dot(c, half3(0.25h, 0.5h, 0.25h)), dot(c, half3(0.5h, 0.0h, -0.5h)), dot(c, half3(-0.25h, 0.5h, -0.25h)));
}
half3 ycc_inv(half3 c)
{
    half3 r = max(half3(c.x + c.y - c.z, c.x + c.z, c.x - c.y - c.z), half3(0.0h));
    return r / max(1.0h - largest(r), 0.004h);
}
half3 past(float2 uv) { return tm_ycc(hist.SampleLevel(s_lin, uv, 0).rgb); }

[numthreads(8, 8, 1)]
[shader("compute")]
void taa_cs(uint2 id: SV_DispatchThreadID)
{
    if (any(float2(id) >= F.out_size.xy))
        return;
    float2 uv = (float2(id) + 0.5) * F.out_size.zw;
    float2 px = uv * F.size.xy + float2(F.jit.x, -F.jit.y) * 0.5 * F.size.xy;
    int2 b = int2(floor(px)), mx = int2(F.size.xy) - 1;
    half3 s = 0, m1 = 0, m2 = 0;
    half w = 0, mw = 0;
    float bd = -1;
    int2 bi = b;
    // The spread is measured from the middle sample: as a difference of large numbers half is too coarse for it.
    half3 mid = tm_ycc(col[uint2(clamp(b, int2(0), mx))].rgb);
    float sharp = 1.5 + 1.4 * F.out_size.x * F.size.z; // narrower kernel the more output pixels share one sample
    for (int y = -1; y <= 1; y++)
        for (int x = -1; x <= 1; x++)
        {
            int2 q = clamp(b + int2(x, y), int2(0), mx);
            half3 c = tm_ycc(col[uint2(q)].rgb);
            float2 d = float2(b + int2(x, y)) + 0.5 - px;
            half k = half(exp(-dot(d, d) * sharp));
            s += c * k;
            w += k;
            mw = max(mw, k);
            c -= mid;
            m1 += c;
            m2 += c * c;
            float z = dt[uint2(q)];
            if (z > bd)
            {
                bd = z;
                bi = q;
            }
        }
    s /= w;
    m1 /= 9.0h;
    m2 = m2 / 9.0h - m1 * m1;
    m1 += mid;
    float2 mv = mot[uint2(bi)].rg;
    float2 hu = uv + mv;
    half3 o = s;
    if (U.a.x < 0.5 && all(hu > 0) && all(hu < 1))
    {
        // the history through a Catmull-Rom filter in five taps
        float2 P = hu * F.out_size.xy, c0 = floor(P - 0.5) + 0.5, f = P - c0;
        float2 w0 = f * (-0.5 + f * (1.0 - 0.5 * f)), w1 = 1 + f * f * (-2.5 + 1.5 * f), w2 = f * (0.5 + f * (2.0 - 1.5 * f));
        float2 w3 = f * f * (-0.5 + 0.5 * f), w12 = w1 + w2;
        float2 k = F.out_size.zw, p0 = (c0 - 1) * k, p3 = (c0 + 2) * k, p12 = (c0 + w2 / w12) * k;
        half a0 = half(w12.x * w0.y), a1 = half(w0.x * w12.y), a2 = half(w12.x * w12.y), a3 = half(w3.x * w12.y), a4 = half(w12.x * w3.y);
        half3 h = past(float2(p12.x, p0.y)) * a0 + past(float2(p0.x, p12.y)) * a1 + past(p12) * a2 + past(float2(p3.x, p12.y)) * a3 + past(float2(p12.x, p3.y)) * a4;
        h /= a0 + a1 + a2 + a3 + a4;
        half sp = half(length(mv * F.size.xy));
        half3 sd = sqrt(max(m2, half3(0.0h))) * lerp(1.6h, 1.05h, saturate(sp * 0.25h)) + 0.002h;
        half3 dl = h - m1, u = abs(dl / sd);
        h = m1 + dl / max(1.0h, largest(u)); // clip along the line to the mean: keeps hue
        half al = lerp(0.035h, 0.13h, mw) + saturate(sp * 0.02h) * 0.08h;
        al = max(al, react[uint2(bi)].r * 0.6h);
        o = lerp(h, s, al);
    }
    dst.Store(id, half4(ycc_inv(o), 1.0h));
}
