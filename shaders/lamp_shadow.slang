#pragma once
#include "sun_shadow.slang"

static float LAMP_TURN = 0;
static const uint LAMP_FACES = 7;
static const float LAMP_SEARCH = 1.5, LAMP_SOFT = 2.5, LAMP_WIDEST = 16;

float half_shadow(MapSpot s, float wide, float most) {
    float2 way = in_the_way(s, most, LAMP_TURN);
    if (way.x <= 0) return 1;
    if (way.x >= 20) return 0;
    float soft = clamp((way.y - s.z) * wide, LAMP_SOFT, most), open = 0;
    for (uint k = 0; k < 8; k++) open += one_texel(s, on_map(s, s.at + around_spot(k, 8, LAMP_TURN) * soft));
    return open / 8;
}
float lamp_open(Scene f, uint lamp, float3 p, float3 n) {
    if (!given(f.shades)) return 1;
    View<Shades> all = view(f.shades);
    uint at = all.of_lamp[lamp];
    if (at == 0) return 1;
    LampMap m = all.lamps[at - 1];
    uint first = (at - 1) * LAMP_FACES, face = 6;
    float3 q = p - m.pos, x = m.side, y = m.up, z = m.dir;
    bool cube = all.faces[first + 6].map == NONE;
    if (cube) {
        float3 a = float3(dot(q, m.side), dot(q, m.up), dot(q, m.dir)), b = abs(a);
        if (b.x >= max(b.y, b.z)) {
            face = a.x > 0 ? 0 : 1;
            x = m.up;
            y = m.dir;
            z = a.x > 0 ? m.side : -m.side;
        } else if (b.y >= b.z) {
            face = a.y > 0 ? 2 : 3;
            x = m.dir;
            y = m.side;
            z = a.y > 0 ? m.up : -m.up;
        } else {
            face = a.z > 0 ? 4 : 5;
            z = a.z > 0 ? m.dir : -m.dir;
        }
    }
    LampFace seen = all.faces[first + face];
    if (seen.map == NONE) return 1;
    q = p - seen.pos;
    float texel = 2 * m.open / m.size;
    if (dot(n, q) > 0) n = -n;
    q += n * (length(q) * texel * 1.2);
    float d = dot(q, z);
    if (d <= m.near) return 1;
    float2 spot = float2(dot(q, x), dot(q, y)) / (d * m.open);
    if (!cube && any(abs(spot) >= 1)) return 1;
    float c = min(dot(n, q), -.1 * length(q));
    MapSpot s;
    s.size = m.size;
    s.at = (clamp(spot, -1, 1) * .5 + .5) * m.size;
    s.z = m.near / d * (1 + texel * .5);
    s.tilt = float2(dot(n, x), dot(n, y)) * (m.near * texel / c);
    s.still = seen.map;
    s.moving = NONE;
    float most = min(m.wide * s.z * LAMP_SEARCH, LAMP_WIDEST);
    return most > LAMP_SOFT && !cut(f, 18) ? half_shadow(s, m.wide, most) : even_edge(s);
}
