// Autolack im Material, siehe material_paint.slang. Gegenstück: crates/skald-render/src/res/paint.rs
#pragma once

/// Autolack, gilt mit M_PAINT. Die Farbe steht in Lage a
struct Paint {
    float3 flip; // Farbe im Streifblick, geteilt durch die von vorn
    float metal;
    float rough;
    float coat_rough;
    float flakes;
    float flake_size;
    float peel;
};
static const uint M_PAINT = 1u << 25; // Autolack
static const uint M_PLAIN = 1u << 26; // Lage a hat keine Texturen, nur Farbe
