// Schatten der Wolken auf Land, Nebel und Figuren: eine Karte in Richtung der Sonne.
#pragma once
#include "common.slang"

/// Lage eines Orts auf der Karte: entlang des Lichts auf die Ebene y = 0 geschoben
float2 shade_plane(Frame* f, float3 p) { return p.xz - f->sun_dir.xz / max(f->sun_dir.y, .06) * p.y; }

/// Kante der Karte in Zellen, wie in frame/weather/clouds.rs. Die Zellen liegen fest in der Welt und laufen am Rand um:
/// Rückt die Mitte weiter, weil die Kamera oder die Sonne wandert, bleibt alles, was schon gerechnet ist, an seinem Ort
static const int SHADE_CELLS = 256;

/// Anteil des Lichts, der durch die Wolken kommt
float cloud_shade(Frame* f, float3 p) {
    Air* a = f->air;
    if ((a->on & AIR_CLOUDS) == 0) return 1;
    float e = a->shade_size * (.5 - 1. / SHADE_CELLS);
    float2 u = clamp(shade_plane(f, p) - a->shade_center, -e, e) + a->shade_center - f->origin.xz;
    // Vier Höhen: unter der Schicht, nach einem Viertel, der Hälfte, drei Vierteln. Über den Wolken scheint die Sonne
    float4 s = T2[a->cloud_shade].SampleLevel(S_REPEAT, u / a->shade_size, 0);
    float h = saturate((p.y - a->cloud_low) / (a->cloud_high - a->cloud_low)) * 4;
    return dot(s, saturate(1 - abs(h - float4(0, 1, 2, 3)))) + saturate(h - 3);
}
/// Lohnt ein Strahl zur Sonne? through: Anteil durch die Wolken. Unter einem halben Hundertstel sieht das niemand
bool sunny(Frame* f, float through) {
    return !saves(f, T_LIGHT_DARK) || (through > .004 && any(f->sun_color > 0));
}
/// Ist diese Stelle näher, als eine Wolke sein kann? way: Meter von der Kamera. Eine Nebelbank kann überall liegen
bool before_clouds(Frame* f, float way) {
    Air* a = f->air;
    return saves(f, T_CLOUD_NEAR) && a->bank <= 0 && way < (a->cloud_low - f->cam.y) * .98;
}
