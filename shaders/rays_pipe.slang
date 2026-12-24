// Ein Strahl mit eigener Strahlen-Pipeline: Der Treffer wird in seinem eigenen Shader beleuchtet, und die Karte darf
// Strahlen dafür umsortieren. Die Einstiege dazu stehen in rt_rays.slang. Schatten bleiben auch hier Abfragen: Auf der
// Arc A750 war das so schnell wie eigene Schattenstrahlen, siehe docs/en/graphics-cards.md.
#pragma once

struct BounceRay {
    float3 light; // hin: x = Öffnung des Strahls
    float t;
    uint seed;
};
float3 bounce(Frame* f, float3 o, float3 d, float tmax, float cone, inout uint s, out float t) {
    RayDesc r = {o, .0005, d, max(tmax, .0005)};
    BounceRay p = {float3(cone, 0, 0), tmax, s};
    TraceRay(TLAS[0], RAY_FLAG_NONE, 0x3, 0, 0, 0, r, p);
    s = p.seed;
    t = p.t;
    return p.light;
}
