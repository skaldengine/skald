#include "geometry_corner.slang"
#include "geometry_triangle.slang"

struct Push {
    Ref<Frame> f;
    Ref<uint2> visible;
};
PASS(Push);

[[vk::binding(0, 2)]] Texture2D<uint> NUMBERS;
[[vk::binding(1, 2)]] [format("rgba16f")] WTexture2D<float4> COLOR;

[shader("compute")] [numthreads(8, 8, 1)]
void rebuild_surface(uint3 id: SV_DispatchThreadID) {
    Scene f = scene(pc.f);
    if (any(float2(id.xy) >= f.res)) return;
    uint n = NUMBERS.Load(int3(id.xy, 0));
    if (n == 0) return;
    uint2 c = pc.visible[(n - 1) >> 7];
    InstanceView i = instance(f, thing_of(c));
    MeshView m = mesh(f, i.mesh);
    Slab s = slab_drawn(f, m, c);
    uint3 k = slab_tri(m, s, n - 1 & 127);
    Point e[3];
    float3 now[3], old[3];
    for (uint q = 0; q < 3; q++) {
        e[q] = drawn_point(m, s, k[q]);
        corner(f, i, m, s, k[q], e[q].pos, e[q].color, now[q], old[q]);
    }
    Spread o;
    VOut v = surface_at(f, i, m, s, c, k, id.xy, e, now, old, o);
    MaterialView w = material(f, v.ids.y);
    float4 base = image(w.a.base).SampleGrad(S_ANISO, v.uv * w.a.tile, v.dux * w.a.tile, v.duy * w.a.tile);
    COLOR.Store(id.xy, float4(base.rgb * w.a.tint.rgb, tex_level(w.a.base, 256)));
}
