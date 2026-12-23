// Rechenhilfen ohne Zugriff auf Daten: gepackte Richtungen und Farben, Matrizen, Tangenten.
#pragma once

static const float PI = 3.14159265;
/// Fast das Größte, was ein Bild in halber Genauigkeit fasst. Darüber stünde dort Unendlich, und im Verlauf bliebe es
static const float F16_MOST = 6e4;

float sq(float x) { return x * x; }
/// Himmelsrichtung im Bogenmaß. Senkrecht nach oben gibt es keine, dort dürfte atan2 alles liefern, auch NaN
float azimuth(float3 d) { return any(d.xz != 0) ? atan2(d.z, d.x) : 0; }
/// Helligkeit
float lum(float3 c) { return dot(c, float3(.2126, .7152, .0722)); }
/// Richtung als zwei Zahlen (Oktaeder) und zurück
float2 oct_enc(float3 n) {
    n /= abs(n.x) + abs(n.y) + abs(n.z);
    return n.z >= 0 ? n.xy : (1 - abs(n.yx)) * select(n.xy >= 0, float2(1), float2(-1));
}
float3 oct_dec(float2 e) {
    float3 n = float3(e, 1 - abs(e.x) - abs(e.y));
    float t = saturate(-n.z);
    n.xy += select(n.xy >= 0, float2(-t), float2(t));
    return normalize(n);
}
/// Dasselbe in 32 Bit
float3 unpack_n(uint p) { return oct_dec(float2(p & 0xffff, p >> 16) / 65535.0 * 2 - 1); }
uint pack_n(float3 n) {
    uint2 e = uint2(round((oct_enc(n) * .5 + .5) * 65535.0));
    return e.x | e.y << 16;
}
/// Vier Bytes als Zahlen von 0 bis 1
float4 unpack_u8(uint c) { return float4(c & 255, c >> 8 & 255, c >> 16 & 255, c >> 24) / 255.0; }
/// Punkt mit drei Matrixzeilen bewegen
float3 xform(float4 a, float4 b, float4 c, float3 p) {
    float4 q = float4(p, 1);
    return float3(dot(a, q), dot(b, q), dot(c, q));
}
/// Normale mitdrehen
float3 xform_n(float4 a, float4 b, float4 c, float3 n) {
    // Kofaktormatrix: richtig auch bei ungleichmäßiger Skalierung
    float3 r0 = cross(b.xyz, c.xyz), r1 = cross(c.xyz, a.xyz), r2 = cross(a.xyz, b.xyz);
    return normalize(float3(dot(r0, n), dot(r1, n), dot(r2, n)));
}
/// Zwei Achsen senkrecht zu n
void basis(float3 n, out float3 t, out float3 b) {
    float s = n.z >= 0 ? 1.0 : -1.0, a = -1 / (s + n.z), c = n.x * n.y * a;
    t = float3(1 + s * n.x * n.x * a, s * c, -s * n.x);
    b = float3(c, s + n.y * n.y * a, -n.y);
}
