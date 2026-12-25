#pragma once
#include "paint_types.slang"

struct Fabric {
    float3 sheen;
    float fuzz;
    float soft;
    float drape;
    float thread;
    uint weave;
    bool neutral;
};
static const uint M_FABRIC = 1u << 27;

void thread_frame(float3 n, out float3 x, out float3 y) {
    x = float3(0, 1, 0) - n * n.y;
    if (dot(x, x) < .0025) x = float3(1, 0, 0) - n * n.x;
    x = normalize(x);
    y = cross(n, x);
}
static const float NEUTRAL = 1;
float3 thread_dir(float3 n, float way) {
    float3 x, y;
    thread_frame(n, x, y);
    float a = (way * 255 - 1) / 253 * 3.14159265;
    return x * cos(a) + y * sin(a);
}

Fabric fabric_of(Paint p) {
    Fabric c;
    c.sheen = p.flip;
    c.fuzz = p.metal;
    c.soft = p.rough;
    c.drape = p.coat_rough;
    c.thread = p.flakes;
    c.weave = uint(p.flake_size + .5);
    c.neutral = p.peel > .5;
    return c;
}
