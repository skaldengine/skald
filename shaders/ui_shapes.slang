// Zeichen der Oberfläche, die auch gedreht, vergrößert und im Raum scharf bleiben: Buchstabe, Bild, Strich, Kasten.
#pragma once
#include "common.slang"

/// kind: 0 Rechteck, 1 Schrift, 2 Verlauf nach unten, 3 Ring, 4 Buchstabe vom Bogen, 5 Bild, 6 Strich, 7 Kasten,
/// 8 Shader des Spiels
struct Item {
    float4 rect;
    float4 uv;
    float4 color;
    float4 color2;
    float radius;
    float soft;
    uint kind;
    float param;
    uint sheet;
    uint frame;
    float edge;
    uint own;
};
struct UiFrame {
    float3 m0;
    float3 m1;
    float3 m2;
    float alpha;
    float hide;
    float pad;
    float4 clip;
};
struct Push {
    Item* items;
    UiFrame* frames;
    Frame* f;
    float2 size;
    uint font;
    uint depth;
};

/// Farbe mit Deckkraft über eine andere legen, beide schon multipliziert
float4 over(float4 a, float4 b) { return a + b * (1 - a.a); }

/// Buchstabe. `edge`: Breite der Umrandung in Farbe 2, `soft`: Schatten, `param`: fetter, alles im Maß des Felds
float4 letter(Item i, float2 q) {
    float2 uv = lerp(i.uv.xy, i.uv.zw, q);
    float d = T2[NonUniformResourceIndex(i.sheet)].SampleLevel(S_LINEAR, uv, 0).r + i.param;
    float w = max(fwidth(d), 1e-4) * .7;
    float a = smoothstep(.5 - w, .5 + w, d) * i.color.a;
    float4 c = float4(i.color.rgb * a, a);
    if (i.edge > 0) {
        float e = smoothstep(.5 - i.edge - w, .5 - i.edge + w, d) * i.color2.a * i.color.a;
        c = over(c, float4(i.color2.rgb * e, e));
    }
    float s = smoothstep(0, .62, d);
    return over(c, float4(0, 0, 0, s * s * i.soft * i.color.a));
}

/// Abstand zum Rand eines Kastens mit runden Ecken, innen negativ
float rounded(float2 q, float2 size, float r) {
    float2 h = size * .5, p = abs(q - h) - h + r;
    return length(max(p, 0)) + min(max(p.x, p.y), 0) - r;
}

float4 picture(Item i, float2 q) {
    float2 uv = lerp(i.uv.xy, i.uv.zw, q / i.rect.zw);
    float4 c = T2[NonUniformResourceIndex(i.sheet)].Sample(S_LINEAR, uv) * i.color;
    float d = rounded(q, i.rect.zw, i.radius), w = max(fwidth(d), 1e-4) * .7;
    float a = c.a * (1 - smoothstep(-w, w, d));
    return float4(c.rgb * a, a);
}

/// Strich von uv.xy nach uv.zw, halb so breit wie `param`, Farbe läuft zu Farbe 2
float4 stroke(Item i, float2 q) {
    float2 a = i.uv.xy, b = i.uv.zw - a, p = q - a;
    float t = saturate(dot(p, b) / max(dot(b, b), 1e-6));
    float d = length(p - b * t) - i.param, w = max(fwidth(d), 1e-4) * .7;
    float4 c = lerp(i.color, i.color2, t);
    float k = c.a * (1 - smoothstep(-w, max(i.soft, w), d));
    return float4(c.rgb * k, k);
}

/// Kasten in Farbe 1 mit einem Rand der Breite `edge` in Farbe 2. `param` = 1: Farbe 1 läuft nach unten aus
float4 box(Item i, float2 q) {
    float d = rounded(q, i.rect.zw, i.radius), w = max(fwidth(d), 1e-4) * .7;
    float a = 1 - smoothstep(-w, max(i.soft, w), d);
    float inner = 1 - smoothstep(-w, w, d + i.edge);
    float4 c = i.color;
    c.a *= 1 - i.param * saturate(q.y / i.rect.w);
    c = lerp(i.color2, c, i.edge > 0 ? inner : 1);
    return float4(c.rgb, 1) * c.a * a;
}
