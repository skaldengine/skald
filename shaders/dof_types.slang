// Unschärfe: Größe des Unschärfekreises und Form der Blende.
#pragma once
#include "develop_types.slang"
#include "math.slang"

static const float TILE = 8; // Kante einer Kachel in Punkten der halben Auflösung

/// Radius des Unschärfekreises in Bildpunkten eines Bildes mit `high` Zeilen. Vorn negativ, hinten positiv
float circle(float z, float high) {
    Frame* f = pc.f;
    float r = (1 - f->focus * z / f->near) * pc.d->blur.x;
    return clamp(r, -pc.d->blur.y, pc.d->blur.y) * high;
}
/// Stelle a (Winkel) auf dem Rand der Blende, 1 = Kreis. Vieleck mit etwas runden Lamellen
float2 rim(Develop* d, float a) {
    float r = 1;
    if (d->blades >= 3) {
        float s = 2 * PI / d->blades, t = a - floor(a / s) * s - s * .5;
        r = lerp(cos(s * .5) / cos(t), 1, .12);
        a += d->turn;
    }
    return float2(cos(a) / d->squeeze, sin(a)) * r;
}
/// Fällt durch die Blende? p: Stelle in der Blende (Kreis = 1), uv: Ort des Lichtpunkts im Bild
float passes(Develop* d, float2 p, float2 uv) {
    if (d->cats_eye <= 0) return 1;
    // Der Rand des Objektivs schneidet einen zweiten, verschobenen Kreis heraus
    float2 q = p + (uv - .5) * d->cats_eye * 1.5;
    return 1 - smoothstep(.92, 1.08, length(q));
}
