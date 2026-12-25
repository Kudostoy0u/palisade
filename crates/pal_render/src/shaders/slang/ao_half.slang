// Half-size copy of the depth for the ambient occlusion (`ao2_cs`): view depth in metres, 0 = sky.
#include "written.slang"
[[vk::image_format("r32f")]] WRITTEN(1) WTexture2D<float> dst;
#include "common.slang"

TEXTURE(0) Texture2D<float> dt AT_T(0); // depth of the scene

[numthreads(8, 8, 1)]
[shader("compute")]
void ao_half_cs(uint2 id: SV_DispatchThreadID)
{
    if (any(float2(id) >= floor(F.size.xy * 0.5)))
        return;
    float d = dt[id * 2];
    dst.Store(id, d > 0 ? F.sun.w / d : 0);
}
