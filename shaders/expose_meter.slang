// Belichtungsmesser: Helligkeiten zählen, Ausreißer weglassen, langsam nachführen.
#pragma once
#include "develop_types.slang"
#include "math.slang"

static const int BINS = 128;
static const float LOW = -14, HIGH = 14; // Blendenstufen
groupshared uint bins[BINS];

/// Gewicht einer Stelle aus den neun Feldern, weich dazwischen
float zone(Develop* d, float2 u) {
    float2 p = clamp(u * 3 - .5, 0, 2);
    int2 i = min(int2(p), int2(1));
    float2 f = p - i;
    int k = i.y * 3 + i.x;
    return lerp(lerp(d->zones[k], d->zones[k + 1], f.x), lerp(d->zones[k + 3], d->zones[k + 4], f.x), f.y);
}
/// Eine Gruppe zählt 64 × 36 Stellen und stellt danach die Belichtung nach
[shader("compute")] [numthreads(64, 1, 1)]
void meter(uint3 id: SV_DispatchThreadID) {
    Develop* d = pc.d;
    bins[id.x] = 0;
    bins[id.x + 64] = 0;
    GroupMemoryBarrierWithGroupSync();
    for (int y = 0; y < 36; y++) {
        float2 u = (float2(id.x, y) + .5) / float2(64, 36);
        float e = log2(lum(T2[pc.src].SampleLevel(S_LINEAR, u, 0).rgb) + 1e-4);
        float b = clamp((e - LOW) / (HIGH - LOW) * BINS - .5, 0, BINS - 1.01);
        float w = zone(d, u) * 256, k = frac(b);
        InterlockedAdd(bins[int(b)], uint(w * (1 - k) + .5));
        InterlockedAdd(bins[int(b) + 1], uint(w * k + .5));
    }
    GroupMemoryBarrierWithGroupSync();
    if (id.x != 0) return;
    float all = 0;
    for (int i = 0; i < BINS; i++) all += bins[i];
    float a = all * d->skip_low, z = all * (1 - d->skip_high), at = 0, s = 0, w = 0;
    for (int i = 0; i < BINS; i++) {
        float n = max(min(at + bins[i], z) - max(at, a), 0);
        at += bins[i];
        s += n * ((i + .5) / BINS * (HIGH - LOW) + LOW);
        w += n;
    }
    float t = clamp(pow(.16 / exp2(s / max(w, 1e-3)), d->meter_strength), d->meter_min, d->meter_max);
    float o = pc.expo[0];
    // Auch eine kaputte Zahl (NaN) fängt neu an, sonst bliebe sie für immer
    bool fresh = !(o > 0) || isinf(o) || pc.f->reset == 1 || pc.f->reference != 0;
    // In Blendenstufen annähern: So wirkt der Weg ins Helle und ins Dunkle gleichmäßig
    float speed = t < o ? d->to_light : d->to_dark;
    pc.expo[0] = fresh ? t : exp2(lerp(log2(o), log2(t), 1 - exp(-pc.f->dt * speed)));
}
