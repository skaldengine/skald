#pragma once
#include "common.slang"
#include "math.slang"
#include "rooms.slang"

static const float SHADOW_SEARCH = 25;
static const float SHADOW_WIDEST = 9;
static const float SHADOW_EVEN = 2.5;

struct MapSpot {
    float2 at;
    float z;
    float2 tilt;
    float size;
    uint still;
    uint moving;
};

float4 closest_to_sun(MapSpot s, float2 at) {
    float4 z = shadow_map(s.still).GatherRed(S_POINT, at / s.size);
    if (s.moving != NONE) z = max(z, shadow_map(s.moving).GatherRed(S_POINT, at / s.size));
    return z;
}
float4 reaches(MapSpot s, float2 from, float4 closer) {
    float2 a = from - s.at;
    float4 z = s.z + s.tilt.x * (a.x + float4(-.5, .5, .5, -.5)) + s.tilt.y * (a.y + float4(.5, .5, -.5, -.5));
    return step(closer, z);
}

float four_texels(MapSpot s, float2 at, float2 x, float2 y) {
    float4 l = reaches(s, at, closest_to_sun(s, at));
    return y.x * (l.w * x.x + l.z * x.y) + y.y * (l.x * x.x + l.y * x.y);
}
float even_edge(MapSpot s) {
    float2 b = floor(s.at - .5), f = s.at - .5 - b, a = b - 1, c = b + 3;
    b += 1;
    float2 x = float2(1 - f.x, 1), y = float2(1 - f.y, 1), z = float2(1, f.x), w = float2(1, f.y), one = float2(1);
    float open = four_texels(s, a, x, y) + four_texels(s, float2(c.x, a.y), z, y) + four_texels(s, b, one, one)
        + four_texels(s, float2(a.x, c.y), x, w) + four_texels(s, c, z, w);
    if (open < .001) return 0;
    if (open > 12.999) return 1;
    open += four_texels(s, float2(b.x, a.y), one, y) + four_texels(s, float2(a.x, b.y), x, one)
        + four_texels(s, float2(c.x, b.y), z, one) + four_texels(s, float2(b.x, c.y), one, w);
    return open / 25;
}

float2 around_spot(uint k, float count, float turn) {
    float a = float(k) * 2.39996323 + turn;
    return float2(cos(a), sin(a)) * sqrt((float(k) + .5) / count);
}
float one_texel(MapSpot s, float2 at) {
    float2 base = floor(at - .5), f = at - .5 - base;
    return four_texels(s, base + 1, float2(1 - f.x, f.x), float2(1 - f.y, f.y));
}
float turn_at(Scene f, float2 px) {
    float2 at = px + 5.588238 * float(f.number % 8);
    return frac(52.9829189 * frac(dot(at, float2(.06711056, .00583715)))) * 2 * PI;
}
float growing_edge(Scene f, MapSpot s, float metres, float texel, float2 px) {
    float turn = turn_at(f, px);
    float wide = clamp(f.sun_radius * SHADOW_SEARCH / texel, 1.5, SHADOW_WIDEST), n = 0, sum = 0;
    for (uint k = 0; k < 6; k++) {
        float2 at = floor(s.at + around_spot(k, 6, turn) * wide + .5);
        float4 z = closest_to_sun(s, at), hides = 1 - reaches(s, at, z);
        n += dot(hides, float4(1));
        sum += dot(hides, z);
    }
    if (n <= 0) return 1;
    if (n >= 24) return 0;
    float soft = clamp((sum / n - s.z) * metres * f.sun_radius / texel, 1.2, SHADOW_WIDEST), open = 0;
    for (uint k = 0; k < 10; k++) open += one_texel(s, s.at + around_spot(k, 10, turn) * soft);
    return open / 10;
}

