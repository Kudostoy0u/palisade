// Deferred resolve inside the G-buffer pass, and the point lights.
#include "common.slang"

TEXTURE(2) Texture2D<half4> noise AT_T(2);
TEXTURE(3) DepthTexture2DArray sm AT_T(3);
TEXTURE(8) DepthTexture2D top AT_T(8);
TEXTURE(9) Texture2D<half4> cloudA AT_T(9);
TEXTURE(10) Texture2D<half4> cloudB AT_T(10);

struct LO
{
    [[vk::location(0)]] Out4 hdr : SV_Target0;
    [[vk::location(4)]] Out2 mot : SV_Target4;
};

[shader("vertex")]
Quad fs_vs(uint v: SV_VulkanVertexID)
{
    return screen(v);
}

float2 oct_hemi(float3 d)
{
    d /= (abs(d.x) + abs(d.y) + abs(d.z));
    return float2(d.x + d.z, d.x - d.z) * 0.5 + 0.5;
}

// People only. `look` (misc.w) says what the surface is made of: 0.05..0.6 cloth with that much fuzz, 0.8 hair, 1.0 eye, 0 anything else.
float3 person(Surf s, float3 v, float sh, float look)
{
    float ndv = saturate(dot(s.n, v)), ndl = dot(s.n, F.sun.xyz);
    float3 sun = F.sun_col.xyz * sh, sky = F.amb_sky.xyz * s.ao;
    if (s.cls == 2)
    {
        // light bleeds red through the edge of a shadow
        float e = sh * (1 - sh) * 4;
        float3 c = s.alb * F.sun_col.xyz * float3(0.20, 0.045, 0.02) * e * saturate(ndl + 0.3);
        float nh = saturate(dot(s.n, normalize(v + F.sun.xyz)));
        return c + sun * (pow(nh, 34.0) * 0.050 + pow(nh, 9.0) * 0.022) * saturate(ndl * 2);
    }
    if (look > 0.9)
    {
        // a catch light even in shade: eyes must read
        float3 h = normalize(v + normalize(F.sun.xyz + float3(0, 0.35, 0) + v * 0.6));
        return (F.sun_col.xyz * lerp(0.35, 1.0, sh)) * pow(saturate(dot(s.n, h)), 240.0) * 1.6 + sky * pow(1 - ndv, 4.0) * 0.5;
    }
    if (look > 0.7)
    {
        float3 up = abs(s.n.y) > 0.97 ? float3(0, 0, 1) : float3(0, 1, 0);
        float3 t = normalize(up - s.n * dot(s.n, up));
        float j = luma(s.alb) * 0.35 - 0.06;
        float3 h = normalize(v + F.sun.xyz);
        float a = dot(normalize(t + s.n * (j + 0.10)), h), b = dot(normalize(t + s.n * (j - 0.16)), h);
        float k = saturate(ndl * 0.8 + 0.3);
        float3 strands = pow(sqrt(saturate(1 - a * a)), 90.0) * 0.16 + sqrt(s.alb) * pow(sqrt(saturate(1 - b * b)), 24.0) * 0.16;
        return sun * k * strands + sky * sqrt(s.alb) * pow(1 - ndv, 3.0) * 0.20;
    }
    if (look > 0.03)
    {
        // fibres standing up at the silhouette
        float f = pow(1 - ndv, 2.6) * look;
        return (sun * saturate(ndl * 0.6 + 0.4) * 0.34 + sky * 0.42) * f * lerp(s.alb, sqrt(s.alb), 0.6);
    }
    return 0;
}

