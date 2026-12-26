#pragma once
#include "face_light.slang"
#include "lamp_cell.slang"
#include "lamp_shadow.slang"
#include "lamp_surface.slang"

static uint CHANNELS = 255;
static float FAINT = 0;
static const uint LAMPS_IN_VIEW = 12;

struct LampSum {
    float3 diff, spec;
};

float extent(Light l) {
    if (l.kind == L_RECT) return min(l.size.x, l.size.y);
    return l.kind == L_DISC ? l.size.x : l.kind == L_MESH ? l.size.y : l.radius;
}
uint parts_of(Light l, float3 p) {
    if (l.kind <= L_SPOT) return 1;
    if (l.kind == L_MESH) return clamp(l.patches_n, 1, 4);
    return distance(p, l.pos) > max(l.size.x, l.size.y) * 5 ? 1 : 4;
}
float2 part_of(Light l, uint k, uint n) {
    float at = (float(k) + .5) / float(n);
    if (n == 1) return any_centre(l);
    if (l.kind == L_TUBE || l.kind == L_MESH) return float2(at, .5);
    if (l.kind == L_DISC) return float2(.5, at);
    return float2(float(k & 1), float(k >> 1)) * .5 + .25;
}

float2 nearest_part(Light l, float3 p, float3 d) {
    float3 c = l.pos - p;
    if (l.kind == L_MESH) return any_centre(l);
    if (l.kind == L_TUBE) {
        float b = dot(d, l.side), at = (b * dot(c, d) - dot(c, l.side)) / max(1 - b * b, 1e-4);
        return float2(clamp(at / l.size.x, -1, 1) * .5 + .5, .5);
    }
    float down = dot(d, l.dir), way = dot(c, l.dir) / (abs(down) < 1e-4 ? 1e-4 : down);
    float3 q = d * (way > 0 ? way : 1e3) - c;
    float2 at = float2(dot(q, l.side), dot(q, cross(l.dir, l.side)));
    if (l.kind == L_RECT) return clamp(at / l.size, -1, 1) * .5 + .5;
    float r = min(length(at) / l.size.x, 1);
    return float2(r * r, r > 0 ? atan2(at.y, at.x) / (2 * PI) : 0);
}
float3 wide_shine(LampSurf s, Light l) {
    Ray2Lamp r = to_lamp(l, s.p, nearest_part(l, s.p, reflect(-s.v, s.n)));
    float nl = saturate(dot(s.n, r.dir)), nv = max(dot(s.n, s.v), .02);
    if (nl <= 0) return 0;
    float a = saturate(s.a + extent(l) / (2.5 * r.dist)), nh = saturate(dot(s.n, normalize(s.v + r.dir)));
    return r.e * nl * d_ggx(nh, a) * v_smith(nv, nl, a) * (s.eye ? 1 : sq(s.a / a));
}

LampSum lamps_on(Scene f, LampSurf s, float3 g) {
    LampSum all;
    all.diff = 0;
    all.spec = 0;
    if (cut(f, 4)) return all;
    Cell near = cell_at(f, s.p);
    LampsView lists = lamps(f);
    s.a = max(s.a, .012);
    for (uint k = 0; k < near.n; k++) {
        uint id = lists.entries[near.at + k].light & 0xffff;
        Light l = lamp(f, id);
        if ((l.flags & s.channels) == 0) continue;
        uint n = parts_of(l, s.p);
        float3 diff = 0, spec = 0, d;
        for (uint i = 0; i < n; i++) {
            lamp_on(s, l, to_lamp(l, s.p, part_of(l, i, n)), d, spec);
            diff += d / float(n);
        }
        if (l.kind > L_SPOT) spec = wide_shine(s, l);
        if (lum(diff) + lum(spec) <= FAINT * (cut(f, 20) ? .005 : cut(f, 21) ? .02 : 0)) continue;
        float open = (l.flags & LF_BARE) != 0 || cut(f, 17) ? 1 : lamp_open(f, id, s.p, g);
        all.diff += diff * open;
        all.spec += spec * open;
    }
    return all;
}
float3 lamps_on_face(Scene f, float3 p, float3 n, float wrap, float3 g) {
    float3 sum = 0, d;
    float wide;
    Cell near = cell_at(f, p);
    for (uint k = 0; k < near.n; k++) {
        float3 e = lamp(f, near.at + k, p, d, wide);
        e *= share(n, d, wrap);
        if (lum(e) > 0) sum += e * lamp_open(f, lamps(f).entries[near.at + k].light & 0xffff, p, g);
    }
    return sum;
}

bool lamp_in_view(Scene f, float3 d, inout float t, out float3 c) {
    bool any = false;
    c = 0;
    LampsView all = lamps(f);
    uint n = min(all.shown_n, LAMPS_IN_VIEW);
    for (uint k = 0; k < n; k++) {
        float4 ball = all.balls[k];
        float3 q = ball.xyz - f.cam;
        q -= d * dot(q, d);
        if (dot(q, q) > sq(ball.w)) continue;
        float at;
        float3 e = lamp_face(lamp(f, all.shown[k]), f.cam, d, at);
        if (at < .001 || at >= t) continue;
        t = at;
        c = e;
        any = true;
    }
    return any;
}
