// Das offene Meer in jedem Bild: Wellen aus der Liste des Spiels weiterdrehen, Schaum auf brechenden Kämmen entstehen
// und vergehen lassen, das Kielwasser der Boote zeichnen. Zurück in den Raum rechnet `fft` aus water_spectrum.slang.
#pragma once
#include "math.slang"
#include "water_ocean.slang"

struct Step {
    Frame* f;
    Ocean* o;
    OceanBin* bins;
    uint a, b, c, d;
    uint field;
    float turn; // Stelle im Umlauf, 0 bis 1
    float sharp;
    float dt; // 0, solange das Spiel steht
    uint fresh;
    uint pad;
};
[[vk::push_constant]] Step pc;

/// Wellen je Kante der Liste, die Hälfte davon läuft in die Gegenrichtung
static const int BINS = 96;

/// a: Verschiebung, Höhe und Stauchung quer, b: Steigung und Stauchung längs. Dieselbe Rechnung wie in field.rs
[shader("compute")] [numthreads(8, 8, 1)]
void ocean_start(uint3 id: SV_DispatchThreadID) {
    int2 n = int2(id.xy), m = select(n < int(OCEAN / 2), n, n - int(OCEAN));
    if (any(abs(m) >= int2(BINS / 2)) || all(m == 0)) {
        RW[pc.a][id.xy] = 0;
        RW[pc.b][id.xy] = 0;
        return;
    }
    int first = int(pc.field) * BINS * BINS;
    OceanBin p = pc.bins[first + (BINS / 2 + m.y) * BINS + BINS / 2 + m.x];
    OceanBin q = pc.bins[first + (BINS / 2 - m.y) * BINS + BINS / 2 - m.x];
    float s, c;
    sincos(frac(p.turns * pc.turn) * 2 * PI, s, c);
    // Die Welle entlang k und das Spiegelbild der entgegengesetzten
    float2 h = float2(p.wave.x * c + p.wave.y * s, p.wave.y * c - p.wave.x * s)
        + float2(q.wave.x * c + q.wave.y * s, q.wave.x * s - q.wave.y * c);
    float2 i = float2(-h.y, h.x);
    float2 k = 2 * PI * float2(m) / (pc.field == 0 ? pc.o->edge.x : pc.o->edge.y), u = k / length(k);
    float2 dx = i * u.x * pc.sharp, dz = i * u.y * pc.sharp;
    float2 xx = -h * k.x * u.x * pc.sharp, zz = -h * k.y * u.y * pc.sharp, xz = -h * k.x * u.y * pc.sharp;
    float2 sx = i * k.x, sz = i * k.y;
#define BOTH(a, b) (a + float2(-(b).y, (b).x))
    RW[pc.a][id.xy] = float4(BOTH(dx, dz), BOTH(h, xz));
    RW[pc.b][id.xy] = float4(BOTH(sx, sz), BOTH(xx, zz));
#undef BOTH
}

/// a: Steigung und Stauchung des zweiten Felds, b: Schaum alt, d: neu. Er klebt an den Teilchen, die ihn tragen
[shader("compute")] [numthreads(8, 8, 1)]
void ocean_foam(uint3 id: SV_DispatchThreadID) {
    int3 p = int3(int2(id.xy), 0);
    float2 t = T2[pc.a].Load(p).zw;
    float l = pc.o->limit, press = -(t.x + t.y), dt = pc.dt;
    float2 foam = T2[pc.b].Load(p).xy;
    if (pc.fresh > 0) {
        // Was gerade erst ins Bild kommt, wogt schon länger
        foam = float2(smoothstep(l, 1.5 * l, press) * .7, smoothstep(.45 * l, 1.1 * l, press) * .55);
    }
    foam.x += smoothstep(l, 1.35 * l, press) * 7 * dt;
    float gone = foam.x * (1 - exp(-dt / 1.3));
    foam.x = min(foam.x - gone, 1.3);
    foam.y = min(foam.y + gone * .8, 1.1) * exp(-dt / (5 + 6 * saturate(foam.y)));
    float cover = saturate(smoothstep(.25, 1, foam.x) + smoothstep(.12, .9, foam.y) * .45);
    float4 r = float4(foam, cover, 0);
    RW[pc.d][id.xy] = select(isfinite(r), r, float4(0));
}

