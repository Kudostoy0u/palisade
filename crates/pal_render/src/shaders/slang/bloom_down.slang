// Glow around bright things, first half: the picture halved again and again. The way back up is in bloom.slang.
#include "written.slang"
[[vk::image_format("r11f_g11f_b10f")]] WRITTEN(1) WTexture2D<half4> dst;
#include "common.slang"

struct SizeU
{
    float4 a; // written w,h, 1/w,1/h
};
struct FirstU
{
    uint first; // the step that reads the picture itself: keeps only what is bright
};
BUFFER(0) ConstantBuffer<SizeU> U AT_B(0);
BUFFER(1) ConstantBuffer<FirstU> U1 AT_B(1);
TEXTURE(0) Texture2D<half4> src AT_T(0);

half largest(half3 c) { return max(max(c.r, c.g), c.b); }

[numthreads(8, 8, 1)]
[shader("compute")]
void bloom_down_cs(uint2 id: SV_DispatchThreadID)
{
    if (any(float2(id) >= U.a.xy))
        return;
    float2 uv = (float2(id) + 0.5) * U.a.zw;
    uint sw, sh;
    src.GetDimensions(sw, sh);
    float2 t = 1.0 / float2(sw, sh);
    bool first = U1.first != 0;
    float k = first ? 1.5 : 1.0;
    half3 c = src.SampleLevel(s_lin, uv, 0).rgb * 4.0h;
    half3 q[4];
    q[0] = src.SampleLevel(s_lin, uv + t * float2(-k, -k), 0).rgb;
    q[1] = src.SampleLevel(s_lin, uv + t * float2(k, -k), 0).rgb;
    q[2] = src.SampleLevel(s_lin, uv + t * float2(-k, k), 0).rgb;
    q[3] = src.SampleLevel(s_lin, uv + t * float2(k, k), 0).rgb;
    if (first)
    {
        half3 s = 0;
        half w = 0;
        c *= 0.25h;
        for (int i = 0; i < 4; i++)
        {
            half k2 = 1.0h / (1.0h + largest(q[i]));
            s += q[i] * k2;
            w += k2;
        }
        half k0 = 1.0h / (1.0h + largest(c));
        s += c * k0;
        w += k0;
        s /= w;
        half b = largest(s);
        half kn = max(b - 1.25h, 0.0h);
        s *= kn / max(b, 1e-3h);
        dst.Store(id, half4(min(s, half3(24.0h)), 1));
        return;
    }
    c += (q[0] + q[1] + q[2] + q[3]);
    dst.Store(id, half4(c / 8.0h, 1));
}
