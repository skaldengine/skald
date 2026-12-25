#pragma once
#include "common.slang"
#include "water_ocean.slang"

struct LiveCell {
    float level;
    uint flow;
    uint deep;
};
struct Train {
    float2 k;
    float amp;
    float shift;
};
struct Live {
    LiveCell* cells;
    Train* trains;
    float2 corner;
    float cell;
    uint nx, nz;
    uint trains_n;
    float level;
    uint open;
    float rest;
    float lift;
    float4 area;
    float2 lo, hi;
    Ocean* ocean;
};
struct Hull {
    float3 pos;
    float len;
    float4 turn;
    float wide, high, bow, pad;
};
struct Tide {
    Live* list;
    Hull* hulls;
    uint hulls_n;
    uint main;
    float2 corner;
    float size;
    float base;
    uint level;
    uint stream;
    uint wash;
    uint n;
};
static const float SHARP = .85;
static const float BELT = 14;

float2 halves(uint v) { return float2(f16tof32(v & 0xffff), f16tof32(v >> 16)); }

float3 swell(Live* l, float2 p, float px) {
    float3 o = 0;
    for (uint i = 0; i < l->trains_n; i++) {
        Train t = l->trains[i];
        float k = length(t.k), s, c;
        sincos(dot(t.k, p) + t.shift, s, c);
        float a = t.amp * smoothstep(3, 1, px * k);
        o += float3(-t.k.x / k * s * SHARP, c, -t.k.y / k * s * SHARP) * a;
    }
    return o;
}
float3 swell_slope(Live* l, float2 p, float px) {
    float2 g = 0;
    float xx = 1, zz = 1, xz = 0;
    for (uint i = 0; i < l->trains_n; i++) {
        Train t = l->trains[i];
        float k = length(t.k), s, c;
        sincos(dot(t.k, p) + t.shift, s, c);
        float a = t.amp * smoothstep(3, 1, px * k);
        g -= t.k * s * a;
        float q = c * a * SHARP / k;
        xx -= t.k.x * t.k.x * q;
        zz -= t.k.y * t.k.y * q;
        xz -= t.k.x * t.k.y * q;
    }
    float j = xx * zz - xz * xz;
    return float3(g / max(j, .35), j);
}
float swell_at(Live* l, float2 p) {
    if (l->trains_n == 0) return 0;
    float2 q = p - swell(l, p, 0).xz;
    return swell(l, p - swell(l, q, 0).xz, 0).y;
}
float share(Live* l, float2 p) {
    if (l->cells == nullptr) return 1;
    if (l->open == 0) return 0;
    float2 q = min(p - l->area.xy, l->area.xy + l->area.zw - p);
    float t = saturate(1 - min(q.x, q.y) / BELT);
    return t * t * (3 - 2 * t);
}

struct Pond {
    float y;
    float wet;
    float depth;
    float churn;
    float2 flow;
    float2 slope;
};
bool in_cells(Live* l, float2 p) {
    float2 u = (p - l->corner) / l->cell;
    return l->cells != nullptr && all(u >= 0) && u.x < float(l->nx) && u.y < float(l->nz);
}
bool barred(Live* l, float2 p) {
    int2 c = clamp(int2(floor((p - l->corner) / l->cell)), int2(0), int2(l->nx, l->nz) - 1);
    return halves(l->cells[c.y * int(l->nx) + c.x].deep).y < 0;
}
float2 side_of(Live* l, float2 p) {
    if (!barred(l, p)) return p;
    float2 mid = l->corner + (floor((p - l->corner) / l->cell) + .5) * l->cell, best = p;
    float near = 1e9;
    for (int k = 0; k < 8; k++) {
        float2 e = (k & 1 ? 1 : -1) * float2(k & 2 ? 0 : 1, k & 2 ? 1 : 0), q = mid + e * l->cell * float(1 + k / 4);
        int2 c = int2(floor((q - l->corner) / l->cell));
        if (any(c < 0) || c.x >= int(l->nx) || c.y >= int(l->nz)) continue;
        if (halves(l->cells[c.y * int(l->nx) + c.x].deep).x <= 0) continue;
        float d = dot(q - p, e);
        if (d >= near) continue;
        near = d;
        best = q;
    }
    return best;
}
Pond pond_at(Live* l, float2 p) {
    Pond o = {};
    float2 u = max((p - l->corner) / l->cell - .5, 0);
    int2 c = min(int2(u), int2(l->nx, l->nz) - 2);
    float2 f = saturate(u - float2(c));
    float w = 0, q[4], best = -1e4;
    for (int k = 0; k < 4; k++) {
        int2 e = int2(k & 1, k >> 1);
        LiveCell z = l->cells[(c.y + e.y) * int(l->nx) + c.x + e.x];
        float2 deep = halves(z.deep);
        float a = (e.x == 1 ? f.x : 1 - f.x) * (e.y == 1 ? f.y : 1 - f.y);
        q[k] = -1e5;
        best = max(best, z.level);
        if (deep.x <= 0) continue;
        q[k] = z.level;
        w += a;
        o.y += z.level * a;
        o.depth += deep.x * a;
        o.churn += deep.y * a;
        o.flow += halves(z.flow) * a;
    }
    o.wet = w;
    if (w < .001) {
        o.y = best;
        return o;
    }
    o.y /= w;
    o.flow /= w;
    for (int k = 0; k < 4; k++)
        if (q[k] < -9e4) q[k] = o.y;
    o.slope = float2(lerp(q[1] - q[0], q[3] - q[2], f.y), lerp(q[2] - q[0], q[3] - q[1], f.x)) / l->cell;
    return o;
}

float2 in_window(Tide* t, float2 p) { return (p - t->corner) / t->size; }
bool covers(Tide* t, float2 p) {
    float2 u = in_window(t, p);
    return all(u > .004) && all(u < .996);
}

bool in_hull(Tide* t, float3 p) {
    for (uint i = 0; i < t->hulls_n; i++) {
        Hull h = t->hulls[i];
        float3 d = p - h.pos;
        if (dot(d, d) > h.len * h.len + h.high * h.high + h.wide * h.wide) continue;
        float3 a = -h.turn.xyz, q = 2 * cross(a, d);
        d = d + h.turn.w * q + cross(a, q);
        float z = abs(d.z) / h.len, keel = .35 * pow(z, 4), up = d.y / (2 * h.high) + .5;
        if (z >= 1 || up <= keel || up >= 1) continue;
        float b = h.wide * (1 - pow(z, h.bow)) * (.6 + .4 * sqrt((up - keel) / (1 - keel)));
        if (abs(d.x) < b * .985) return true;
    }
    return false;
}
