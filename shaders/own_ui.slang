// Was der Shader eines Spiels an einem Stück der Oberfläche kennt. Beschrieben in docs/en/shaders.md.
#pragma once
#include "own_more.slang"

namespace own {

/// Ein Bildpunkt in dem Rechteck von `ui:shader`
struct Ui {
    float2 uv; // 0 bis 1, von links oben
    float2 at; // von links oben, in den Einheiten von `ui`
    float2 size; // Breite und Höhe des Rechtecks darin
    float4 color; // aus dem Aufruf
    float time; // Sekunden
    float pixel; // Breite eines Bildpunkts in den Einheiten von `ui`
    uint sheet;

    /// Das Bild aus dem Aufruf, von 0 bis 1. Ohne eines ist alles weiß
    float4 image(float2 uv) {
        if (sheet == 0) return 1;
        return T2[NonUniformResourceIndex(sheet)].Sample(S_LINEAR, uv);
    }
    /// Dasselbe, aber auf einer festen Stufe: 0 ist das ganze Bild, jede weitere halb so groß und weicher
    float4 image(float2 uv, float level) {
        if (sheet == 0) return 1;
        return T2[NonUniformResourceIndex(sheet)].SampleLevel(S_LINEAR, uv, level);
    }
    /// 1 innen, 0 außen, dazwischen ein Bildpunkt. d: Abstand zum Rand, innen negativ
    float cover(float d) { return saturate(.5 - d / max(pixel, 1e-6)); }
};
}
