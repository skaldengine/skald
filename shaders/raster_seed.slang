#pragma once
#include "seed_shape.slang"

int4 rotation(uint2 r) { return int4(uint4(r.x << 16, r.x, r.y << 16, r.y)) >> 16; }

bool planted(Scene e, FieldView f, uint nr, out Copy s, out Kind kind, out float shrink) {
    s = {};
    kind = {};
    shrink = 0;
    if (nr >= f.count) return false;
    SeedWords seed = f.seeds[nr];
    kind = f.kinds[seed.kind & 0xffff];
    if (kind.mesh == NONE || seed.scale <= 0 || (kind.flags & I_CLEAR) != 0) return false;
    MeshView m = mesh(e, kind.mesh);
    if (m.node_count == 0) return false;
    s = rooted(seed.pos, seed.scale, rotation(seed.rot), seed.kind & 0xffff, seed.kind >> 16, seed.paint);
    return stands(e, f, kind, m.sphere.w, nr, length(s.pos - e.cam), s, shrink);
}
