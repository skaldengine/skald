// Materialien, wie sie in der Tabelle auf der Karte stehen. Gegenstück: `MaterialGpu` in
// crates/skald-render/src/gpu_types.rs, die Schalter in crates/skald-render/src/res/material.rs
#pragma once
#include "common_clear.slang"
#include "paint_types.slang"

struct Layer {
    uint base, norm, orm;
    float tile;
    float4 tint;
    float rough;
    float metal;
    float bump;
    float pom;
    float hex; // Muster ohne Wiederholung: -1 aus, 0 nur versetzt, 1 auch gedreht
    float relief; // so weit steht die Fläche heraus, in Metern
    float bump_far; // ab hier ist `bump` verschwunden, in Metern, 0 = nie
};
struct Material {
    Layer a, b;
    Layer c; // nur Gelände: Fels an Steilhängen, tile 0 = keiner
    float3 emissive;
    uint flags;
    float3 mean; // mittlere Farbe für Raytracing
    float mean_rough;
    float mean_metal;
    float sss;
    float folds; // Knitterfalten im Stoff
    float sparkle;
    float blend_sharp;
    float snow_scale;
    float glow_mask;
    float wear; // Schmutz, Wasserläufe, abgeriebene Kanten
    float moss; // Moos und Flechten
    float contact; // wie sehr der Boden an ihm hochkriecht, siehe material_contact.slang
    float vary; // wie verschieden Dinge aus demselben Material aussehen
    uint stack, stack_n; // weitere Lagen: erste Zeile in der Materialtabelle und wie viele
    float relief; // höchste Stelle aller Lagen
    float pane; // so viel Licht kommt von der anderen Seite durch, siehe pane_kind.slang
    Glass glass;
    Paint paint;
};
static const uint M_UV_A = 1;
static const uint M_UV_B = 2;
static const uint M_LAYER_B = 4;
static const uint M_TWO_SIDED = 8;
static const uint M_TERRAIN = 16;
static const uint M_RUNES = 32;
static const uint M_GEM = 64;
static const uint M_NO_SNOW = 128;
static const uint M_CLOTH = 256;
static const uint M_EMBER = 512;
static const uint M_GRAIN = 1024;
static const uint M_MOUNTAIN = 2048;
static const uint M_CUT = 4096; // Blatt: Deckkraft statt Höhe im Alphakanal, Licht scheint durch
static const uint M_EVERGREEN = 8192; // färbt sich im Herbst nicht
static const uint M_OWN = 1u << 30; // Shader des Spiels
static const uint M_PIERCED = 1u << 29; // der macht Löcher
static const uint M_RICH = 1u << 16; // das rechnet nur der größere Durchgang, siehe SPLIT
static const uint M_GROOM = 1u << 15; // Haare wachsen darauf, siehe material_groom.slang
static const uint M_FUR = 1u << 19; // Haare: Emission trägt dann die Richtung der Strähne
static const float LEAF = .45; // Kennung im vierten Materialkanal
