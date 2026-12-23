// Umgebungslicht an einem Ort, ohne einen Strahl zu schicken. Jeder, der eines braucht, fragt hier.
#pragma once
#include "common.slang"
#include "volume.slang"

/// Wie sehr ein Ort drinnen liegt, 0 bis 1: Dorthin kommt vom Himmel nur, was Strahlen finden
float indoor_at(Frame* f, float3 p) {
    Indirect* g = f->indirect;
    float most = g->indoor;
    for (uint k = 0; k < g->rooms_n && most < 1; k++) {
        Room r = g->rooms[k];
        float3 d = p - r.pos;
        d.xz = float2(d.x * r.turn.x - d.z * r.turn.y, d.x * r.turn.y + d.z * r.turn.x);
        float3 q = r.half_ - abs(d);
        most = max(most, r.amount * saturate(min(q.x, min(q.y, q.z)) / r.fade));
    }
    return most;
}
/// Licht der Umgebung auf einer Fläche, als Leuchtdichte (Beleuchtung / PI)
float3 ambient_at(Frame* f, float3 p, float3 n) {
    Glow w;
    if (f->indirect->on != 0 && glow_at(f, p, n, w)) return glow_on(w, n);
    return lerp(f->ambient * .30, f->ambient, n.y * .5 + .5) * (1 - indoor_at(f, p));
}
/// Mittel aus allen Richtungen: für Tropfen, Schaum, Staub
float3 ambient_mean(Frame* f, float3 p) {
    Glow w;
    if (f->indirect->on != 0 && glow_at(f, p, 0, w)) return w.mean;
    return f->ambient * (1 - indoor_at(f, p));
}
/// Was davon im Nebel zur Kamera gestreut wird
float3 ambient_fog(Frame* f, float3 p) {
    Glow w;
    if (f->indirect->on != 0 && glow_at(f, p, 0, w)) return w.mean * .30;
    return (f->ambient * .5 / PI + f->sky_horizon * f->sky_intensity * .12) * (1 - indoor_at(f, p));
}
