// Was ein Material über seinen Bildpunkt weiß, was es daraus macht, und der Arbeitsstand dazwischen.
#pragma once
#include "common.slang"

/// Ob dieser Durchgang Lack, `fabric` und weitere Lagen kennt. Fest je Einstieg (geometry_resolve.slang): Allein dass
/// der Code dasteht, kostete 0,2 ms, auch wo ihn kein Material braucht
static bool RICH = false;
/// Ob er Aufkleber und den Übergang zum Boden (`[env.contact]`) kennt. Auch fest je Einstieg: Beide
/// zusammen kosteten 1,2 ms, auch wo es keines davon gab. Wer nichts sagt, kennt sie
static bool STUCK = true;
/// Was an diesem Bildpunkt gespart wird, setzt spare(). Nicht jeder Aufrufer der Schritte rechnet ein ganzes Material
static bool SPARE_HIDDEN = false; // T_MATERIALS_HIDDEN
static bool SPARE_SIDE = false; // T_MATERIALS_SIDE
static bool SPARE_DRY = false; // T_MATERIALS_DRY
void spare(Frame* f) {
    SPARE_HIDDEN = saves(f, T_MATERIALS_HIDDEN);
    SPARE_SIDE = saves(f, T_MATERIALS_SIDE);
    SPARE_DRY = saves(f, T_MATERIALS_DRY);
}
/// Alles, was ein Material über seinen Pixel wissen muss
struct VOut {
    float2 pixel;
    float3 world, dwx, dwy; // Ort und sein Zuwachs je Pixel
    float3 place; // Ort für Texturen und Rauschen, siehe Frame.origin
    float3 local, dlx, dly; // dasselbe im Modell
    float2 uv, dux, duy;
    float3 geo, normal;
    float4 tangent;
    float4 color;
    float bend; // Krümmung im Modell, 1/m: groß an Kanten, unter 0 in Kehlen
    float3 shift; // Weg seit dem letzten Bild
    float3 rest, rest_t; // Normale im Ruhezustand: wählt bei Figuren die Projektionsachsen
    uint2 ids;
};

/// Oberfläche an einer Stelle: Farbe, Höhe im Relief, Normale, Verdeckung, Rauheit, Metall und freie Maske
struct Surf {
    float3 base;
    float height;
    float3 n;
    float ao, rough, metal, mask;
};

/// Arbeitsstand, den die Schritte eines Materials weiterreichen
struct Work {
    Frame* f;
    Instance* i;
    Material m;
    float3 n, t, b; // Fläche: Normale und Tangenten
    float3 view; // zur Kamera
    float dist;
    float bias; // schärfere Texturen beim Hochskalieren
    float3 wx, wy; // Zuwachs je Pixel für Texturen: Welt, Modell, UV
    float3 lx, ly;
    float2 ux, uy;
    Surf s;
    float3 emissive;
    float3 geo; // geometrische Normale fürs Licht, bei Haut und Haar anders belegt, siehe face.slang
    float sparkle, sss, special;
    float snowed; // so viel davon hat schon der Schnee bedeckt
};

struct GOut {
    float4 albedo; // rgb, Verdeckung
    float4 normal; // Oktaeder
    float4 material; // Rauheit, Metall, Durchscheinen, Sonderform
    float2 motion;
    float4 emissive;
};

/// Bis hierhin lohnt ein Relief dieser Höhe: Dann ist es im Bild noch zwei Pixel hoch
float relief_end(Frame* f, float height) { return min(height * f->lod_px * .5, 45); }
/// 1 = volles Relief, 0 = flach
float relief_fade(Frame* f, float height, float dist) {
    float end = relief_end(f, height);
    return smoothstep(end, end * .55, dist);
}
