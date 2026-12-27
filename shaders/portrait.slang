#include "geometry_draw.slang"
#include "portrait_card.slang"
#include "portrait_shade.slang"

struct Card {
    float4 pos: SV_Position;
    [[vk::location(0)]] nointerpolation uint id: IDS;
};
[shader("mesh")] [outputtopology("triangle")] [numthreads(64, 1, 1)]
void ms_portrait(uint3 g: SV_GroupID, uint t: SV_GroupIndex, out OutputVertices<Card, 64> verts,
    out OutputIndices<uint3, 32> tris) {
    uint n = g.y * WIDE + g.x, first = pc.w->l->q[Q_PORTRAIT].n, end = first;
    uint from = n * PORTRAIT_GROUP;
    if ((pc.phase & 1) != 0) {
        from += first;
        end += pc.w->l->q[Q_PORTRAIT + 1].n;
    }
    end = min(end, pc.w->max_portraits);
    uint count = from < end ? min(PORTRAIT_GROUP, end - from) : 0;
    SetMeshOutputCounts(count * 4, count * 2);
    if (t < count * 4) {
        uint k = pc.w->max_clusters + pc.w->max_patches + from + t / 4;
        uint2 v = pc.w->visible[k];
        verts[t].pos = portrait_corner(pc.f, pc.f->instances + thing_of(v), pc.w->portraits + v.y, t);
        verts[t].id = k;
    }
    if (t < count * 2) tris[t] = (t & 1) == 0 ? t * 2 + uint3(0, 1, 2) : t * 2 - 2 + uint3(1, 3, 2);
}

[shader("fragment")]
Marked fs_portrait(Card v) {
    uint2 c = pc.w->visible[v.id];
    bool gone;
    Marked o = portrait_marked(pc.f, pc.f->instances + thing_of(c), pc.w->portraits + c.y, v.id, v.pos, gone);
    if (gone) discard;
    return o;
}

[shader("compute")] [numthreads(8, 8, 1)]
void resolve_portrait(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.size)) return;
    uint n = TU[pc.vis].Load(int3(id.xy, 0));
    if (n == 0) return;
    uint at = (n - 1) >> 7;
    if (at < pc.w->max_clusters + pc.w->max_patches) return;
    Frame* f = pc.f;
    uint2 c = pc.w->visible[at];
    float3 world;
    GOut o = portrait_shade(
        f, f->instances + thing_of(c), pc.w->portraits + c.y, n - 1 & 127, id.xy, pc.w->lit, world);
    float3 al = o.albedo.rgb;
    al = select(al <= .0031308, al * 12.92, 1.055 * pow(max(al, 1e-5), 1 / 2.4) - .055);
    RW[pc.dst[0]][id.xy] = float4(al, o.albedo.a);
    RW[pc.dst[1]][id.xy] = o.normal;
    RW[pc.dst[2]][id.xy] = o.material;
    RW[pc.dst[3]][id.xy] = float4(o.motion.xy, 0, 0);
    RW[pc.dst[4]][id.xy] = 0;
    RW[pc.dst[5]][id.xy] = o.motion.z;
}