// Colour of the sky dome with sun disc, clouds and squall, seen in direction `d`.
float3 sky_colour(float3 d)
{
    float3 c = sky_grad(d);
    float s = dot(d, F.sun.xyz);
    float2 cu = oct_hemi(normalize(float3(d.x, max(d.y, 0.0), d.z)));
    half4 cl = lerp(cloudA.Sample(s_lin, cu), cloudB.Sample(s_lin, cu), half4(half(F.misc.x)));
    float hz = smoothstep(0.0, 0.05, d.y);
    c += F.disc.xyz * (smoothstep(0.99955, 0.99985, s) * 14.0 + pow(saturate(s), 900.0) * 2.2) * float(cl.a);
    c = c * lerp(1.0, float(cl.a), hz) + float3(cl.rgb) * hz;
    if (F.fog.w > 0)
    {
        float cl2 = float(noise.Sample(s_rep, d.xz / (abs(d.y) + 0.25) * 0.12 + F.cam.w * 0.006).r);
        c = lerp(c, SQUALL_FOG * F.near.z * (0.70 + 1.1 * cl2), F.fog.w * 0.93);
    }
    return c;
}

// Class mask for the look check: red = what it is, green = sunlit, blue = facing up.
half4 class_mask(Surf s, half dyn, float vz, float sh, float ndl)
{
    if (F.fog.z > 1.5)
        return half4(1, 1, 1, 0);
    bool leaf = s.cls == 1;
    bool rock = dyn > 0.1h && dyn < 0.4h && s.n.y < 0.72;
    float id = leaf ? (dyn > 0.5h ? 0.8 : 0.4) : dyn > 0.9h ? 1.0 : rock ? 0.5 : dyn > 0.1h && dyn < 0.4h ? 0.6 : 0.2;
    if (vz > 150)
        id = 0.1;
    return half4(half(id), half(sh * (leaf ? saturate(ndl * 2) : ndl)), half(s.n.y * 0.5 + 0.5), 0);
}

[shader("fragment")]
LO light_fs(float4 pos: SV_Position)
{
    half4 hdr = half4(t_hdr.SubpassLoad()), alb = half4(t_alb.SubpassLoad()), nrm = half4(t_nrm.SubpassLoad()), misc = half4(t_misc.SubpassLoad());
    float depth = t_depth.SubpassLoad().x;
    LO o;
    o.mot = Out2(t_mot.SubpassLoad().xy);
    float3 ray = px_ray(pos.xy);
    if (depth <= 0 && F.fog.z != 0)
    {
        o.hdr = 0;
        return o;
    }
    if (depth <= 0)
    {
        float3 d = normalize(ray);
        float4 pc = F.prev_vp * float4(F.prev_cam.xyz + d * 1000.0, 1);
        o.hdr = Out4(half4(half3(sky_colour(d)), 0));
        o.mot = Out2(motion(pos.xy, pc.xyw));
        return o;
    }
    float vz = F.sun.w / depth;
    float3 wp = F.cam.xyz + ray * vz;
    float3 v = -normalize(ray);
    Surf s;
    s.alb = float3(alb.rgb);
    s.n = float3(oct_dec(nrm.xy));
    s.rough = clamp(float(nrm.z), 0.08, 1.0);
    s.metal = misc.x;
    s.spec = misc.y;
    s.ao = alb.a;
    s.cls = uint(nrm.w * 3.0h + 0.5h);
    float nz = ign(pos.xy, F.jit.w);
    float ndl = saturate(dot(s.n, F.sun.xyz));
    bool back = s.cls == 3 && ndl <= 0; // cloth from behind: is its other side in the sun?
    float sh = (s.cls == 0 && ndl <= 0) ? 0 : shadow_at(sm, wp, back ? -s.n : s.n, back ? saturate(-dot(s.n, F.sun.xyz)) : ndl, nz, int(F.misc.w));
    if (s.cls == 3)
        s.cls = 0; // from here on cloth is like everything else; 3 means bare ground in shade_fill
    sh *= cloud_shadow(noise, wp);
    if (wp.y < 0)
    {
        // light through moving water
        float ca = noise.Sample(s_rep, wp.xz * 0.11 + F.cam.w * 0.02).g * noise.Sample(s_rep, wp.xz * 0.083 - F.cam.w * 0.017).g;
        sh *= 0.75 + 2.2 * ca * saturate(-wp.y * 2);
    }
    if (s.cls == 0 && misc.z < 0.4h)
        s.cls = misc.z > 0.1h ? 3 : misc.w > 0.5h ? 4 : 0; // the ground, and meshes with a colour of their own (rock, tar, setts): see shade_fill
    Lit l = shade(s, v, sh, sky_vis(top, wp, s.n, nz, s.cls == 1));
    float3 c = l.c + float3(hdr.rgb);
    if (back)
        c += through_cloth(s, wp, sh);
    if (F.fog.z > 0.5)
    {
        o.hdr = Out4(class_mask(s, misc.z, vz, sh, ndl));
        return o;
    }
    // characters: a soft sky rim plus a small lift that grows with distance, so a figure separates from the ground at 60 m
    if (misc.z > 0.9h && s.cls != 1)
    {
        c += person(s, v, sh, float(misc.w));
        float nv = saturate(dot(s.n, v));
        float far = smoothstep(8.0, 60.0, vz);
        float rim = pow(1 - nv, 3.2) * (0.35 + 0.65 * saturate(s.n.y * 0.6 + 0.55));
        float3 edge = (F.amb_sky.xyz * 0.42 + F.sun_col.xyz * 0.10 * sh) * rim * lerp(0.30, 1.0, s.ao) * (0.35 + 0.65 * sqrt(s.alb));
        c = c * (1.07 + 0.16 * far) + edge;
    }
    // far land keeps its hue: what the haze takes in contrast is given back as colour
    float4 ae = aerial(wp);
    float3 lit = max(lerp(float3(luma(c)), c, 1 + 1.1 * (1 - ae.w) * (1 - F.fog.w)), 0.0) * ae.w + ae.xyz;
    o.hdr = Out4(half4(half3(lit), half(saturate(l.amb * luma(l.c) * ae.w / max(luma(lit), 1e-4)))));
    return o;
}

