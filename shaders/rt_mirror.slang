#define WITH_CLEAR
#define FAR_MIRROR
#include "rt_parts.slang"

static const float SMOOTH = .15;

float reach_at(Frame* f, uint2 px) {
    uint n = TU[pc.vis].Load(int3(px, 0));
    uint at = (n - 1) >> 7;
    if (n == 0 || at >= pc.clusters) return 0;
    uint2 c = pc.visible[at];
    Instance* i = f->instances + thing_of(c);
    if ((i->flags & I_LAND) != 0) return 0;
    Material* m = f->materials + i->materials[slab(f, f->meshes + i->mesh, c.y).c.counts >> 16];
    return (m->flags & (M_GLASS | M_GROOM)) != 0 ? 0 : m->glass.thick;
}
float3 bulbs(Frame* f, Lit s, uint2 px, inout uint r) {
    LampSurf c = face_of(s.p, s.n, s.v, T2[pc.albedo].Load(int3(px, 0)).rgb, s.mt);
    c.mirrors = true;
    uint channels = channels_at(f, pc.vis, pc.visible, int2(px));
    Draw lots = Draw(cell_at(f, s.p), 12, rnd(r));
    float3 sum = 0;
    uint id;
    float w;
    while (lots.next(f->lamps, id, w)) {
        Light l = f->lights[id];
        if ((l.flags & channels & 255) == 0) continue;
        Ray2Lamp y = to_lamp(l, s.p, l.kind <= L_SPOT ? 0 : .5);
        float3 diff, spec;
        lamp_on(c, l, y, diff, spec);
        if (lum(spec) * f->exposure < 1e-3) continue;
        if ((l.flags & LF_BARE) == 0 && shadowed(f, s.o, y.dir, .0005, y.free, 1)) continue;
        sum += spec * w * through(f, s.o, y.dir, y.free);
    }
    return limit(sum, f, 60);
}
[shader("compute")] [numthreads(8, 8, 1)]
void lighting_mirror(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    if (any(float2(id.xy) >= f->res)) return;
    float4 mt = T2[pc.material].Load(int3(id.xy, 0));
    if (mt.x >= SMOOTH || is_kind(mt.w, K_HAIR)) return;
    float reach = reach_at(f, id.xy);
    Lit s;
    if (reach <= 0 || !lit_at(f, id.xy, s)) return;
    PREV_HDR = pc.prev_hdr;
    PREV_DEPTH = pc.prev_depth;
    BEFORE = s.dist;
    spare(view(f));
    uint r = seed_of(id.xy, f->number, 31);
    float3 c = mirror_ray(f, s, id.xy, 0, reach, r);
    if (f->lamps->count > 0) c += bulbs(f, s, id.xy, r);
    RW[pc.out_spec][id.xy] = float4(min(select(isfinite(c), c, float3(0)), F16_MOST), 0);
}
