#define RASTER
#include "cloud_dark.slang"
#include "cloud_march.slang"
#include "raster_dome.slang"

struct Push {
    Ref<Frame> f;
    uint2 at;
    float2 turned;
    float2 before;
    float keep;
    uint steps;
    uint old;
    uint made;
    uint dark;
};
PASS(Push);

#ifdef WEB
[[vk::binding(0, 2)]] Texture2D<float4> OLD;
[[vk::binding(1, 2)]] [format("rgba16f")] WTexture2D<float4> MADE;
[[vk::binding(2, 2)]] [format("rgba16f")] WTexture2D<float4> DARK;
float4 old_at(float2 uv) { return OLD.SampleLevel(S_LINEAR, uv, 0); }
void make(uint2 px, float4 c) { MADE.Store(px, c); }
void darken(uint2 px, float4 c) { DARK.Store(px, c); }
#else
float4 old_at(float2 uv) { return T2[pc.old].SampleLevel(S_LINEAR, uv, 0); }
void make(uint2 px, float4 c) { RW[pc.made][px] = c; }
void darken(uint2 px, float4 c) { RW[pc.dark][px] = c; }
#endif

[shader("compute")] [numthreads(8, 8, 1)]
void dome_part(uint3 id: SV_DispatchThreadID) {
    Scene f = scene(pc.f);
    uint2 px = pc.at + id.xy;
    float3 made = dome_dir(f, (float2(px) + .5) / DOME), d = dome_turned(f, made, pc.turned);
    Seen s = { float3(0), 1, 0 };
    float j = pc.keep > 0 ? blue2(f, px, 21).x : .5;
    if (d.y > -.02 || dome_whole(f)) s = look_up(f, d, 1e6, j, int(pc.steps));
    float3 behind = (air(f).on & AIR_SKY) != 0 ? sky_air(f, d) : f.sky_horizon;
    float3 c = lerp(s.l, behind * f.sky_intensity * (1 - s.t), 1 - exp(-s.far / 38000));
    float4 v = float4(select(c >= 0, min(c, F16_MOST), float3(0)), s.t >= 0 ? saturate(s.t) : 1);
    if (pc.keep > 0) v = lerp(v, old_at(dome_uv(f, dome_turned(f, made, pc.before))), pc.keep);
    make(px, v);
}

[shader("compute")] [numthreads(8, 8, 1)]
void dark_part(uint3 id: SV_DispatchThreadID) {
    Scene f = scene(pc.f);
    uint2 px = pc.at + id.xy;
    darken(px, cloud_dark(f, dark_place(f, px)));
}
