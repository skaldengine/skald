#pragma once
#include "math.slang"

static const float RIDES = 1.0 / 255, TOLD = -6e4, LOST = 4;
static const float SEEN_EDGE = .12, BESIDE = .25, NEARER = .9;

bool told(float mask, float drift) { return abs(mask - RIDES) < RIDES * .5 && drift < TOLD * .9; }

interface Shiny {
    bool at(int2 px, bool before, out float3 p, out float3 n);
};
struct Met {
    float3 at;
    bool sky;
};
struct Trail {
    float2 at;
    float off;
};

struct Around {
    float3 light;
    float2 way;
    float far, low, high;
    [mutating]
    void add(float3 seen, float4 trail, float sun) {
        if (lum(seen) > lum(light)) light = seen;
        low = min(low, sun);
        high = max(high, sun);
        if (trail.z >= 1 || trail.w >= far) return;
        way = trail.xy;
        far = trail.w * NEARER;
    }
    bool shaded() { return high - low > .15; }
};
static const Around NOTHING = { float3(0), float2(LOST), 1e6, 1, 0 };

struct Edge {
    float2 dir;
    float much;
};

float2 across(float mid, float right, float left, float down, float up) {
    float4 by = abs(float4(right, left, down, up) - mid);
    float2 rise = float2(right - left, down - up);
    float steep = length(rise);
    return max(max(by.x, by.y), max(by.z, by.w)) > SEEN_EDGE && steep > 1e-3 ? rise / steep : float2(0);
}
Edge edge_in(float v[9]) {
    float2 g = float2(v[2] - v[0] + 2 * (v[5] - v[3]) + v[8] - v[6], v[6] - v[0] + 2 * (v[7] - v[1]) + v[8] - v[2]) / 8;
    float steep = length(g), mean = 0;
    for (int i = 0; i < 9; i++) mean += v[i] / 9;
    return { g / max(steep, 1e-6), saturate(12 * steep / max(mean, .005) - .3) };
}
float along(float2 d, float2 dir) {
    float2 q = float2(dot(d, dir), d.y * dir.x - d.x * dir.y);
    return exp(-4 * q.x * q.x - .35 * q.y * q.y);
}
float3 astray(float3 p, float3 n, float3 cam, Met m) {
    return reflect(normalize(p - cam), n) - (m.sky ? m.at : normalize(m.at - p));
}
Trail image_before<T : Shiny>(T face, int2 px, float2 start, float3 cam, Met now, float3 old_cam, Met then) {
    Trail lost = { start, 1e3 };
    float3 p, n, c[4];
    for (int i = 0; i < 4; i++) {
        int by = (i & 1) != 0 ? -2 : 2;
        if (!face.at(px + (i > 1 ? int2(0, by) : int2(by, 0)), false, p, n)) return lost;
        c[i] = astray(p, n, cam, now);
    }
    float3 x = (c[0] - c[1]) * .25, y = (c[2] - c[3]) * .25;
    float a = dot(x, x), b = dot(x, y), d = dot(y, y), det = a * d - b * b;
    if (!(det > a * d * .02)) return lost;
    Trail t = lost;
    for (int k = 0; k < 5 && t.off >= 1; k++) {
        int2 q = int2(floor(t.at));
        if (!face.at(q, true, p, n)) return lost;
        float3 e = astray(p, n, old_cam, then);
        float ex = dot(x, e), ey = dot(y, e);
        float2 by = float2(d * ex - b * ey, a * ey - b * ex) / det;
        t.at = float2(q) + .5 - by;
        t.off = length(by);
    }
    return t;
}
float3 place_before(float4 m[3], float4 old[3], float3 p) {
    float3 x = cross(m[1].xyz, m[2].xyz), y = cross(m[2].xyz, m[0].xyz), z = cross(m[0].xyz, m[1].xyz);
    float3 v = p - float3(m[0].w, m[1].w, m[2].w);
    float det = dot(m[0].xyz, x);
    if (abs(det) < 1e-12) return p;
    return xform(old[0], old[1], old[2], (x * v.x + y * v.y + z * v.z) / det);
}
