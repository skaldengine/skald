// Was beide Schritte des Entrauschens teilen: Daten vom Programm.
#pragma once
#include "common.slang"

struct Push {
    Frame* f;
    uint depth, normal, material, motion, prev_depth, prev_normal;
    uint in_diff, in_spec, in_sun; // verrauscht
    uint hist_diff, hist_spec, hist_sun; // letzter Frame
    uint hist_len;
    uint out_diff, out_spec, out_sun, out_len;
    uint step;
};
[[vk::push_constant]] Push pc;

Texture2D<float4> tx(uint i) { return T2[i]; }

/// Was jeder Bildpunkt von seiner Umgebung liest, liest die Kachel einmal gemeinsam: 8 × 8 Punkte und zwei ringsum
static const int TILE = 12;
/// Zwei Werte aus einem Bild mit halber Genauigkeit in einem Wort, ohne Verlust
uint two(float2 v) { return f32tof16(v.x) | f32tof16(v.y) << 16; }
float2 both(uint v) { return float2(f16tof32(v & 0xffff), f16tof32(v >> 16)); }
/// Ort des n-ten Punkts einer Kachel im Bild, am Rand der nächste gültige
int2 tile_at(Frame* f, uint2 tile, uint n) {
    int2 q = int2(tile) * 8 - 2 + int2(n % TILE, n / TILE);
    return clamp(q, int2(0), int2(f->res) - 1);
}
/// Platz eines Nachbarn in der Kachel. id: Punkt in der Gruppe, o: höchstens zwei Punkte weit
uint tile_slot(uint2 id, int2 o) {
    int2 q = int2(id) + 2 + o;
    return uint(q.y * TILE + q.x);
}

/// Abstand von Bildpunkten zu einer Ebene, ohne den Umweg über ihren Ort
struct Plane {
    float4 d, w;
};
/// Ebene durch p mit Normale n. m: vom Bild in die Welt
Plane plane_of(float4x4 m, float3 n, float3 p) {
    Plane e;
    e.d = mul(float4(n, -dot(n, p)), m);
    e.w = m[3];
    return e;
}
/// uv und z: Stelle im Bild und Wert aus dem Tiefenbild
float off_plane(Plane e, float2 uv, float z) {
    float4 q = float4(uv * 2 - 1, max(z, 1e-7), 1);
    return abs(dot(e.d, q) / dot(e.w, q));
}

/// Was außer der Länge des Verlaufs gemerkt wird: kurzes Mittel der Helligkeit (16 Bit) und Streuung der Strahlen
/// (8 Bit, deshalb mit r zufällig gerundet), beides als Logarithmus
float4 pack_memory(float n, float brief, float spread, float r) {
    uint b = uint(saturate((log2(max(brief, 1.6e-5)) + 16) / 32) * 65535 + .5);
    float s = floor(saturate((log2(max(spread, 1e-9)) + 30) / 60) * 255 + r) / 255;
    return float4(n / 255, float(b >> 8) / 255, float(b & 255) / 255, s);
}
float brief_stops(float4 m) { return (round(m.y * 255) * 256 + round(m.z * 255)) / 65535 * 32 - 16; }
float spread_stops(float4 m) { return m.w * 60 - 30; }
