#pragma once
#include "common.slang"

float3 to_room(Room r, float3 p) {
    float3 d = p - r.pos;
    d.xz = float2(d.x * r.turn.x - d.z * r.turn.y, d.x * r.turn.y + d.z * r.turn.x);
    return d;
}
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
float indoor_at(Scene f, float3 p) {
    float a;
    room_at(f, p, a);
    return a;
}
float3 off_walls(Room r, float3 p, float size) {
    float3 d = to_room(r, p), e = max(r.half_ - size, 0);
    d = lerp(d, clamp(d, -e, e), saturate(1.2 - r.fade / size));
    return r.pos + float3(d.x * r.turn.x + d.z * r.turn.y, d.y, d.z * r.turn.x - d.x * r.turn.y);
}
