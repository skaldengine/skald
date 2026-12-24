// AMD FidelityFX Super Resolution 3.1.4, für Skald nach Slang übertragen: Daten vom Programm und Rechenhilfen.
// Copyright (C) 2024 Advanced Micro Devices, Inc. MIT License, voller Text in docs/licences/fidelityfx.txt
#pragma once
#include "common.slang"
#include "math.slang"

/// Was das Verfahren von Bild zu Bild weiß
struct Info {
    float2 jitter_old;
    float phases; // Länge der Versatzfolge
    float first; // 1 = noch kein Verlauf
};
struct Push {
    Frame* f;
    Info* i;
    uint* recon; // je Bildpunkt die vorderste Tiefe, zurückgerechnet auf das letzte Bild
    float* expo;
    uint src[12];
    uint dst[6];
};
[[vk::push_constant]] Push pc;

static const float FP16_MIN = 6.10e-05, FP16_MAX = 65504, FP32_MIN = 1.1755e-38;
/// Schwellen und Gewichte des Originals
static const float SPLAT_MIN = FP16_MIN * 10;
static const float LANCZOS_FRAME = .74 / 16;

float2 render() { return pc.f->res; }
float2 output() { return pc.f->out_res; }
float2 jit() { return pc.f->jitter; }
float exposure() { return max(pc.f->exposure * max(pc.expo[0], .05), 1e-4); }
/// Entfernung in Metern. Der Himmel liegt unendlich weit
float meters(float z) { return min(pc.f->near / max(z, 1e-9), 1e9); }
float speed4k(float2 mv) { return length(mv * float2(3840, 2160)); }
bool inside(float2 uv) { return all(uv >= 0) && all(uv <= 1); }
bool on_screen(int2 p, int2 s) { return all(uint2(p) < uint2(s)); }
int2 clamp_px(int2 p, int2 s) { return clamp(p, int2(0), s - 1); }
float ratio(float a, float b, float zero) {
    float m = max(a, b);
    return m != 0 ? min(a, b) / m : zero;
}
float3 to_ycc(float3 c) {
    return float3(dot(c, float3(.25, .5, .25)), dot(c, float3(.5, 0, -.5)), dot(c, float3(-.25, .5, -.25)));
}
float3 to_rgb(float3 c) { return float3(c.x + c.y - c.z, c.x + c.z, c.x - c.y - c.z); }
float3 press(float3 c) { return c / (max(max(0, c.r), max(c.g, c.b)) + 1); }
float3 unpress(float3 c) { return c / max(FP16_MIN, 1 - max(c.r, max(c.g, c.b))); }

/// Eine Kachel von 8 x 8 Punkten und ein Rand von einem ringsum. `at`: Punkt in der Kachel
static const uint RIM = 10;
uint rim_at(int2 at) { return uint(at.y + 1) * RIM + uint(at.x + 1); }
/// Stelle im Bild, die zu einem Platz darin gehört
int2 rim_px(uint2 tile, uint k) { return int2(tile * 8) + int2(k % RIM, k / RIM) - 1; }

/// Vier Nachbarn einer Stelle mit ihren Anteilen
struct Four {
    int2 base;
    float4 w;
};
Four four(float2 uv, float2 size) {
    float2 p = uv * size - .5, k = frac(p);
    Four r;
    r.base = int2(floor(p));
    r.w = float4((1 - k.x) * (1 - k.y), k.x * (1 - k.y), (1 - k.x) * k.y, k.x * k.y);
    return r;
}
static const int2 CORNER[4] = { int2(0, 0), int2(1, 0), int2(0, 1), int2(1, 1) };
/// Kleinste Bewegungen zählen nicht, sonst flimmert die Zuordnung
float2 steady(float2 mv, float m) { return speed4k(mv) > lerp(.25, .75, saturate(m / 100)) ? mv : 0; }
/// Pixel der Ausgabe, in den ein Bildpunkt der Renderauflösung ohne Versatz fällt
int2 to_output(int2 p) { return int2(floor((float2(p) + .5 - jit()) / render() * output())); }
