// Örtliche Belichtung anwenden: Helligkeiten umrechnen und der Faktor für eine Stelle des vollen Bildes.
#pragma once
#include "develop_data.slang"
#include "math.slang"

/// Belichtete Helligkeit in eine Zahl von 0 bis 1, mittleres Grau liegt bei .5. Und zurück
float squeeze(float l) { return sqrt(l / (l + .54)); }
float unsqueeze(float x) {
    x = clamp(x, 0, .996);
    return .54 * x * x / (1 - x * x);
}
/// Faktor für eine Stelle des vollen Bildes. c: Farbe nach der allgemeinen Belichtung
float local_gain(Develop* d, float2 uv, float3 c) {
    if (d->local_map == NONE) return 1;
    float l = clamp(lum(c), 1e-4, 24);
    float2 g = T2[d->local_map].SampleLevel(S_LINEAR, uv, 0).xy;
    return unsqueeze(max(g.x * squeeze(l) + g.y, 0)) / l;
}
