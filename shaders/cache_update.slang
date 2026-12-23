// Zellen des Lichtspeichers beleuchten: je Zelle ein Strahl zur Sonne, einer zu einer Lampe, einer in die Umgebung.
#include "cache_light.slang"

struct Push {
    Frame* f;
};
[[vk::push_constant]] Push pc;

[shader("compute")] [numthreads(64, 1, 1)]
void cache_update(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    Indirect* g = f->indirect;
    if (id.x >= min(g->now->list, CACHE_LIT)) return;
    uint k = g->list[id.x];
    Spot3 c = g->cells[k];
    uint level = c.at.y >> 28;
    float size = cache_size(level);
    int3 i = int3(uint3(c.at.x & 0xfffff, c.at.x >> 20 | (c.at.y & 0xff) << 12, c.at.y >> 8 & 0xfffff)) - 524288;
    float3 in_ = float3(uint3(c.in_, c.in_ >> 10, c.in_ >> 20) & 1023) / 1023;
    float3 n = unpack_n(c.normal), p = (float3(i) + in_) * size + f->origin;
    float lift = .004 + size * .004;
    uint s = seed_of(uint2(k, 3), f->number, 10);
    float fresh;
    float3 e = direct_at(f, p, n, lift, 255, s, fresh);
    Hit h;
    e += limit(bounce_from(f, p + n * lift, cosine_dir(n, float2(rnd(s), rnd(s))), s, h), f, 30);
    if (any(!isfinite(e))) return;
    float4 old = cache_light(g, k);
    float a = max(1 / (old.a + 1), lerp(.06, .5, max(fresh, g->fresh)));
    g->cells[k].light = cache_pack(lerp(old.rgb, e, a), min(old.a + 1, 64));
}
