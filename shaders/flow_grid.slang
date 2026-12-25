#pragma once
#include "common.slang"

struct FlowSource {
    float3 pos;
    float heat;
    float3 half_;
    float fuel;
    float4 back;
    float3 vel;
    float soot;
    float grain;
    float ragged;
    float seed;
    uint ball;
};
struct FlowGust {
    float3 pos;
    float radius;
    float power;
    float front;
    float age;
    uint pad;
};
struct FlowGrid {
    float3 lo;
    float cell;
    float3 was;
    float was_cell;
    uint3 n;
    uint fresh;
    float3 wind;
    float dt;
    FlowSource* sources;
    FlowGust* gusts;
    Tread* treads;
    uint* walls;
    float* press;
    uint sources_n, gusts_n, treads_n, turn;
    float burn, soot, swell, cool;
    float fade, rise, swirl, share;
    float3 color;
    float density;
    float3 tint;
    float heat;
    float owed;
    uint vel, stuff, light;
};
static const uint OPEN_W = 1, OPEN_E = 2, OPEN_D = 4, OPEN_U = 8, OPEN_N = 16, OPEN_S = 32;
static const uint OPEN_ALL = 63;

uint flow_at(uint3 n, int3 c) { return (uint(c.z) * n.y + uint(c.y)) * n.x + uint(c.x); }
bool flow_in(uint3 n, int3 c) { return all(c >= 0) && all(c < int3(n)); }
uint flow_open(FlowGrid g, int3 c) { return flow_in(g.n, c) ? g.walls[flow_at(g.n, c)] >> 8 & OPEN_ALL : OPEN_ALL; }

float flow_u(uint tex, float3 n, float3 p) {
    return T3[NonUniformResourceIndex(tex)].SampleLevel(S_LINEAR, (p + float3(.5, 0, 0)) / n, 0).x;
}
float flow_v(uint tex, float3 n, float3 p) {
    return T3[NonUniformResourceIndex(tex)].SampleLevel(S_LINEAR, (p + float3(0, .5, 0)) / n, 0).y;
}
float flow_w(uint tex, float3 n, float3 p) {
    return T3[NonUniformResourceIndex(tex)].SampleLevel(S_LINEAR, (p + float3(0, 0, .5)) / n, 0).z;
}
float3 flow_vel(uint tex, float3 n, float3 p) {
    return float3(flow_u(tex, n, p), flow_v(tex, n, p), flow_w(tex, n, p));
}
float3 flow_snug(FlowGrid g, float3 p) {
    int3 c = int3(floor(p));
    uint open = flow_open(g, c);
    if (open == OPEN_ALL) return p;
    float3 m = float3(c) + .5;
    if (p.x < m.x && (open & OPEN_W) == 0 || p.x > m.x && (open & OPEN_E) == 0) p.x = m.x;
    if (p.y < m.y && (open & OPEN_D) == 0 || p.y > m.y && (open & OPEN_U) == 0) p.y = m.y;
    if (p.z < m.z && (open & OPEN_N) == 0 || p.z > m.z && (open & OPEN_S) == 0) p.z = m.z;
    return p;
}
float3 flow_air(FlowGrid* all, uint count, float3 p, out float inside) {
    inside = 0;
    for (uint i = 0; i < count; i++) {
        FlowGrid g = all[i];
        float3 n = float3(g.n), q = (p - g.lo) / g.cell, e = min(q, n - q);
        float in_ = saturate(min(e.x, min(e.y, e.z)) * .25) * g.share;
        if (in_ <= 0) continue;
        inside = in_;
        return flow_vel(g.vel, n, q);
    }
    return 0;
}
