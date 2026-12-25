// Glow around bright things, second half: back up through the halved pictures. And the eye that adapts to the brightness of the picture.
#include "written.slang"
[[vk::image_format("r11f_g11f_b10f")]] WRITTEN(2) WTexture2D<half4> dst;
#include "common.slang"

struct SizeU
{
    float4 a; // bloom: written w,h, 1/w,1/h; expo: blend, held at 1, -, -
};
BUFFER(0) ConstantBuffer<SizeU> U AT_B(0);
TEXTURE(0) Texture2D<half4> src AT_T(0); // the coarser step
TEXTURE(1) Texture2D<half4> hi AT_T(1); // the finer step
static const float2 RING[8] = {{-1, 0}, {1, 0}, {0, -1}, {0, 1}, {-0.5, -0.5}, {0.5, -0.5}, {-0.5, 0.5}, {0.5, 0.5}};

[numthreads(8, 8, 1)]
[shader("compute")]
void bloom_up_cs(uint2 id: SV_DispatchThreadID)
{
    if (any(float2(id) >= U.a.xy))
        return;
    float2 uv = (float2(id) + 0.5) * U.a.zw;
    uint sw, sh;
    src.GetDimensions(sw, sh);
    float2 t = 1.0 / float2(sw, sh);
    half3 c = 0;
    for (int i = 0; i < 8; i++)
        c += src.SampleLevel(s_lin, uv + RING[i] * t, 0).rgb * (i < 4 ? 1.0h : 2.0h);
    dst.Store(id, half4(hi[id].rgb + c / 12.0h * 0.85h, 1));
}

// ---- eye adaptation ----
TEXTURE(0) Texture2D<float4> col AT_T(0);
BUFFER(1) RWStructuredBuffer<float4> E AT_U(1); // exposure, average, wanted exposure, -

// A 24 x 16 tap log average, centre weighted. Outdoors stays at 1; rooms open up, snow closes down. Settles in under 0.5 s.
[numthreads(8, 8, 1)]
[shader("compute")]
void expo_cs(uint2 id: SV_DispatchThreadID)
{
    if (any(id > 0))
        return;
    float s = 0, w = 0;
    for (int y = 0; y < 16; y++)
        for (int x = 0; x < 24; x++)
        {
            float2 uv = (float2(x, y) + 0.5) / float2(24, 16);
            float2 q = uv - 0.5;
            float k = exp(-dot(q, q) * 3.0);
            float l = luma(col.SampleLevel(s_lin, uv, 0).rgb);
            s += log2(clamp(l, 0.01, 6.0)) * k;
            w += k;
        }
    float avg = exp2(s / w);
    if (!(avg > 0))
        avg = 0.6;
    float low = pow(0.34 / avg, 0.62), high = pow(1.05 / avg, 0.60);
    float want = avg < 0.34 ? min(low, 1.75) : avg > 1.05 ? max(high, 0.72) : 1.0;
    if (U.a.y > 0)
        want = 1;
    else if (U.a.z > 0)
        want = U.a.z;
    float e = E[0].x;
    if (!(e > 0.1 && e < 10))
        e = 1;
    E[0] = float4(lerp(e, want, U.a.x), avg, want, 0);
}
