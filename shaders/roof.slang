// Schutz vor Regen und Schnee: die höchste Fläche über jedem Ort, in Richtung des fallenden Regens gesehen.
// Zwei Karten, nah und fern, liegen als endlose Kacheln in der Welt und wandern mit der Kamera.
#pragma once
#include "common.slang"

/// Entlang des Regens auf die Ebene y = 0 geschoben, und zurück
float2 roof_plane(Air* a, float3 p) { return p.xz - a->rain_dir.xz / a->rain_dir.y * p.y; }
float3 roof_place(Air* a, float2 q, float y) {
    float2 s = a->rain_dir.xz / a->rain_dir.y * y;
    return float3(q.x + s.x, y, q.y + s.y);
}
/// Wie viel eine Karte dieser Kante an der Stelle q zählt. Sie wandert mit der Kamera: An ihrem Rand läuft sie aus,
/// sonst liefe dort eine Kante über den Boden mit
float roof_share(Frame* f, float2 q, float size) {
    float2 d = abs(q - roof_plane(f->air, f->cam));
    return smoothstep(size * .47, size * .41, max(d.x, d.y));
}
/// Höhe der obersten Fläche an der Stelle q der Ebene
float roof_top(Air* a, float2 q) { return T2[a->roof].SampleLevel(S_REPEAT, q / a->roof_size, 0).x; }

float roof_open(Air* a, float2 q, float y, bool near) {
    float size = near ? a->roof_size : a->roof_far_size, slack = near ? .16 : 1.6;
    uint id = near ? a->roof : a->roof_far;
    float2 u = q / size, r = frac(u * tex_size(id) - .5);
    float4 h = T2[NonUniformResourceIndex(id)].GatherRed(S_REPEAT, u);
    float4 o = 1 - smoothstep(slack, slack * 2.6, h - y);
    return lerp(lerp(o.w, o.z, r.x), lerp(o.x, o.y, r.x), r.y);
}
/// 1 = freier Himmel, 0 = etwas liegt darüber
float open_sky(Frame* f, float3 p) {
    Air* a = f->air;
    float2 q = roof_plane(a, p);
    float near = roof_share(f, q, a->roof_size), o = 1;
    if (near < 1) {
        float far = roof_share(f, q, a->roof_far_size);
        if (far <= 0) return 1;
        o = lerp(1, roof_open(a, q, p.y, false), far);
    }
    return near > 0 ? lerp(o, roof_open(a, q, p.y, true), near) : o;
}
