// Decals: a box around each, painted into albedo and roughness of the G-buffer that the same pass has just written.
#include "common.slang"

struct DecU
{
    float4 r0, r1, r2; // world -> box, rows
    float4 color;
    float4 misc;       // atlas cell, -, -, -
};
BUFFER(1) StructuredBuffer<DecU> decals AT_T(1);
TEXTURE(0) Texture2D<half4> atlas AT_T(0);

struct DV
{
    float4 pos : SV_Position;
    nointerpolation uint id : DECAL;
};
struct DO
{
    [[vk::location(1)]] Out4 alb : SV_Target1;
    [[vk::location(2)]] Out4 nrm : SV_Target2;
};

[shader("vertex")]
DV decal_vs(uint vid: SV_VulkanVertexID, uint iid: SV_VulkanInstanceID)
{
    DecU d = decals[iid];
    float3 q = box_corner(vid) - 0.5;
    float3 t = float3(d.r0.w, d.r1.w, d.r2.w);
    float3 e = (q - t) / float3(dot(d.r0.xyz, d.r0.xyz), dot(d.r1.xyz, d.r1.xyz), dot(d.r2.xyz, d.r2.xyz));
    float3 wp = d.r0.xyz * e.x + d.r1.xyz * e.y + d.r2.xyz * e.z;
    DV o;
    o.pos = F.vp * float4(wp, 1);
    o.id = iid;
    return o;
}

[shader("fragment")]
DO decal_fs(DV i)
{
    half4 alb = half4(t_alb.SubpassLoad()), nrm = half4(t_nrm.SubpassLoad()), misc = half4(t_misc.SubpassLoad());
    float depth = t_depth.SubpassLoad().x;
    DO o;
    o.alb = Out4(alb);
    o.nrm = Out4(nrm);
    if (depth <= 0 || misc.z > 0.5h) // nothing there, or something that moves
        return o;
    DecU d = decals[i.id];
    float3 wp = F.cam.xyz + px_ray(i.pos.xy) * (F.sun.w / depth);
    float4 q = float4(wp, 1);
    float3 l = float3(dot(d.r0, q), dot(d.r1, q), dot(d.r2, q));
    if (any(abs(l) > 0.5))
        return o;
    uint cell = uint(d.misc.x);
    float2 uv = (float2(cell % 8, cell / 8) + clamp(float2(l.x, -l.y) + 0.5, 0.01, 0.99)) / 8;
    half4 c = atlas.SampleLevel(s_lin, uv, 0);
    half a = c.a * half(d.color.a) * half(1 - smoothstep(0.3, 0.5, abs(l.z)));
    o.alb.rgb = Out4(half4(lerp(alb.rgb, c.rgb * half3(d.color.rgb), half3(a)), 0)).rgb;
    o.nrm.z = lerp(nrm.z, 0.9h, a * 0.6h);
    return o;
}