float2 on_map(MapSpot s, float2 at) { return clamp(at, 2, s.size - 2); }
float2 in_the_way(MapSpot s, float most, float turn) {
    float n = 0, sum = 0;
    for (uint k = 0; k < 5; k++) {
        float a = turn + float(k) * 2.39996323;
        float2 at = floor(on_map(s, s.at + float2(cos(a), sin(a)) * sqrt(float(k) / 5) * most) + .5);
        float4 z = closest_to_sun(s, at), hides = 1 - reaches(s, at, z);
        n += dot(hides, float4(1));
        sum += dot(hides, z);
    }
    return float2(n, sum / max(n, 1));
}
float edge_by_distance(Scene f, MapSpot s, float metres, float texel, float2 px) {
    float wide = f.sun_radius / texel, most = min(wide * SHADOW_SEARCH, SHADOW_WIDEST), open = 0;
    if (cut(f, 2) || most <= SHADOW_EVEN) return even_edge(s);
    float turn = turn_at(f, px);
    float2 way = in_the_way(s, most, turn);
    if (way.x <= 0) return 1;
    if (way.x >= 20) return 0;
    float soft = min((way.y - s.z) * metres * wide, most);
    if (soft <= SHADOW_EVEN) return even_edge(s);
    for (uint k = 0; k < 6; k++) open += one_texel(s, on_map(s, s.at + around_spot(k, 6, turn) * soft));
    return open / 6;
}

float in_cascade(Scene f, View<Shades> maps, Cascade c, float3 p, float3 n, float2 px) {
    float whole = float(maps.size) * c.texel, up = max(dot(n, c.near.xyz) * c.range, .2);
    float4 q = float4(p + n * c.texel, 1);
    float2 uv = float2(dot(c.across, q), dot(c.down, q));
    if (any(uv <= 0) || any(uv >= 1)) return 1;
    MapSpot s;
    s.size = float(maps.size);
    s.at = uv * s.size;
    s.z = dot(c.near, q) + c.texel / c.range;
    s.tilt = -float2(dot(n, c.across.xyz), dot(n, c.down.xyz)) * whole / up * c.texel / c.range;
    s.still = c.still;
    s.moving = all(uv >= c.busy.xy) && all(uv <= c.busy.zw) ? c.moving : NONE;
    return maps.soft != 0 ? growing_edge(f, s, c.range, c.texel, px) : edge_by_distance(f, s, c.range, c.texel, px);
}

float sun_in_air(Scene f, float3 p, float wide) {
    float open = 1 - indoor_at(f, p);
    if (!given(f.shades)) return open;
    View<Shades> maps = view(f.shades);
    for (uint k = 0; k < maps.count; k++) {
        Cascade c = maps.maps[k];
        float4 q = float4(p, 1);
        float2 uv = float2(dot(c.across, q), dot(c.down, q));
        if (length(p - c.heart) >= c.reach || any(uv <= 0) || any(uv >= 1)) continue;
        MapSpot s;
        s.size = float(maps.size);
        s.at = uv * s.size;
        s.z = dot(c.near, q) + c.texel / c.range;
        s.tilt = 0;
        s.still = c.still;
        s.moving = all(uv >= c.busy.xy) && all(uv <= c.busy.zw) ? c.moving : NONE;
        float away = min(wide * .25 / c.texel, 32), sum = 0;
        for (uint i = 0; i < 4; i++) {
            float2 at = floor(s.at + (float2(i & 1, i >> 1) * 2 - 1) * away + .5);
            sum += dot(step(closest_to_sun(s, at), float4(s.z)), float4(.0625));
        }
        return sum;
    }
    return open;
}

float sun_shadow(Scene f, float3 p, float3 n, float2 px) {
    if (cut(f, 1)) return 1;
    float open = 1 - indoor_at(f, p);
    if (!given(f.shades)) return open;
    View<Shades> maps = view(f.shades);
    if (dot(n, f.sun_dir) < 0) n = -n;
    for (uint k = 0; k < maps.count; k++) {
        Cascade c = maps.maps[k];
        float d = length(p - c.heart);
        if (d >= c.reach) continue;
        float sun = in_cascade(f, maps, c, p, n, px), edge = saturate((c.reach - d) / (c.reach * .12));
        if (edge >= 1) return sun;
        return lerp(k + 1 < maps.count ? in_cascade(f, maps, maps.maps[k + 1], p, n, px) : open, sun, edge);
    }
    return open;
}
