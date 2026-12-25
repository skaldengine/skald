// Speicherlayouts für Durchsichtiges und Aufkleber. Gegenstück: GlassGpu und DecalGpu in gpu_types.rs
#pragma once
#include "scene_ref.slang"

/// Ob dieser Shader Glas und Aufkleber kennt. Das Licht gibt es in zwei Fassungen, siehe rt_clear.slang
#ifdef NO_CLEAR
static const bool CLEAR = false;
#else
static const bool CLEAR = true;
#endif
static const uint I_GLASS = 128; // Instance.flags: Etwas daran lässt Licht durch, die Arten stehen ab Bit 8
static const uint I_CLEAR = 64; // alles daran
static const uint M_GLASS = 1u << 14; // Material.flags: lässt Licht durch, siehe Glass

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
    uint own; // ein Shader des Spiels zeichnet ihn: 1 = mit Textur, 2 = ohne
};
static const uint WIPER = 0xffffffff; // Decal.material: ein Scheibenwischer, siehe `wiped` in glass_rain.slang

// Was davon in jedem Bild gilt, ein Stück von Frame. Anzahl der durchsichtigen Dinge in clear_world, 0 = keine;
// Bilder oder NONE: Farbe der Sonne hinter Glas, Abstand der vordersten Glasfläche; Aufkleber;
// wie viel ein Bildpunkt vom Glas statt vom Dahinter zeigt, gilt mit glass_depth;
// Welten für Strahlen: nur Durchsichtiges, nur Aufkleber
#define CLEAR_FRAME uint glass_n, glass_tint, glass_depth, decals_n; Ref<Decal> decals; uint glass_mask, tests_b; \
    Address clear_world, decal_world;
