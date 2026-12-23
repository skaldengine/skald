// Was der Shader eines Spiels an Wasser kennt. Beschrieben in docs/en/shaders.md.
#pragma once
#include "own_api.slang"

namespace own {

/// Ein Bildpunkt auf Wasser. Am Anfang steht darin, was die Szene sagt und die Engine gerechnet hat
struct Water {
    float3 color; // des tiefen Wassers
    float clear; // Sichttiefe in Metern
    float3 normal; // in der Welt, mit allen Wellen, Ringen und Tropfen
    float foam; // 0 bis 1, wie viel hier liegt
    float3 foam_color; // malgenommen, 1 = wie sonst
    float mirror; // 1 = spiegelt wie Wasser, 0 = gar nicht
    float3 glow; // leuchtet selbst, in der Helligkeit von `emissive`

    float depth; // Meter bis zum Grund darunter
    float3 flow; // Strömung in Metern je Sekunde
    float fall; // 0 = eben, 1 = stürzt als Wasserfall
};
}
