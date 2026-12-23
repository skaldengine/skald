// Speicherlayouts für Durchsichtiges und Aufkleber. Gegenstück: GlassGpu und DecalGpu in gpu_types.rs
#pragma once

/// Durchsichtiges. kind: 0 nichts davon, 1 Körper, 2 Scheibe, 4 Schleier. Bedeutung der Werte: res/glass.rs
struct Glass {
    float3 absorb;
    uint kind;
    float3 haze_color;
    float haze;
    float ior, rough, dispersion, thick;
    float dirt, scratches, flaws, flaw_size;
    float wavy, scale, opacity, rim;
    float rim_power, soft, edge, distort;
    float3 flow;
    float ragged;
    uint add, pattern, bounces, textured;
};
static const uint G_SOLID = 1;
static const uint G_PANE = 2;
static const uint G_VEIL = 4;

/// Aufkleber: ein Quader, der seine Oberfläche auf alles legt, was in ihm liegt. Strahlen in decal_world finden ihn
struct Decal {
    float4 m0, m1, m2; // Welt oder Modell → Quader, −1 bis 1. Die Farbe kommt von +z
    float4 uv; // Ausschnitt der Textur
    float3 tint;
    uint material;
    float alpha;
    float color, normal, rough, metal; // wie stark sie die Fläche ersetzen
    float wet;
    float glow;
    float angle; // Kosinus, ab dem schräge Flächen frei bleiben
    float edge, ragged;
    float born, ends, fade_in, fade;
    float seed;
    uint pad;
};
