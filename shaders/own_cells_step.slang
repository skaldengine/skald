// Einstieg für die Rechenschritte des Spiels: eine Zelle rechnen und ablegen. Nur in den Fassungen mit OWN.
#pragma once
#include "own_cell.slang"

/// Gegenstück: `Push` in crates/skald-render/src/frame/compute.rs
struct Push {
    Frame* f;
    float4* from;
    float4* to;
    uint3 size;
    uint wrap;
    uint row;
    uint first;
    int number;
    float time;
    float dt;
    uint sight; // Die Welt des letzten Bildes steht noch
};
[[vk::push_constant]] Push pc;

void cell_step(uint n) {
    uint3 z = pc.size;
    if (n >= z.x * z.y * z.z) return;
    float4 h = pc.f->own[pc.row];
    own::Cell c;
    c.id = int3(n % z.x, n / z.x % z.y, n / z.x / z.y);
    c.size = int3(z);
    c.uv = (float3(c.id) + .5) / float3(z);
    c.first = pc.first != 0;
    c.number = pc.number;
    c.time = pc.time;
    c.dt = pc.dt;
    c.sight = pc.sight != 0;
    c.was.data = pc.from;
    c.was.size = c.first ? int3(0) : c.size;
    c.was.wrap = pc.wrap != 0;
    c.old = c.was.cell(c.id);
    float4 v = own_cell_of(pc.f, uint(h.x), uint(h.y), c);
    pc.to[n] = all(isfinite(v)) ? v : float4(0);
}
