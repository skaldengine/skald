// Rauch wirft Schatten auf Rauch: Jeder Ballen trägt seine Dichte in ein grobes Gitter um die Kamera ein, und wer
// beleuchtet wird, geht darin ein Stück zum Licht. Erst damit sieht eine Wolke aus vielen Ballen wie eine aus.
#pragma once
#include "effect_types.slang"
#include "math.slang"
#include "noise.slang"

/// Drei Gitter mit je 64³ Zellen von 0,25, 1 und 4 m. Sie liegen hinter den Listen, siehe frame/effects/mod.rs
static const uint SIDE = 64, LEVELS = 3;
static const float FINE = .25, UNIT = 4096;

float cell_size(uint level) { return FINE * float(1u << (level * 2)); }
/// Die Welt läuft im Kreis durch das Gitter: Beim Gehen muss nichts umziehen
uint cell_of(uint level, int3 c) {
    uint3 m = uint3(c) & (SIDE - 1);
    return pc.cap * 4 + ((level * SIDE + m.z) * SIDE + m.y) * SIDE + m.x;
}
bool inside(float3 p, uint level) {
    return all(abs(p - pc.f->cam) < cell_size(level) * (SIDE * .5 - 2));
}
/// Alle lebenden Ballen eintragen, auch die hinter der Kamera
[shader("compute")] [numthreads(64, 1, 1)]
void fx_cast(uint3 id: SV_DispatchThreadID) {
    if (id.x >= pc.count->alive[pc.at]) return;
    Part p = pc.parts[pc.lists[pc.cap * (1 + pc.at) + id.x]];
    FxKind* k = pc.kinds + p.kind;
    if (k->look != L_SMOKE || k->lit <= 0) return;
    float q = p.age / p.life, r = p.size * size_over(k, q);
    float a = saturate(f16tof32(p.tint.y >> 16) * color_over(k, q).a);
    uint level = r < .4 ? 0 : r < 1.6 ? 1 : 2;
    while (level < LEVELS && !inside(p.pos, level)) level++;
    if (level >= LEVELS || a < .004) return;
    // Lichtweg der ganzen Scheibe, verteilt auf den Raum einer Zelle
    float cell = cell_size(level), dense = -log(1 - min(a, .97) * .8) * 1.9 * r * r / (cell * cell * cell);
    float3 g = p.pos / cell - .5, w = frac(g);
    int3 c = int3(floor(g));
    for (uint i = 0; i < 8; i++) {
        int3 o = int3(i & 1, i >> 1 & 1, i >> 2);
        float3 t = lerp(1 - w, w, float3(o));
        InterlockedAdd(pc.lists[cell_of(level, c + o)], uint(min(dense * t.x * t.y * t.z, 200) * UNIT));
    }
}
/// Dichte je Meter an p
float dense_at(float3 p) {
    float s = 0;
    for (uint l = 0; l < LEVELS; l++)
        if (inside(p, l)) s += pc.lists[cell_of(l, int3(floor(p / cell_size(l))))];
    return s / UNIT;
}
/// Anteil Licht, der aus Richtung d durch den übrigen Rauch bis p kommt. Der eigene Ballen verdeckt sich schon selbst
float through_smoke(float3 p, float3 d, float r, float most, uint n, inout uint seed) {
    float t = r * .8, st = max(.1, r * .4), sum = 0;
    for (uint i = 0; i < n && t < most; i++) {
        float3 shake = (float3(rnd(seed), rnd(seed), rnd(seed)) - .5) * min(st, 2) * .8;
        float step = min(st, most - t);
        sum += dense_at(p + d * (t + step * rnd(seed)) + shake) * step;
        t += st;
        st *= 1.5;
    }
    // Im Rauch vielfach gestreutes Licht dringt tiefer ein
    return exp(-sum) * .8 + exp(-sum * .22) * .2;
}
