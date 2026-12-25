// Zufall und Rauschen, auch das blaue Rauschen je Bildpunkt.
#pragma once
#include "common.slang"

/// Zufallszahlen: mischen, Startwert je Bildpunkt und Bild, nächste Zahl von 0 bis 1
uint pcg(uint v) {
    uint s = v * 747796405u + 2891336453u;
    uint w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return (w >> 22u) ^ w;
}
uint seed_of(uint2 p, uint f, uint k) { return pcg(p.x + pcg(p.y + pcg(f * 16 + k))); }
float rnd(inout uint s) {
    s = pcg(s);
    return float(s >> 8) / 16777216.0;
}
/// Blaues Rauschen, über die Zeit mit dem goldenen Schnitt verschoben
float2 blue2(Scene f, uint2 p, uint k) {
    float2 b = map(f.blue_noise).Load(int3((p + uint2(k * 37, k * 73)) & 127, 0)).xy;
    return frac(b + float2(0.7548776662, 0.5698402910) * float(f.number & 255));
}
/// Fester Zufall zu einer Zahl oder Stelle
float hash1(float n) { return frac(sin(n) * 43758.5453); }
float hash31(float3 p) {
    p = frac(p * .1031);
    p += dot(p, p.zyx + 31.32);
    return frac((p.x + p.y) * p.z);
}
/// Weiches Rauschen aus einem 64³-Würfel (Bild 0, siehe Renderer::new): ein Zugriff statt acht Hashwerten.
/// Rauschen bestimmt fast jede Oberfläche, deshalb ist das die billigste Millisekunde im Bild.
float vnoise(float3 p) {
    float3 i = floor(p), f = p - i;
    f = f * f * (3 - 2 * f);
    return noise_volume().SampleLevel(S_REPEAT, (i + f + .5) / 64, 0).x;
}
/// Mehrere Größen übereinander, o: wie viele
float fbm3(float3 p, int o) {
    float s = 0, a = .5;
    for (int i = 0; i < o; i++) {
        s += a * vnoise(p);
        p = p * 2.03 + 17.1;
        a *= .5;
    }
    return s;
}
/// Breite eines Bildpunkts auf der Fläche. x, y: Zuwachs je Bildpunkt. Flach gesehen ist er lang und schmal: Dann zählt
/// vor allem, wie schmal, sonst wäre der Boden schon wenige Schritte weiter glatt
float foot_of(float3 x, float3 y) {
    float a = length(x), b = length(y);
    return min(a, b) * .8 + max(a, b) * .2;
}
/// Wie vnoise(), nur geht es in sein Mittel über, wo es feiner wird als ein Bildpunkt. Sonst flimmert es von weitem und
/// kostet dort so viel wie nah. foot: Breite eines Bildpunkts, gemessen wie p
float vnoise_seen(float3 p, float foot) {
    float k = smoothstep(1.1, .45, foot);
    return k > 0 ? lerp(.5, vnoise(p), k) : .5;
}
/// Dasselbe für fbm3(), jede Größe für sich
float fbm_seen(float3 p, int o, float foot) {
    float s = 0, a = .5;
    for (int i = 0; i < o; i++) {
        s += a * vnoise_seen(p, foot);
        p = p * 2.03 + 17.1;
        foot *= 2.03;
        a *= .5;
    }
    return s;
}
