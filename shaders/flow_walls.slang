// Wände des Strömungsgitters: Strahlen laufen durch die Mitten der Zellen, eine Reihe nach der anderen, und merken
// sich, zwischen welchen beiden etwas steht. So hält auch eine Wand, die dünner ist als eine Zelle, und eine offene Tür
// nicht.
#include "flow_types.slang"
#include "rays.slang"

/// Hält das den Rauch auf? Glas schon, ein Schleier nicht
bool dams(Frame* f, uint id) {
    uint flags = f->instances[id].flags;
    return (flags & I_GLASS) == 0 || (flags >> 8 & (G_SOLID | G_PANE)) != 0;
}
bool dams_at(Frame* f, uint id, uint prim, float2 bc) {
    Instance* i = f->instances + id;
    Material* m = f->materials + i->materials[ray_tri(i, f->meshes + i->mesh, prim).w];
    return (m->flags & M_GLASS) != 0 ? m->glass.kind != G_VEIL : solid_at(f, id, prim, bc);
}
/// Nächstes Hindernis ab t, −1 = keines mehr. id: das Ding
float next_wall(Frame* f, float3 o, float3 d, float t, float most, out uint id) {
    id = 0;
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc r;
    r.Origin = o;
    r.Direction = d;
    r.TMin = t;
    r.TMax = most;
    // 8: Festes, das nicht im Wind weht, 128: Durchsichtiges
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 8 | 128, r);
    while (q.Proceed()) {
        if (q.CandidateType() != CANDIDATE_NON_OPAQUE_TRIANGLE) continue;
        if (dams_at(f, q.CandidateInstanceID(), q.CandidatePrimitiveIndex(), q.CandidateTriangleBarycentrics()))
            q.CommitNonOpaqueTriangleHit();
    }
    if (q.CommittedStatus() == COMMITTED_NOTHING) return -1;
    id = q.CommittedInstanceID();
    return q.CommittedRayT();
}
/// Eine Reihe von Zellen ab c, step: zur nächsten. Je Schritt ist ein Viertel der Reihen dran, neue alle
void scan(int3 c, int3 step, uint count, uint bit) {
    FlowGrid g = *pc.g;
    uint* walls = g.walls;
    float3 o = g.lo + (float3(c) + .5) * g.cell, d = float3(step);
    float t = 0, most = (count - 1) * g.cell;
    int at = 0; // Zellen davor sind schon entschieden
    for (uint h = 0; h < count && t < most; h++) {
        uint id;
        float hit = next_wall(pc.f, o, d, t, most, id);
        int k = hit < 0 ? int(count) - 1 : min(int(hit / g.cell), int(count) - 2);
        for (int i = at; i <= k; i++) walls[flow_at(g.n, c + step * i)] &= ~bit;
        at = max(at, k + 1);
        if (hit < 0) break;
        if (dams(pc.f, id)) {
            walls[flow_at(g.n, c + step * at)] |= bit;
            // Was sonst noch in derselben Lücke steht, ändert nichts mehr
            at++;
            t = (k + 1) * g.cell + 1e-4;
        } else
            t = hit + 1e-3;
    }
    for (int i = at; i < int(count); i++) walls[flow_at(g.n, c + step * i)] &= ~bit;
}
[shader("compute")] [numthreads(8, 8, 1)]
void flow_scan(uint3 id: SV_DispatchThreadID) {
    uint3 n = pc.g->n;
    uint2 rows = pc.turn == 0 ? n.yz : pc.turn == 1 ? n.xz : n.xy;
    if (any(id.xy >= rows)) return;
    if (pc.g->fresh == 0 && (id.x + id.y * 2 & 3) != (pc.g->turn & 3)) return;
    if (pc.turn == 0)
        scan(int3(0, id.x, id.y), int3(1, 0, 0), n.x, 1);
    else if (pc.turn == 1)
        scan(int3(id.x, 0, id.y), int3(0, 1, 0), n.y, 2);
    else
        scan(int3(id.x, id.y, 0), int3(0, 0, 1), n.z, 4);
}
/// Aus den drei Wänden jeder Zelle und denen ihrer Nachbarn: Welche ihrer sechs Seiten sind offen?
[shader("compute")] [numthreads(4, 4, 4)]
void flow_doors(uint3 id: SV_DispatchThreadID) {
    uint3 n = pc.g->n;
    if (any(id >= n)) return;
    uint* walls = pc.g->walls;
    uint i = flow_at(n, int3(id));
    uint own = walls[i] & 7, open = 0;
    if ((own & 1) == 0) open |= OPEN_W;
    if ((own & 2) == 0) open |= OPEN_D;
    if ((own & 4) == 0) open |= OPEN_N;
    if (id.x + 1 >= n.x || (walls[i + 1] & 1) == 0) open |= OPEN_E;
    if (id.y + 1 >= n.y || (walls[i + n.x] & 2) == 0) open |= OPEN_U;
    if (id.z + 1 >= n.z || (walls[i + n.x * n.y] & 4) == 0) open |= OPEN_S;
    walls[i] = own | open << 8;
}
