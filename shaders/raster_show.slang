#include "raster_surface.slang"
#include "view.slang"

struct Push {
    Ref<Frame> f;
    Ref<uint2> visible;
    uint numbers;
    uint color;
    uint motion;
};
PASS(Push);

#ifdef WEB
[[vk::binding(0, 2)]] StructuredBuffer<uint2> VISIBLE;
[[vk::binding(1, 2)]] Texture2D<uint> NUMBERS;
[[vk::binding(2, 2)]] [format("rgba16f")] WTexture2D<float4> COLOR;
[[vk::binding(3, 2)]] [format("rgba16f")] WTexture2D<float4> MOTION;
uint number_at(int2 px) { return NUMBERS.Load(int3(px, 0)); }
uint2 visible_at(uint at) { return VISIBLE[at]; }
void show(int2 px, float3 color, float2 motion) {
    COLOR.Store(px, float4(color, 1));
    MOTION.Store(px, float4(motion, 0, 0));
}
#else
uint number_at(int2 px) { return TU[pc.numbers].Load(int3(px, 0)); }
uint2 visible_at(uint at) { return pc.visible[at]; }
void show(int2 px, float3 color, float2 motion) {
    RW[pc.color][px] = float4(color, 1);
    RW[pc.motion][px] = float4(motion, 0, 0);
}
#endif

[shader("compute")] [numthreads(8, 8, 1)]
void show_plain(uint3 id: SV_DispatchThreadID) {
    Scene f = scene(pc.f);
    int2 px = int2(id.xy);
    if (any(float2(px) >= f.res)) return;
    uint n = number_at(px);
    float2 uv = (float2(px) + .5) * f.res_inv;
    if (n == 0) {
        float3 d = ray_dir(f, uv), sky = lerp(f.sky_horizon, f.sky_zenith, saturate(d.y));
        show(px, sky * f.sky_intensity * f.sky_look, motion_of(f, uv, mul(f.vp_prev, float4(d, 0))));
        return;
    }
    uint2 seen = visible_at((n - 1) >> 7);
    InstanceView i = instance(f, thing_of(seen));
    Spread s;
    VOut v = surface_seen(f, seen, (n - 1) & 127, id.xy, s);
    bool land = (i.flags & I_LAND) != 0;
    MaterialView m = material(f, land ? 0 : v.ids.y);
    float3 base = land ? float3(.22, .26, .15) : m.mean;
    if (!land && (m.flags & M_UV_A) != 0) {
        float tile = m.a.tile;
        base = image(m.a.base).SampleGrad(S_ANISO, v.uv * tile, v.dux * tile, v.duy * tile).rgb * m.a.tint.rgb;
    }
    base *= lerp(float3(1), i.tint.rgb, i.tint.a);
    float3 light = f.ambient + f.sun_color * saturate(dot(normalize(v.normal), f.sun_dir)) / PI;
    float3 glow = land ? float3(0) : m.emissive * i.glow;
    show(px, base * light + glow, motion_of(f, uv, mul(f.vp_prev, float4(v.world + v.shift, 1))));
}
