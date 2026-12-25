// Innenräume: Kästen, in die das Licht des Himmels nicht von selbst dringt.
#pragma once
#include "common.slang"

/// Ort in den Achsen des Kastens
float3 to_room(Room r, float3 p) {
    float3 d = p - r.pos;
    d.xz = float2(d.x * r.turn.x - d.z * r.turn.y, d.x * r.turn.y + d.z * r.turn.x);
    return d;
}
/// Der Raum um einen Ort und wie sehr er drinnen liegt, 0 bis 1. Zählt nur env.indoor, ist die Nummer −1
int room_at(Scene f, float3 p, out float most) {
    View<Indirect> g = view(f.indirect);
    int won = -1;
    most = g.indoor;
    for (uint k = 0; k < g.rooms_n && most < 1; k++) {
        Room r = g.rooms[k];
        float3 q = r.half_ - abs(to_room(r, p));
        float a = r.amount * saturate(min(q.x, min(q.y, q.z)) / r.fade);
        if (a <= most) continue;
        most = a;
        won = int(k);
    }
    return won;
}
/// Wie sehr ein Ort drinnen liegt: Dorthin kommt vom Himmel nur, was Strahlen finden
float indoor_at(Scene f, float3 p) {
    float a;
    room_at(f, p, a);
    return a;
}
/// Von dünnen Wänden wegrücken, bis im Umkreis von `size` nichts mehr draußen liegt
float3 off_walls(Room r, float3 p, float size) {
    float3 d = to_room(r, p), e = max(r.half_ - size, 0);
    // Ein weicher Rand ist keine Wand
    d = lerp(d, clamp(d, -e, e), saturate(1.2 - r.fade / size));
    return r.pos + float3(d.x * r.turn.x + d.z * r.turn.y, d.y, d.z * r.turn.x - d.x * r.turn.y);
}
