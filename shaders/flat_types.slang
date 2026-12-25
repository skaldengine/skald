// Daten und Bindungen der 2D-Seite. Gegenstücke in Rust: crates/skald-render/src/view/flat.rs und frame/flat/.
// Bewusst ohne common.slang: 2D braucht keine Strahlen und läuft auch auf Karten, die keine können.
#pragma once
#include "math.slang"

[[vk::binding(0, 0)]] Texture2D<float4> T2[];
[[vk::binding(1, 0)]] WTexture2D<float4> RW[];
[[vk::binding(2, 0)]] SamplerState SMP[];
#include "image_access.slang"
#define S_LINEAR SMP[1]
#define S_POINT SMP[2]

struct Sprite {
    float2 pos, ax, ay;
    float4 uv, cell, tint;
    uint color, normal, glow, layer, flags;
    float glow_power, lit, dissolve, sway, seed;
    uint flash, outline;
    float outline_width, gloss;
};
static const uint S_REPEAT = 1, S_PLAIN = 2, S_DOT = 4, S_ADD = 8, S_MIRROR = 16, NONE = 0xffffffff;

struct Layer {
    float4 tint;
    float haze, blur;
    /// 1: zieht mit dem Spiel mit und leuchtet in ihm
    float ground;
    /// So weit schwanken Spiegelbilder, in Metern
    float ripple;
};
struct Glim {
    float3 pos;
    float range;
    float3 color;
    float radius;
    float2 dir, cone;
    uint flags;
    float air;
};
static const uint G_SHADOW = 1, G_SUN = 2;
/// Richtungen je Lampe, in denen der Abstand zum nächsten Hindernis bekannt ist
static const uint RAYS = 2048;

/// Was für das ganze Bild gilt
struct Flat {
    /// Halbe sichtbare Fläche in Metern, mit Rand
    float2 half_size;
    /// Größe des gezeichneten Bildes in Punkten
    float2 size;
    float texels, time;
    uint pixel, lit;
    float3 ambient;
    float soak;
    float3 haze;
    float air;
    /// Licht von vorn, von links nach rechts, von unten nach oben, und was fest ist
    uint l0, lx, ly, mask;
    float bounce;
    uint steps, around, count;
    float4 back[4];
    /// Punkt des Rasters der Welt, auf dem die linke obere Ecke des Bildes liegt
    float2 origin;
    /// Größe des Bildes, in dem Leuchtendes gesammelt wird
    float2 halo;
    /// Nur beim Sammeln von Leuchtendem: So weit rückt dafür alles, damit sein Raster in der Welt liegt, in Metern und
    /// als Anteil des Bildes
    float2 nudge, slide;
};
/// Gerader oder ungerader Punkt der Welt, für Streumuster aus zwei Werten. Nach dem Bildschirm gezählt, wechselten sie
/// mit jedem Punkt, um den die Kamera weiterrückt. at: Punkt des Bildes
bool odd_at(Flat* f, float2 at) {
    int2 p = int2(floor(at + f->origin));
    return (p.x + p.y & 1) != 0;
}
/// Von der Mitte aus in Metern nach Bildkoordinaten von 0 bis 1
float2 flat_uv(Flat* f, float2 p) { return p / f->half_size * float2(.5, -.5) + .5; }
float2 flat_pos(Flat* f, float2 uv) { return (uv - .5) * float2(2, -2) * f->half_size; }

float4 rgba8(uint c) { return float4(c & 255, c >> 8 & 255, c >> 16 & 255, c >> 24) / 255.0; }
float hash12(float2 p) {
    float3 q = frac(float3(p.xyx) * .1031);
    q += dot(q, q.yzx + 33.33);
    return frac((q.x + q.y) * q.z);
}
float value2(float2 p) {
    float2 i = floor(p), f = frac(p);
    f = f * f * (3 - 2 * f);
    return lerp(lerp(hash12(i), hash12(i + float2(1, 0)), f.x),
        lerp(hash12(i + float2(0, 1)), hash12(i + 1), f.x), f.y);
}
