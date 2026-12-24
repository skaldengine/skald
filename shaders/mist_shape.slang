// Örtlicher Dunst: Ellipsoid, Kasten, Zylinder oder Kegel in beliebiger Lage, mit weichem Rand und eigener Farbe.
#pragma once
#include "common.slang"
#include "math.slang"
#include "noise.slang"

/// Lage im Körper: Innen liegt alles zwischen -1 und 1
float3 mist_local(Mist m, float3 p) {
    p -= m.pos;
    return float3(dot(p, m.x), dot(p, m.y), dot(p, m.z));
}
/// Wie dicht ein Körper an einer Stelle ist: 1 in der Mitte, 0 am Rand
float mist_body(Mist m, float3 q) {
    float edge;
    switch (m.kind) {
    case 0: // Ellipsoid
        edge = dot(q, q);
        return edge >= 1 ? 0 : sq(1 - edge);
    case 1: // Kasten
        edge = 1 - max(max(abs(q.x), abs(q.y)), abs(q.z));
        break;
    case 2: // Zylinder um y
        edge = 1 - max(length(q.xz), abs(q.y));
        break;
    default: // Kegel mit der Spitze oben
        edge = min((1 - q.y) * .5 - length(q.xz), 1 + q.y);
    }
    return smoothstep(0, max(m.soft, 1e-3), edge);
}
/// Dichte an einem Ort. o: derselbe Ort, fest in der Welt, für das Muster der Schwaden
float mist_at(Frame* f, Mist m, float3 p, float3 o) {
    float k = mist_body(m, mist_local(m, p));
    if (k <= 0) return 0;
    // Ohne Wetter ziehen die Schwaden genau nach +x. Weg statt Wind mal Zeit: Böen dürfen sie nicht versetzen
    float2 way = f->air->drift * .15625;
    if ((f->air->on & AIR_WEATHER) == 0) way.y = 0;
    float w = fbm3(o * float3(.55, .42, .55) - float3(way.x, f->time * m.rise, way.y), 3);
    return m.density * k * lerp(1, smoothstep(.22, .72, w) * 2, m.clumps);
}
