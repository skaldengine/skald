#pragma once
#include "common.slang"
#include "groom_spots.slang"
#include "math.slang"
#include "noise.slang"

struct Groom {
    float3 comb;
    float lift;
    float3 root;
    float length;
    float3 tip;
    float vary;
    float width;
    float taper;
    float bend;
    float fall;
    float curl;
    float turns;
    float clump;
    float clump_size;
    float frizz;
    float under;
    float stiff;
    float damp;
    float weight;
    float wind;
    uint mask;
    float4 spots[4];
    float4 soft;
};
struct Strand {
    uint tri;
    uint bary;
    uint pull;
    float far;
    uint guides;
    uint shares;
};
static const uint SEGS = 8;
static const uint POINTS = SEGS + 1;
struct Bend {
    float3 now;
    float3 old;
    float3 speed;
};
struct Bead {
    float3 pos;
    uint was_xy;
    uint was_z;
    uint strand;
};
struct Hair {
    Vertex* verts;
    uint* idx;
    SkinnedVertex* now;
    float* sums;
    Strand* strands;
    float4* spots;
    Bend* bends;
    Bead* beads;
    uint* args;
    Groom g;
    float4 ball;
    uint tris;
    uint grown;
    uint guides;
    uint count;
    uint segs;
    float wider;
    float scale;
    uint thing;
    uint material;
    uint steps;
    uint fresh;
    uint sun;
    float3 mid;
    float reach;
    float focal;
    uint room;
    uint pad;
};
struct HairPush {
    Frame* f;
    Hair* all;
    uint n;
    uint first;
    uint count;
    uint hzb;
    uint2 hzb_size;
    uint hzb_mips;
    uint ids;
    uint depth;
    uint material;
    uint sun_map;
    uint sun_light;
    uint dst[5];
    uint pad;
};
[[vk::push_constant]] HairPush pc;

T* nth<T>(T* p, uint i) { return (T*)(uint64_t(p) + uint64_t(i) * sizeof(T)); }

static const uint ACROSS = 256;
uint per_group(uint segs) { return segs >= SEGS ? 3 : segs >= SEGS / 2 ? 6 : 10; }

float3x3 frame_of(float3 a, float3 b, float3 c) {
    float3 x = normalize(b - a + float3(1e-9, 0, 0)), z = normalize(cross(b - a, c - a) + float3(0, 1e-14, 0));
    return float3x3(x, cross(z, x), z);
}
struct Plot {
    uint3 v;
    float3 w;
    float3x3 rest, now, old;
    float3 p, at, was;
};
Plot plot_of(Hair* h, Strand s) {
    Plot o;
    o.v = uint3(h->idx[s.tri * 3], h->idx[s.tri * 3 + 1], h->idx[s.tri * 3 + 2]);
    float2 b = float2(s.bary & 0xffff, s.bary >> 16) / 65535.0;
    o.w = float3(1 - b.x - b.y, b);
    float3 a0 = h->verts[o.v.x].pos, a1 = h->verts[o.v.y].pos, a2 = h->verts[o.v.z].pos;
    float3 b0 = h->now[o.v.x].pos, b1 = h->now[o.v.y].pos, b2 = h->now[o.v.z].pos;
    float3 c0 = h->now[o.v.x].prev, c1 = h->now[o.v.y].prev, c2 = h->now[o.v.z].prev;
    o.rest = frame_of(a0, a1, a2);
    o.now = frame_of(b0, b1, b2);
    o.old = frame_of(c0, c1, c2);
    o.p = a0 * o.w.x + a1 * o.w.y + a2 * o.w.z;
    o.at = b0 * o.w.x + b1 * o.w.y + b2 * o.w.z;
    o.was = c0 * o.w.x + c1 * o.w.y + c2 * o.w.z;
    return o;
}
float3 turned(float3x3 rest, float3x3 now, float3 v) { return mul(mul(rest, v), now); }
float3 rest_normal(Hair* h, Plot t) {
    return normalize(unpack_n(h->verts[t.v.x].normal) * t.w.x + unpack_n(h->verts[t.v.y].normal) * t.w.y
        + unpack_n(h->verts[t.v.z].normal) * t.w.z);
}
float3 skin_normal(Hair* h, uint3 v, float3 w) {
    return normalize(unpack_n(h->now[v.x].normal) * w.x + unpack_n(h->now[v.y].normal) * w.y
        + unpack_n(h->now[v.z].normal) * w.z);
}
float soaked_at(Hair* h, float y) {
    Instance* i = pc.f->instances + h->thing;
    float water = floor(i->wet.x) / 255 * smoothstep(.05, -.05, y - i->wet.y);
    return saturate(max(frac(i->wet.x), water));
}
