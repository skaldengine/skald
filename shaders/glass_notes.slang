#pragma once
#include "glass_share.slang"
#include "glass_sight.slang"

groupshared Note NOTE[64];
groupshared uint TRACED[2], LENT[2];
groupshared uint BLOCK;
static const uint N_FLAT = 1u << 24;
static const uint SPILLED = 0xffffffff;

uint pack_light(float3 c) {
    c = clamp(c, 0, 65408);
    int e = max(-15 - 1, int(floor(log2(max(c.r, max(c.g, max(c.b, 1e-9))))))) + 1;
    if (round(max(c.r, max(c.g, c.b)) * exp2(9 - e)) > 511) e++;
    uint3 m = uint3(round(c * exp2(9 - e)));
    return m.r | m.g << 9 | m.b << 18 | uint(e + 15) << 27;
}
float3 unpack_light(uint v) {
    return float3(v & 511, v >> 9 & 511, v >> 18 & 511) * exp2(int(v >> 27) - 15 - 9);
}
uint two(float a, float b) { return f32tof16(a) | f32tof16(b) << 16; }
bool has(uint2 bits, uint k) { return (bits[k >> 5] >> (k & 31) & 1) != 0; }
uint block_of(Frame* f, uint k, uint first, uint second) {
    return ((((k & 7) + (k >> 3) + f->number) & 1) == 0 ? first : second) * 32 + (k >> 1);
}

Note noted(Frame* f, Sight r, float3 d, float2 way) {
    Note o = {};
    Later m = r.mirror[1];
    bool flat = dot(r.ask.n, r.ask.n) > .5;
    o.n = pack_n(r.shine.n);
    o.w = pack_light(r.mirror[0].w);
    o.shine = two(r.shine.w.x, r.shine.rough);
    o.way = two(way.x, way.y);
    o.air = f32tof16(HAZE.a) | uint(round(saturate(m.rough) * 255)) << 16 | (flat ? N_FLAT : 0u);
    o.ask_t = dot(r.ask.p - f->cam, d);
    o.ask_n = pack_n(flat ? r.ask.n : float3(0, 1, 0));
    o.ask_w = pack_light(r.ask.w);
    o.ask_all = pack_light(r.ask.all);
    o.deep_w = pack_light(m.w);
    o.deep_t = dot(m.o - f->cam, d);
    o.deep_n = pack_n(lum(m.w) > 0 ? normalize(m.d - d) : float3(0, 1, 0));
    return o;
}
Sight recorded(Frame* f, Note o, float3 d, float t) {
    Sight r = {};
    float2 shine = f16tof32(uint2(o.shine & 0xffff, o.shine >> 16));
    float3 n = unpack_n(o.n), on = f->cam + d * (t - (2e-4 + t * 1e-5));
    Shine y = { on, n, -d, float3(shine.x), shine.y, .06 };
    Later front = { on, reflect(d, n), unpack_light(o.w), shine.y, false };
    Later deep = { f->cam + d * o.deep_t, reflect(d, unpack_n(o.deep_n)), unpack_light(o.deep_w),
        float(o.air >> 16 & 255) / 255, false };
    r.any = true;
    r.shine = y;
    r.mirror[0] = front;
    r.mirror[1] = deep;
    r.ask.p = f->cam + d * o.ask_t;
    r.ask.n = (o.air & N_FLAT) != 0 ? unpack_n(o.ask_n) : float3(0);
    r.ask.w = unpack_light(o.ask_w);
    r.ask.d = d;
    r.ask.all = unpack_light(o.ask_all);
    r.ask.sum = lum(r.ask.all);
    return r;
}
void reserve(Frame* f, uint2 tile) {
    uint2 traced = uint2(TRACED[0], TRACED[1]), lent = uint2(LENT[0], LENT[1]);
    uint odd = (tile.x * 8 + tile.y * 8 + f->number) & 1;
    uint2 rows = uint2(0x55aa55aa, 0x55aa55aa);
    uint2 late = odd == 0 ? rows : ~rows;
    BLOCK = SPILLED;
    if (all(traced == 0)) return;
    uint n = any((traced & late) != 0) ? 2 : 1, at, row;
    InterlockedAdd(pc.s->mirrors->args[3], n, at);
    if (at + n > pc.s->blocks) {
        put(pc.s->tiles, tile);
        return;
    }
    BLOCK = at;
    InterlockedAdd(pc.s->mirrors->args[0], 1, row);
    Row r = { tile.x | tile.y << 16, at, at + n - 1, traced, lent };
    (&pc.s->mirrors->rows[0])[row] = r;
}
