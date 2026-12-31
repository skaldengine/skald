#pragma once
#include "math.slang"

static const float RIDES = 1.0 / 255, TOLD = -6e4, LOST = 4;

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
