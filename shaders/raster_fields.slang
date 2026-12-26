#define RASTER
#include "geometry_test.slang"
#include "seed_shape.slang"

#ifdef WEB
[[vk::binding(4, 2)]] RWStructuredBuffer<Instance> ROWS;
void put_row(uint at, Instance i) { ROWS[at] = i; }
#else
void put_row(uint at, Instance i) { pc.rows[at] = i; }
#endif

int4 rotation(uint2 r) { return int4(uint4(r.x << 16, r.x, r.y << 16, r.y)) >> 16; }

[shader("compute")] [numthreads(64, 1, 1)]
void cull_seeds(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    Scene e = here();
    uint2 b = pc.blocks[g.x];
    FieldView f = view(pc.fields, b.x);
    uint nr = b.y * 64 + t;
    if (nr >= f.count) return;
    SeedWords seed = f.seeds[nr];
    Kind kind = f.kinds[seed.kind & 0xffff];
    if (kind.mesh == NONE || seed.scale <= 0 || (kind.flags & I_CLEAR) != 0) return;
    MeshView m = mesh(e, kind.mesh);
    if (m.node_count == 0) return;
    Copy s = rooted(seed.pos, seed.scale, rotation(seed.rot), seed.kind & 0xffff, seed.kind >> 16, seed.paint);
    float shrink, d = length(s.pos - e.cam);
    if (!stands(e, f, kind, m.sphere.w, nr, d, s, shrink)) return;
    float4 ball = seed_ball(s, kind, m.sphere, shrink);
    if (!in_frustum(ball.xyz, ball.w)) return;
    uint at = append(Q_ROWS, 1, 1);
    if (at >= pc.most_rows) return;
    float flat_ = kind.sheet == NONE ? 0 : flatness(e, m.sphere.w, s, d, pc.far_px);
    put_row(at, grown(e, f, s, s, kind, shrink, flat_, seed_tint(seed.paint)));
    if (flat_ > 0) {
        uint n = append(Q_PORTRAIT, 1, 1);
        if (n < FAR) put_visible(AT_FAR + n, uint2(pc.first_row + at, kind.sheet));
    }
    if (flat_ >= 1) return;
    uint n = append(Q_NODES, 1, 1);
    if (n < node_room()) put_node(0, n, uint2(pc.first_row + at, 0));
}
