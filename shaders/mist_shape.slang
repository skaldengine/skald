#pragma once
#include "common.slang"
#include "math.slang"
#include "noise.slang"

float3 mist_local(Mist m, float3 p) {
    p -= m.pos;
    return float3(dot(p, m.x), dot(p, m.y), dot(p, m.z));
}
float mist_body(Mist m, float3 q) {
    float edge;
    switch (m.kind) {
    case 0:
        edge = dot(q, q);
        return edge >= 1 ? 0 : sq(1 - edge);
    case 1:
        edge = 1 - max(max(abs(q.x), abs(q.y)), abs(q.z));
        break;
    case 2:
        edge = 1 - max(length(q.xz), abs(q.y));
        break;
    default:
        edge = min((1 - q.y) * .5 - length(q.xz), 1 + q.y);
    }
    return smoothstep(0, max(m.soft, 1e-3), edge);
}
float mist_at(Frame* f, Mist m, float3 p, float3 o) {
    float k = mist_body(m, mist_local(m, p));
    if (k <= 0) return 0;
    float2 way = f->air->drift * .15625;
    if ((f->air->on & AIR_WEATHER) == 0) way.y = 0;
    float w = fbm3(o * float3(.55, .42, .55) - float3(way.x, f->time * m.rise, way.y), 3);
    return m.density * k * lerp(1, smoothstep(.22, .72, w) * 2, m.clumps);
}
