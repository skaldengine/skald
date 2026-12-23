// Muster ohne sichtbare Wiederholung: Die Ebene zerfällt in Sechsecke, jedes liest die Textur gedreht und verschoben an
// einer eigenen Stelle. Nach Mikkelsen, Practical Real-Time Hex-Tiling (JCGT 2022), hier mit den zwei stärksten Zellen
// statt aller drei: so teuer wie zwei gewöhnliche Lagen.
#pragma once
#include "material_layers.slang"

/// Eine Zelle: Gewicht, Drehung und Versatz ihrer Textur
struct Hex {
    float w;
    float2x2 r;
    float2 at;
};
float2 hex_hash(float2 p) {
    float3 q = frac(float3(p.xyx) * float3(.1031, .1030, .0973));
    q += dot(q, q.yzx + 33.33);
    return frac((q.xx + q.yz) * q.zy);
}
Hex hex_cell(float2 id, float w, float turn) {
    float2 h = hex_hash(id);
    float a = (h.x + h.y - 1) * PI * turn, s, c;
    sincos(a, s, c);
    Hex o;
    o.w = w;
    o.r = float2x2(c, -s, s, c);
    o.at = h * 7;
    return o;
}
/// Die zwei stärksten Zellen an dieser Stelle. `turn`: 0 = nie drehen, 1 = beliebig, für Gemauertes 0
void hex_cells(float2 uv, float turn, out Hex a, out Hex b) {
    // Schräges Gitter aus Dreiecken, etwa eine Zelle je Kachel
    float2 st = float2(uv.x - uv.y * .57735027, uv.y * 1.15470054) * 1.35;
    float2 id = floor(st), f = st - id;
    float z = 1 - f.x - f.y;
    bool up = z > 0;
    float3 w = up ? float3(z, f.y, f.x) : float3(-z, 1 - f.y, 1 - f.x);
    float2 i0 = up ? id : id + 1, i1 = up ? id + float2(0, 1) : id + float2(1, 0),
           i2 = up ? id + float2(1, 0) : id + float2(0, 1);
    // Die schwächste fällt weg. Damit das niemand sieht, wird ihr Gewicht vorher von den anderen abgezogen
    bool x = w.x <= w.y && w.x <= w.z, y = !x && w.y <= w.z;
    w -= min(w.x, min(w.y, w.z));
    // Erst wählen, dann rechnen: So steht die Zelle nur zweimal im Shader
    a = hex_cell(x ? i1 : i0, x ? w.y : w.x, turn);
    b = hex_cell(x || y ? i2 : i1, x || y ? w.z : w.y, turn);
}
Surf hex_fetch(Layer l, Hex h, float2 uv, float2 dx, float2 dy) {
    Surf s = fetch(l, mul(h.r, uv) + h.at, mul(h.r, dx), mul(h.r, dy));
    s.n.xy = mul(transpose(h.r), s.n.xy);
    return s;
}
/// parallax() in der gedrehten Ebene einer Zelle
float2 hex_deep(Layer l, Hex h, float2 uv, float2 dx, float2 dy, float3 v, float dist) {
    float2 p = mul(h.r, uv) + h.at;
    float2 q = parallax(l, p, mul(h.r, dx), mul(h.r, dy), float3(mul(h.r, v.xy), v.z), dist);
    return uv + mul(transpose(h.r), q - p);
}
/// Blaues Rauschen des Bildpunkts, setzt shade()
static float DITHER = .5;
/// Ohne Wiederholung und trotzdem nur eine Probe: Am Rand der Zellen würfelt jeder Bildpunkt, zu welcher er gehört. Das
/// Glätten über die Zeit macht daraus einen weichen Übergang
Hex hex_pick(Layer l, float2 uv) {
    Hex a, b;
    hex_cells(uv, l.hex, a, b);
    float t = smoothstep(.30, .70, b.w / max(a.w + b.w, 1e-5));
    Hex h = a;
    if (DITHER < t) h = b;
    return h;
}
/// Wie fetch(), nur ohne Wiederholung. Am Rand greifen die Zellen über die Höhe ineinander. `v`: Blick in der Ebene der
/// Textur, für die Tiefe darin
Surf hex_surf(Layer l, float2 uv, float2 dx, float2 dy, float3 v, float dist) {
    if (l.hex < 0) return fetch(l, parallax(l, uv, dx, dy, v, dist), dx, dy);
    Hex a, b;
    hex_cells(uv, l.hex, a, b);
    if (l.pom > 0 && dist < 14) {
        // Die Tiefe misst nur die stärkere Zelle
        Hex m = a;
        if (b.w > a.w) m = b;
        uv = hex_deep(l, m, uv, dx, dy, v, dist);
    }
    float wa = a.w * a.w, wb = b.w * b.w, t = wb / max(wa + wb, 1e-5);
    // Im Inneren einer Zelle genügt eine Probe
    if (t < .02) return hex_fetch(l, a, uv, dx, dy);
    if (t > .98) return hex_fetch(l, b, uv, dx, dy);
    Surf p = hex_fetch(l, a, uv, dx, dy), q = hex_fetch(l, b, uv, dx, dy);
    return mix_surf(p, q, height_blend(p.height, q.height, smoothstep(.02, .98, t), 4));
}
