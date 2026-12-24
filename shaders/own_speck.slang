// Ein Teilchen, das ein Rechenschritt des Spiels bewegt, siehe `specks` in docs/en/shaders.md. Den Einstieg schreibt
// crates/skald-render/src/own/text.rs dazu.
#pragma once
#include "own_api.slang"

namespace own {

/// Ein Teilchen in diesem Bild. Bis `random` steht fest, was es ist, danach sagt das Spiel, was zu sehen ist
struct Speck {
    int id; // ab 0, zugleich seine Spalte im Speicher
    int count;
    float time; // Sekunden
    float3 eye; // Ort der Kamera
    float random; // 0 bis 1, bei jedem anders und immer gleich

    float3 pos; // in der Welt, in Metern
    float size; // halbe Breite in Metern, 0 = nicht da
    float4 color; // Licht, das dazukommt, und in a, wie viel es verdeckt
    float3 trail; // so weit reicht es von pos aus nach hinten, in Metern
    float soft; // 0 Scheibe mit scharfem Rand, 1 weicher Schein

    Grid was;

    /// Was der Schritt für dieses Teilchen gerechnet hat, je Zeile vier Zahlen
    float4 row(int y = 0) { return was.cell(int2(id, y)); }
};
}
