#define RASTER
#include "raster_dome.slang"
#include "sky.slang"

struct Push {
    Ref<Frame> f;
    uint2 size;
    uint made;
};
PASS(Push);

#ifdef WEB
[[vk::binding(0, 2)]] [format("rgba16f")] WTexture2D<float4> MADE;
void make(uint2 px, float3 c) { MADE.Store(px, float4(c, 1)); }
#else
void make(uint2 px, float3 c) { RW[pc.made][px] = float4(c, 1); }
#endif

[shader("compute")] [numthreads(8, 8, 1)]
void sky_plain(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.size)) return;
    float2 uv = (float2(id.xy) + .5) / float2(pc.size);
    float a = (uv.x - .5) * 2 * PI, t = uv.y * PI;
    Scene f = scene(pc.f);
    float3 d = float3(sin(t) * cos(a), cos(t), sin(t) * sin(a));
    float3 c = (air(f).on & AIR_SKY) != 0 ? sky_air(f, d) * f.sky_intensity : sky_full(f, d, false);
    if ((air(f).on & AIR_CLOUDS) != 0) {
        float4 s = dome_at(f, d);
        c = c * s.a + s.rgb;
    }
    make(id.xy, c);
}