/// Eine Stelle neben der Spur eines Boots
struct Beside {
    float way; // Meter hinter dem Boot, entlang der Spur
    float side; // Meter daneben, links negativ
    float speed, age;
    float2 back; // Richtung, aus der es kam
};
bool beside(OceanTrail t, float2 p, out Beside o) {
    o = {};
    float near = 1e9, way = 0;
    bool ahead = true;
    float4 a = pc.o->points[t.first];
    for (uint k = 1; k < t.count; k++) {
        float4 b = pc.o->points[t.first + k];
        float2 e = b.xy - a.xy;
        float l = length(e);
        if (l > .01) {
            e /= l;
            float at = dot(p - a.xy, e), c = clamp(at, 0, l);
            float2 d = p - a.xy - e * c;
            float q = dot(d, d);
            if (q < near) {
                near = q;
                ahead = way == 0 && at < 0;
                o.way = way + c;
                o.side = dot(d, float2(-e.y, e.x));
                o.speed = lerp(a.z, b.z, c / l);
                o.age = lerp(a.w, b.w, c / l);
                o.back = e;
            }
            way += l;
        }
        a = b;
    }
    // Wo die Spur endet, ist sie längst vergangen
    return near < 1e8 && !ahead && o.way < way - .01;
}
/// Kelvins Keil: Heck- und Bugwellen, wie sie jedes Boot hinter sich herzieht. Rückgabe: Neigung
float2 kelvin(Beside b, float wide, float cell) {
    float k0 = 9.81 / max(b.speed * b.speed, .5), x = max(b.way, .5), y = abs(b.side), r = max(y / x, .002);
    float inner = 1 - r / .3535;
    if (inner <= 0) return 0;
    float q = sqrt(max(1 - 8 * r * r, 0));
    float high = min(.018 * b.speed * b.speed, .3) * min(wide * .4, 1) / sqrt(1 + k0 * x * .5) * exp(-b.age / 12);
    float2 g = 0;
    for (int i = 0; i < 2; i++) {
        float t = (i == 0 ? 1 - q : 1 + q) / (4 * r), s = sqrt(1 + t * t), k = k0 * s * s;
        float fade = smoothstep(2.4, 1.1, k * cell) * (i == 0 ? .6 : 1);
        if (fade > 0) g -= sin(k0 * s * (x - y * t)) * k0 * s * float2(1, -t) * fade;
    }
    g *= high * smoothstep(0, .2, inner) * smoothstep(0, 3, b.way);
    float2 out_ = float2(-b.back.y, b.back.x) * (b.side < 0 ? -1 : 1);
    return b.back * g.x + out_ * g.y;
}
/// d: Kielwasser im Fenster um die Kamera
[shader("compute")] [numthreads(8, 8, 1)]
void ocean_wake(uint3 id: SV_DispatchThreadID) {
    float cell = OCEAN_WAKE / float(OCEAN_WAKE_N);
    float2 p = pc.o->wake_at + (float2(id.xy) + .5) * cell;
    float4 r = 0;
    for (uint i = 0; i < pc.o->trails_n; i++) {
        OceanTrail t = pc.o->trails[i];
        if (any(p < t.lo) || any(p > t.hi)) continue;
        Beside b;
        if (!beside(t, p, b)) continue;
        float power = smoothstep(.5, 4, b.speed), y = abs(b.side);
        // Von der Schraube aufgewühlt: ein Band, das langsam breiter wird und vergeht
        float w = max(t.wide * .5 + sqrt(b.way) * .22, cell * 1.2), band = smoothstep(w, w * .45, y);
        // Gischt am Bug läuft schräg nach außen
        float arm = 1 - saturate(abs(y - t.wide * .4 - b.way * .32) / (.8 + b.way * .04));
        r.x += power * (band * exp(-b.age / 2.2) + arm * exp(-b.age / 1.1) * .7);
        r.y += power * band * exp(-b.age / 10) * .8;
        if (pc.f->water > 1) r.zw += kelvin(b, t.wide, cell);
    }
    float2 e = min(float2(id.xy), float(OCEAN_WAKE_N - 1) - float2(id.xy)) / 24;
    r = clamp(r * saturate(min(e.x, e.y)), -1.4, 1.4);
    RW[pc.d][id.xy] = select(isfinite(r), r, float4(0));
}
