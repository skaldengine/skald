#pragma once
#include "common.slang"
#include "math.slang"

/// Dreht sich die Normale innerhalb eines Bildpunkts, spiegelt er in viele Richtungen zugleich: Er ist rauer. Sonst
/// blitzten Schuppen, Nieten und Kanten in der Ferne in jedem Bild anders auf. x, y: Zuwachs der Normale je Bildpunkt.
/// Nach Tokuyoshi und Kaplanyan. Was die Normalen einer Textur streuen, steckt schon in ihren kleineren Stufen
float blunt(Scene f, float rough, float3 x, float3 y) {
    if ((f.tests & T_SHINE) != 0) return rough;
    // Hochskaliert zählt der Bildpunkt der Ausgabe, wie bei den Texturen
    float spread = .5 * (dot(x, x) + dot(y, y)) * exp2(2 * f.mip_bias);
    return sqrt(sqrt(min(sq(sq(rough)) + min(spread, .18), 1)));
}
