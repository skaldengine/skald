#include "brdf.slang"
#include "ground_maps.slang"
#include "lights.slang"
#include "view.slang"

struct Push {
    Ref<Frame> f;
};
PASS(Push);

[[vk::binding(0, 2)]] Texture2D<float> DEPTH;
[[vk::binding(1, 2)]] [format("rgba16f")] WTexture2D<float4> COLOR;

[shader("compute")] [numthreads(8, 8, 1)]
void light_surface(uint3 id: SV_DispatchThreadID) {
    Scene f = scene(pc.f);
    if (any(float2(id.xy) >= f.res)) return;
    float2 uv = (float2(id.xy) + .5) * f.res_inv;
    float3 p = world_of(f, uv, DEPTH.Load(int3(id.xy, 0))), n = float3(0, 1, 0);
    uint seed = seed_of(id.xy, f.number, 1);
    Light l;
    float3 dir, e, sum = 0;
    float dist;
    if (pick_light(f, p, n, seed, l, dir, dist, e, blue2(f, id.xy, 0))) sum = e * step(0, free_way(l, dist));
    float far;
    sum += lamp_face(l, f.cam, ray_dir(f, uv), far);
    sum *= pit_open(f, p.xz, trail(f, p.xz).x) * (water_at(f, p.xz) > p.y ? .5 : 1);
    sum += length(was_at(f, p, uv, .1) - p) * fbm_seen(p, 3, .1);
    COLOR.Store(id.xy, float4(sum, 1));
}
