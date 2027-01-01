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
    float hex;
    float relief;
    float bump_far;
};
struct Material {
    Layer a, b;
    Layer c;
    float3 emissive;
    uint flags;
    float3 mean;
    float mean_rough;
    float mean_metal;
    float sss;
    float folds;
    float sparkle;
    float blend_sharp;
    float snow_scale;
    float glow_mask;
    float wear;
    float moss;
    float contact;
    float vary;
    uint stack, stack_n;
    float relief;
    float pane;
    float rain;
    float ends;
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
static const uint M_METRES = 1u << 17;
static const uint M_MOUNTAIN = 2048;
static const uint M_CUT = 4096;
static const uint M_EVERGREEN = 8192;
static const uint M_OWN = 1u << 30;
static const uint M_PIERCED = 1u << 29;
static const uint M_RICH = 1u << 16;
static const uint M_GROOM = 1u << 15;
static const uint M_FUR = 1u << 19;
static const uint M_STICKER = 1u << 18;
static const uint M_BARE = 1u << 31;
bool painted_whole(uint flags) { return (flags & (M_BARE | M_PLAIN)) == M_BARE; }
static const float LEAF = .45;
