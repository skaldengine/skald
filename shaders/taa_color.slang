#pragma once

/// Tonwerte stauchen und zurück: Ein heller Punkt soll beim Mitteln nicht alles überstrahlen
float3 tm(float3 c) { return c / (1 + max(c.r, max(c.g, c.b))); }
float3 itm(float3 c) { return c / max(1 - max(c.r, max(c.g, c.b)), 1e-3); }
/// Helligkeit und zwei Farbdifferenzen, und zurück
float3 ycc(float3 c) {
    return float3(dot(c, float3(.25, .5, .25)), dot(c, float3(.5, 0, -.5)), dot(c, float3(-.25, .5, -.25)));
}
float3 rgb(float3 c) { return float3(c.x + c.y - c.z, c.x + c.z, c.x - c.y - c.z); }
/// Lanczos mit zwei Bögen, genähert. r2: Abstand zum Quadrat in Bögen
float lanczos2(float r2) {
    r2 = min(r2, 4);
    float a = .4 * r2 - 1, b = .25 * r2 - 1;
    return (25. / 16 * a * a - 9. / 16) * b * b;
}
