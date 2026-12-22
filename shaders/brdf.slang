// Wie eine Fläche Licht zurückwirft: Verteilung, Abschattung, Fresnel und Zufallsrichtungen dazu.
#pragma once
#include "math.slang"

/// Zufallsrichtung um n, nach oben hin häufiger
float3 cosine_dir(float3 n, float2 u) {
    float3 t, b;
    basis(n, t, b);
    float r = sqrt(u.x), a = 2 * PI * u.y;
    return normalize(t * r * cos(a) + b * r * sin(a) + n * sqrt(max(0, 1 - u.x)));
}
/// GGX: wie viele Mikroflächen in Richtung h zeigen
float d_ggx(float nh, float a) {
    float a2 = a * a, d = nh * nh * (a2 - 1) + 1;
    return a2 / max(PI * d * d, 1e-9);
}
/// Gegenseitige Abschattung der Mikroflächen, schon durch 4·nl·nv geteilt
float v_smith(float nv, float nl, float a) {
    float a2 = a * a;
    return .5 / max(nl * sqrt(nv * nv * (1 - a2) + a2) + nv * sqrt(nl * nl * (1 - a2) + a2), 1e-6);
}
/// Fresnel: flach getroffen spiegelt alles
float3 f_schlick(float3 f0, float c) {
    float k = pow(saturate(1 - c), 5);
    return f0 + (max(f0, float3(.9)) - f0) * k * saturate(50 * f0.g);
}
/// Integrierte Spiegelung (Karis, Mobile-Näherung)
float3 env_brdf(float3 f0, float rough, float nv) {
    float4 r = rough * float4(-1, -.0275, -.572, .022) + float4(1, .0425, 1.04, -.04);
    float a = min(r.x * r.x, exp2(-9.28 * nv)) * r.x + r.y;
    float2 ab = float2(-1.04, 1.04) * a + r.zw;
    return f0 * ab.x + ab.y * saturate(50 * f0.g);
}
/// Sichtbare Normalen für Spiegelstrahlen (Heitz)
float3 sample_vndf(float3 v, float a, float2 u) {
    float3 vh = normalize(float3(a * v.xy, v.z));
    float l = dot(vh.xy, vh.xy);
    float3 t1 = l > 0 ? float3(-vh.y, vh.x, 0) / sqrt(l) : float3(1, 0, 0), t2 = cross(vh, t1);
    float r = sqrt(u.x), phi = 2 * PI * u.y, x = r * cos(phi), y = r * sin(phi), s = .5 * (1 + vh.z);
    y = (1 - s) * sqrt(max(0, 1 - x * x)) + s * y;
    float3 n = x * t1 + y * t2 + sqrt(max(0, 1 - x * x - y * y)) * vh;
    return normalize(float3(a * n.xy, max(0, n.z)));
}
