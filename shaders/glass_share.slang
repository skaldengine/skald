#pragma once
#include "glass_types.slang"
#include "math.slang"

struct Cast {
    float3 c;
    float blur;
    float3 keep;
    uint kind;
    float4 glow;
    float2 off;
    float2 way;
    float mask;
};
static const uint BENT = 1u << 31;
static const uint NOBODY = 64;
static const uint MANY = 2048;

groupshared Cast CAST[64];
groupshared float NEAR[64];
groupshared uint LIST[64];
groupshared uint COUNT;

bool halved(Frame* f, uint tiles) {
    return saves(f, T_GLASS_HALF) && (tiles >= MANY || !saves(f, T_GLASS_FEW));
}
void enlist(uint k, bool pack) {
    uint at = k;
    if (pack) InterlockedAdd(COUNT, 1, at);
    LIST[at] = k;
}
float3 shown(Frame* f, float3 c) {
    c *= f->exposure;
    return c / (1 + c);
}
bool borrow(Frame* f, int2 at, out Cast o) {
    static const int2 SIDE[4] = { int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };
    o = {};
    float z = NEAR[at.y * 8 + at.x], n = 0;
    float3 lo = 1, hi = 0, dark = 1, light = 0;
    for (uint k = 0; k < 4; k++) {
        int2 q = at + SIDE[k];
        if (any(q < 0) || any(q > 7)) continue;
        uint i = q.y * 8 + q.x;
        Cast c = CAST[i];
        if (c.kind == 0 || (n > 0 && c.kind != o.kind) || abs(NEAR[i] - z) > z * .02 + .002) return false;
        float3 s = shown(f, c.c);
        lo = min(lo, s);
        hi = max(hi, s);
        dark = min(dark, c.keep);
        light = max(light, c.keep);
        o.kind = c.kind;
        o.c += c.c;
        o.blur += c.blur;
        o.keep += c.keep;
        o.glow += c.glow;
        o.off += c.off;
        o.way += c.way;
        o.mask += c.mask;
        n += 1;
    }
    if (n < 2 || any(hi - lo > .06) || any(light - dark > .06)) return false;
    float w = 1 / n;
    o.c *= w;
    o.blur *= w;
    o.keep *= w;
    o.glow *= w;
    o.off *= w;
    o.way *= w;
    o.mask *= w;
    return true;
}
