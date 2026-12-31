#define ONE_LIGHT
#include "glass_shade.slang"
#include "glass_notes.slang"

static const int2 BESIDE[4] = { int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };

Note note_of(Frame* f, Row row, uint k) { return pc.s->notes[block_of(f, k, row.first, row.second)]; }
Note note_beside(Frame* f, Row row, uint k) {
    Note o = {};
    float3 n = 0, w = 0;
    float sum = 0;
    for (uint i = 0; i < 4; i++) {
        int2 q = int2(k & 7, k >> 3) + BESIDE[i];
        uint j = q.y * 8 + q.x;
        if (any(q < 0) || any(q > 7) || !has(row.traced, j)) continue;
        Note x = note_of(f, row, j);
        if (sum == 0) o = x;
        n += unpack_n(x.n);
        w += unpack_light(x.w);
        sum += 1;
    }
    o.n = pack_n(normalize(n));
    o.w = pack_light(w / max(sum, 1));
    return o;
}
bool spread(Frame* f, Row row, uint k, out Cast o) {
    o = {};
    float n = 0;
    float3 lo = 1, hi = 0;
    for (uint i = 0; i < 4; i++) {
        int2 q = int2(k & 7, k >> 3) + BESIDE[i];
        uint j = q.y * 8 + q.x;
        if (any(q < 0) || any(q > 7) || !has(row.traced, j)) continue;
        Cast c = CAST[j];
        float3 s = shown(f, c.c);
        lo = min(lo, s);
        hi = max(hi, s);
        o.c += c.c;
        o.glow += c.glow;
        o.blur += c.blur;
        n += 1;
    }
    if (n < 2 || any(hi - lo > .06)) return false;
    o.c /= n;
    o.glow /= n;
    o.blur /= n;
    return true;
}
Cast lit(Frame* f, int2 px, Note y) {
    Cast o = {};
    for (uint i = 0; i < 3; i++) HAZY[i * 64 + SLOT].kind = 0;
    float2 uv = (float2(px) + .5) * f->res_inv, way = f16tof32(uint2(y.way & 0xffff, y.way >> 16));
    float3 d = ray_dir(f, uv);
    Sight r = recorded(f, y, d, T2[pc.s->near].Load(int3(px, 0)).x / dot(d, ahead(f)));
    uint s = seed_of(px, f->number, 12);
    lights(f, px, uv, way, r, o, s);
    o.c = select(isfinite(r.c), max(r.c, 0), float3(0));
    o.blur = f16tof32(y.air & 0xffff);
    return o;
}
void lay(int2 px, Cast o) {
    float3 c = rw_load(pc.s->hdr_out, px).rgb + o.c * o.blur;
    RW[pc.s->hdr_out][px] = float4(select(isfinite(c), max(c, 0), float3(0)), 1);
    if (pc.behind == 0) RW[pc.s->glow_out][px] = o.glow;
}

[shader("compute")] [numthreads(8, 8, 1)]
void shade_mirrors(uint3 g: SV_GroupID, uint k: SV_GroupIndex) {
    Frame* f = pc.f;
    PREV_HDR = pc.s->prev_hdr;
    PREV_DEPTH = pc.s->prev_depth;
    Row row = (&pc.s->mirrors->rows[0])[g.x];
    int2 base = int2(row.tile & 0xffff, row.tile >> 16) * 8;
    bool pack = saves(f, T_GLASS_PACK);
    [loop] for (uint turn = 0; turn < (any(row.lent != 0) ? 2u : 1u); turn++) {
        bool want = has(turn == 0 ? row.traced : row.lent, k);
        LIST[k] = NOBODY;
        if (k == 0) COUNT = 0;
        GroupMemoryBarrierWithGroupSync();
        Cast o;
        if (want && turn == 1 && spread(f, row, k, o)) {
            lay(base + int2(k & 7, k >> 3), o);
            want = false;
        }
        if (want) enlist(k, pack);
        GroupMemoryBarrierWithGroupSync();
        uint i = LIST[k];
        int2 px = base + int2(i & 7, i >> 3);
        SLOT = i;
        if (i != NOBODY) {
            Note y;
            if (turn == 0) y = note_of(f, row, i);
            else y = note_beside(f, row, i);
            CAST[i] = lit(f, px, y);
        }
        GroupMemoryBarrierWithGroupSync();
        if (i != NOBODY) {
            o = CAST[i];
            add_hazy(f, o);
            CAST[i] = o;
            lay(px, o);
        }
        GroupMemoryBarrierWithGroupSync();
    }
}
