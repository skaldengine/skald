// Schatten der Wolken auf Land, Nebel und Figuren: eine Karte in Richtung der Sonne.
#pragma once
#include "common.slang"

/// Lage eines Orts auf der Karte: entlang des Lichts auf die Ebene y = 0 geschoben
float2 shade_plane(Frame* f, float3 p) { return p.xz - f->sun_dir.xz / max(f->sun_dir.y, .06) * p.y; }

/// Anteil des Lichts, der durch die Wolken kommt
float cloud_shade(Frame* f, float3 p) {
    Air* a = f->air;
    if ((a->on & AIR_CLOUDS) == 0) return 1;
    float2 u = (shade_plane(f, p) - a->shade_center) / a->shade_size;
    // Vier Höhen: unter der Schicht, nach einem Viertel, der Hälfte, drei Vierteln. Über den Wolken scheint die Sonne
    float4 s = T2[a->cloud_shade].SampleLevel(S_LINEAR, saturate(u + .5), 0);
    float h = saturate((p.y - a->cloud_low) / (a->cloud_high - a->cloud_low)) * 4;
    return dot(s, saturate(1 - abs(h - float4(0, 1, 2, 3)))) + saturate(h - 3);
}
