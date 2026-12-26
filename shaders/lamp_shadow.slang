#pragma once
#include "sun_shadow.slang"

float lamp_open(Scene f, uint lamp, float3 p, float3 n) {
    if (!given(f.shades)) return 1;
    uint at = view(f.shades).of_lamp[lamp];
    if (at == 0) return 1;
    LampMap m = view(f.shades).lamps[at - 1];
    float3 q = p - m.pos, x = m.side, y = m.up, z = m.dir;
    float texel = 2 * m.open / m.size;
    if (dot(n, q) > 0) n = -n;
    q += n * (length(q) * texel * 1.2);
    uint id = m.one;
    if (id == NONE) {
        float3 a = float3(dot(q, m.side), dot(q, m.up), dot(q, m.dir)), b = abs(a);
        if (b.x >= max(b.y, b.z)) {
            id = m.faces[a.x > 0 ? 0 : 1];
            x = m.up;
            y = m.dir;
            z = a.x > 0 ? m.side : -m.side;
        } else if (b.y >= b.z) {
            id = m.faces[a.y > 0 ? 2 : 3];
            x = m.dir;
            y = m.side;
            z = a.y > 0 ? m.up : -m.up;
        } else {
            id = m.faces[a.z > 0 ? 4 : 5];
            z = a.z > 0 ? m.dir : -m.dir;
        }
    }
    float d = dot(q, z);
    if (id == NONE || d <= m.near) return 1;
    float2 spot = float2(dot(q, x), dot(q, y)) / (d * m.open);
    if (any(abs(spot) >= 1)) return 1;
    float c = min(dot(n, q), -.1 * length(q));
    MapSpot s;
    s.size = m.size;
    s.at = (spot * .5 + .5) * m.size;
    s.z = m.near / d * (1 + texel * .5);
    s.tilt = float2(dot(n, x), dot(n, y)) * (m.near * texel / c);
    s.still = id;
    s.moving = NONE;
    return even_edge(s);
}
