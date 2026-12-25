#pragma once
#include "river_types.slang"

float face(float a, float b) { return a <= 0 || b <= 0 ? 0 : (a + b) * .5; }

[shader("compute")] [numthreads(8, 8, 1)]
void divergence(uint3 id: SV_DispatchThreadID) {
    int2 p = int2(id.xy);
    float h = LOADT(pc.a, p).x;
    if (h <= 0) {
        RW[pc.d][p] = 0;
        return;
    }
    float4 v = LOADT(pc.b, p);
#define FLUX(o, k) (face(h, LOADT(pc.a, p + o).x) * (v.k + LOADT(pc.b, p + o).k) * .5)
    float q = FLUX(int2(1, 0), x) - FLUX(int2(-1, 0), x) + FLUX(int2(0, 1), y) - FLUX(int2(0, -1), y);
#undef FLUX
    int2 o = p + int2(round(pc.shift));
    float old = pc.fresh != 0 || any(o < 0) || any(o >= R) ? 0 : LOADT(pc.c, o).x;
    RW[pc.d][p] = float4(old * .96, q * pc.cell, 0, 0);
}

[shader("compute")] [numthreads(8, 8, 1)]
void relax(uint3 id: SV_DispatchThreadID) {
    int2 p = int2(id.xy);
    float h = LOADT(pc.a, p).x;
    if (h <= 0 || any(p < 1) || any(p > R - 2)) {
        RW[pc.d][p] = 0;
        return;
    }
    float2 c = LOADT(pc.c, p).xy;
    float s = 0, w = 0;
#define NEIGHBOUR(o) \
    { \
        float k = face(h, LOADT(pc.a, p + o).x); \
        s += k * LOADT(pc.c, p + o).x; \
        w += k; \
    }
    NEIGHBOUR(int2(1, 0));
    NEIGHBOUR(int2(-1, 0));
    NEIGHBOUR(int2(0, 1));
    NEIGHBOUR(int2(0, -1));
#undef NEIGHBOUR
    RW[pc.d][p] = float4(w > 0 ? lerp(c.x, (s - c.y) / w, 1.0) : 0, c.y, 0, 0);
}

float height_from_edge(int2 p) {
    float e = 0, n = 0;
    for (int y = -1; y <= 1; y++)
        for (int x = -1; x <= 1; x++) {
            int2 k = p + int2(x, y);
            if (LOADT(pc.a, k).x > 0) {
                e += LOADT(pc.b, k).w;
                n++;
            }
        }
    return n > 0 ? e / n : 0;
}

[shader("compute")] [numthreads(8, 8, 1)]
void project_flow(uint3 id: SV_DispatchThreadID) {
    int2 p = int2(id.xy);
    float4 g = LOADT(pc.a, p), v = LOADT(pc.b, p);
    float q = LOADT(pc.c, p).x;
    uint aus = uint(pc.pad);
    if (g.x <= 0) {
        RW[pc.d][p] = float4(0, 0, 0, height_from_edge(p));
        RW[aus][p] = 0;
        return;
    }
#define PRESSURE(o) (LOADT(pc.a, p + o).x > 0 ? LOADT(pc.c, p + o).x : q)
    float2 gr = float2(PRESSURE(int2(1, 0)) - PRESSURE(int2(-1, 0)), PRESSURE(int2(0, 1)) - PRESSURE(int2(0, -1))) * .5
        / pc.cell;
#undef PRESSURE
    float2 u = v.xy - gr;
    float4 nb = float4(LOADT(pc.a, p + int2(1, 0)).x, LOADT(pc.a, p - int2(1, 0)).x, LOADT(pc.a, p + int2(0, 1)).x,
        LOADT(pc.a, p - int2(0, 1)).x);
    bool4 shut = nb <= 0;
    float2 before = u;
    if (shut.x) u.x = min(u.x, 0);
    if (shut.y) u.x = max(u.x, 0);
    if (shut.z) u.y = min(u.y, 0);
    if (shut.w) u.y = max(u.y, 0);
    float press = clamp(q / pc.dt, -6, 6);
    float high = clamp(press / 9.81, -.16, .30);
    float sp = length(g.yz) + .15;
    float eta = pc.fresh != 0 ? high : lerp(v.w, high, saturate(pc.dt * 7));
    float whirl = abs(LOADT(pc.b, p + int2(1, 0)).y - LOADT(pc.b, p - int2(1, 0)).y - LOADT(pc.b, p + int2(0, 1)).x
                    + LOADT(pc.b, p - int2(0, 1)).x)
        * .5 / pc.cell;
    float push = length(before - u) + (any(shut) ? max(press, 0) * .35 : 0);
    push *= smoothstep(.25, 1.0, length(v.xy) + sp * .5);
    float shallow = smoothstep(.20, .05, g.x) * smoothstep(.7, 1.8, length(u));
    float foam = v.z + pc.dt * (push * 4.5 + smoothstep(2, 7, whirl) * 1.1 + shallow * .5);
    RW[pc.d][p] = float4(u, min(foam, 2), eta);
    RW[aus][p] = float4(any(shut) ? min(push, .7) * smoothstep(.35, 1.1, push) : 0, 0, 0, 0);
}
