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
    make(id.xy, sky_full(scene(pc.f), float3(sin(t) * cos(a), cos(t), sin(t) * sin(a)), false));
}
