#pragma once
#include "math.slang"
#include "view.slang"
#include "water_types.slang"
#include "water_waves.slang"

struct Spot {
    int2 px;
    float2 uv;
    float3 d;
    float z, bed_z;
    float3 p, bed;
    float dist;
    float pxm;
    float3 n;
    float half;
    float id;
    float2 flow;
    float speed;
    float steep;
    float edge;
    float4 place;
    float4 sim;
    float sim_k;
    float thick;
    bool live;
    bool fine;
    float2 rest;
    float sea;
    float2 wash;
};

void alive(inout Spot s, float sea, float2 flow) {
    Tide* t = pc.s->tide;
    s.live = true;
    s.rest = s.place.xy;
    s.place = 0;
    s.half = 1;
    s.sea = sea;
    s.sim_k = 0;
    s.flow = flow;
    s.fine = uint(s.id + .5) - 1 == t->main && covers(t, s.p.xz);
    if (s.fine) {
        float2 u = in_window(t, s.p.xz);
        s.flow = T2[t->stream].SampleLevel(S_LINEAR, u, 0).xy;
        s.wash = T2[t->wash].SampleLevel(S_LINEAR, u, 0).xy;
        s.n = float3(0, 1, 0);
    }
    s.speed = length(s.flow);
}

Spot spot_at(Frame* f, int2 px, float2 uv, float3 d, float z) {
    Spot s = {};
    s.px = px;
    s.uv = uv;
    s.d = d;
    s.z = z;
    float4 nn = T2[pc.s->wnormal].Load(int3(px, 0));
    float4 fl = T2[pc.s->wflow].Load(int3(px, 0));
    s.id = nn.w;
    s.half = max(nn.z, .1);
    s.p = world_of(f, uv, z);
    s.n = oct_dec(nn.xy);
    s.dist = length(s.p - f->cam);
    s.pxm = s.dist * pixel_size(f) / max(abs(d.y), .12);
    s.steep = saturate(fl.z);
    s.edge = fl.w;
    s.place = T2[pc.s->wuv].Load(int3(px, 0));
    float k;
    s.sim = river_at(s.p.xz, k);
    s.sim_k = k * smoothstep(.45, .25, s.steep);
    s.flow = lerp(fl.xy, s.sim.xy, s.sim_k);
    s.speed = s.steep < .42 ? length(s.flow) : length(fl.xy);
    s.bed_z = T2[pc.s->depth].Load(int3(px, 0)).x;
    s.bed = s.bed_z > 0 ? world_of(f, uv, s.bed_z) : s.p + d * 60;
    s.thick = max(s.p.y - s.bed.y, 0) * (1 - s.steep) + length(s.bed - s.p) * s.steep;
    if (pc.s->tide != nullptr && pc.w[uint(s.id + .5) - 1].verts == nullptr) alive(s, nn.z, fl.xy);
    return s;
}