// ---- point lights: a box around each ----
struct PL
{
    float4 p; // centre, radius in metres
    float4 c;
};
BUFFER(1) StructuredBuffer<PL> lights AT_T(1);

struct PV
{
    float4 pos : SV_Position;
    nointerpolation uint id : LIGHT;
};
struct PO
{
    Out4 hdr : SV_Target0;
};

[shader("vertex")]
PV plight_vs(uint vid: SV_VulkanVertexID, uint iid: SV_VulkanInstanceID)
{
    float3 q = box_corner(vid) * 2 - 1;
    PV o;
    o.pos = F.vp * float4(lights[iid].p.xyz + q * lights[iid].p.w, 1);
    o.id = iid;
    return o;
}

[shader("fragment")]
PO plight_fs(PV i)
{
    half4 alb = half4(t_alb.SubpassLoad()), nrm = half4(t_nrm.SubpassLoad()), misc = half4(t_misc.SubpassLoad());
    float depth = t_depth.SubpassLoad().x;
    PO o;
    o.hdr = Out4(t_hdr.SubpassLoad());
    if (depth <= 0)
        return o;
    float3 ray = px_ray(i.pos.xy);
    float3 wp = F.cam.xyz + ray * (F.sun.w / depth);
    PL l = lights[i.id];
    float3 d = l.p.xyz - wp;
    float r2 = dot(d, d), R = l.p.w;
    if (r2 > R * R)
        return o;
    d /= max(sqrt(r2), 1e-3);
    float3 n = float3(oct_dec(nrm.xy));
    float at = sq(saturate(1 - sq(r2 / (R * R)))) / (r2 + 0.35);
    float nl = dot(n, d);
    float w = saturate(nl * 0.8 + 0.2);
    float3 v = -normalize(ray);
    float rough = clamp(float(nrm.z), 0.15, 1.0);
    float3 sp = ggx(n, v, d, rough) * saturate(nl) * lerp(float3(0.04), float3(alb.rgb), float(misc.x));
    o.hdr.rgb += Out4(half4(half3((float3(alb.rgb) * (1 - 0.7 * misc.x) * w + min(sp, 4.0)) * l.c.rgb * at), 0)).rgb;
    return o;
}
