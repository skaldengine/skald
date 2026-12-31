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
struct MistWay {
    float3 q, v;
    float from, way;
};
bool mist_way(Mist m, float3 o, float3 d, float t, out MistWay w) {
    float3 q = mist_local(m, o), v = float3(dot(d, m.x), dot(d, m.y), dot(d, m.z));
    v = select(abs(v) < 1e-6, float3(1e-6), v);
    float3 x = (-1 - q) / v, y = (1 - q) / v, lo = min(x, y), hi = max(x, y);
    w.from = max(max(lo.x, lo.y), max(lo.z, 0));
    w.way = min(min(hi.x, hi.y), min(hi.z, t)) - w.from;
    w.q = q + v * w.from;
    w.v = v * w.way;
    return w.way > 0;
}
float mist_along(Mist m, MistWay w) {
    float body = mist_body(m, w.q + w.v * .1127) * .2778 + mist_body(m, w.q + w.v * .5) * .4444
        + mist_body(m, w.q + w.v * .8873) * .2778;
    return m.density * w.way * body;
}
float mist_wisps(Scene f, Mist m, float3 o) {
    float2 way = air(f).drift * .15625;
    if ((air(f).on & AIR_WEATHER) == 0) way.y = 0;
    float w = fbm3(o * float3(.55, .42, .55) - float3(way.x, f.time * m.rise, way.y), 3);
    return lerp(1, smoothstep(.22, .72, w) * 2, m.clumps);
}
float mist_at(Scene f, Mist m, float3 p, float3 o) {
    float k = mist_body(m, mist_local(m, p));
    if (k <= 0) return 0;
    return m.density * k * (m.clumps == 0 ? 1 : mist_wisps(f, m, o));
}
