#pragma once
#include "common.slang"
#include "math.slang"
#include "noise.slang"

struct Ray2Lamp {
    float3 dir;
    float dist;
    float3 e;
    float free;
};

float fade_out(float d2, float range) { return sq(saturate(1 - sq(d2 / (range * range)))); }

float3 projected(Light l, float3 d, float blur) {
    float3 up = cross(l.dir, l.side);
    float c = dot(d, l.dir);
    if ((l.flags & LF_PROFILE) != 0) {
        float2 uv = float2(acos(clamp(c, -1, 1)) / PI, atan2(dot(d, up), dot(d, l.side)) / (2 * PI) + .5);
        return image(l.tex).SampleLevel(S_REPEAT, clamp(uv, .004, .996), 0).rgb;
    }
    if (c <= .01) return 0;
    float k = sqrt(max(1 - l.cone * l.cone, 1e-4)) / max(l.cone, .05);
    float2 uv = float2(dot(d, l.side), -dot(d, up)) / (c * k) * .5 + .5;
    float level = tex_level(l.tex, max(2 * k / max(blur, 1e-3), 4));
    return image(l.tex).SampleLevel(S_LINEAR, uv, level).rgb;
}
float3 beam(Light l, float3 d, float blur) {
    float3 c = 1;
    if (l.cone > -1.5) c *= sq(smoothstep(l.cone, max(l.inner, l.cone + 1e-4), dot(d, l.dir)));
    if (l.tex != NONE && (l.kind == L_SPOT || l.kind == L_POINT || (l.flags & LF_PROFILE) != 0))
        c *= projected(l, d, blur);
    return c;
}

Ray2Lamp to_lamp(Light l, float3 p, float2 u) {
    Ray2Lamp r;
    float3 q = l.pos, up = cross(l.dir, l.side);
    float k = 1, own = 0, soft = 0;
    float3 tint = 1;
    switch (l.kind) {
    case L_POINT:
    case L_SPOT: {
        float3 c = l.pos - p, t, b;
        float d2 = dot(c, c), d = sqrt(max(d2, 1e-8));
        basis(c / d, t, b);
        float s = sqrt(u.x) * l.radius, a = 2 * PI * u.y;
        q += t * s * cos(a) + b * s * sin(a);
        r.dir = q - p;
        r.dist = max(length(r.dir), 1e-4);
        r.dir /= r.dist;
        r.e = l.color * fade_out(d2, l.range) / (d2 + sq(l.radius)) * beam(l, -c / d, l.radius / d);
        r.free = r.dist - max(max(.03, l.radius * 1.2), l.gap);
        return r;
    }
    case L_RECT:
        q += l.side * (u.x * 2 - 1) * l.size.x + up * (u.y * 2 - 1) * l.size.y;
        if (l.tex != NONE && (l.flags & LF_PROFILE) == 0)
            tint = image(l.tex).SampleLevel(S_LINEAR, float2(u.x, 1 - u.y), 2).rgb;
        soft = l.size.x * l.size.y * .02;
        break;
    case L_DISC: {
        float s = sqrt(u.x), a = 2 * PI * u.y;
        q += l.side * s * cos(a) * l.size.x + up * s * sin(a) * l.size.x;
        soft = sq(l.size.x) * .02;
        break;
    }
    case L_TUBE: {
        q += l.side * (u.x * 2 - 1) * l.size.x;
        float3 c = q - p;
        c = normalize(c);
        k = sqrt(saturate(1 - sq(dot(c, l.side))));
        float3 to = cross(c, l.side);
        q += to / max(length(to), 1e-6) * (u.y * 2 - 1) * l.radius;
        own = l.radius * 1.2;
        soft = sq(l.radius) + sq(l.size.x) * .005;
        break;
    }
    default: {
        float at = u.x * l.patches_n;
        uint i = min(uint(at), l.patches_n - 1);
        Patch a = l.patches[i];
        float3 m = unpack_n(a.normal), t, b;
        q = a.pos;
        if (a.wide > 0) {
            basis(m, t, b);
            float s = sqrt(saturate(at - i)) * a.wide, w = 2 * PI * u.y;
            q += t * s * cos(w) + b * s * sin(w);
        }
        k = dot(m, normalize(p - q));
        soft = l.size.x;
        own = .02;
    }
    }
    r.dir = q - p;
    float d2 = max(dot(r.dir, r.dir), 1e-8);
    r.dist = sqrt(d2);
    r.dir /= r.dist;
    if (l.kind == L_RECT || l.kind == L_DISC) k = -dot(r.dir, l.dir);
    k = (l.flags & LF_BOTH) != 0 ? abs(k) : max(k, 0);
    r.e = l.color * tint * k * fade_out(d2, l.range) / (d2 + soft) * beam(l, -r.dir, .1);
    r.free = r.dist - max(max(.01, own), l.gap);
    return r;
}

float2 any_centre(Light l) { return float2(l.kind <= L_SPOT || l.kind == L_DISC ? 0 : .5, .5); }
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
bool is_wide(Light l) { return l.kind == L_RECT || l.kind == L_DISC || l.kind == L_TUBE; }
float inside(Light l, Ray2Lamp r, float a) {
    float k = l.kind == L_TUBE ? sqrt(saturate(1 - sq(dot(r.dir, l.side)))) : abs(dot(r.dir, l.dir));
    float2 half = l.kind == L_RECT ? l.size : l.kind == L_DISC ? l.size.xx * .886 : float2(l.size.x, l.radius);
    float2 part = a / (a + half * sqrt(k) / (1.77 * r.dist));
    return part.x * part.y;
}
float facing(Light l, float3 p, float3 n, float3 d) {
    float c = dot(n, d);
    if (l.kind > L_SPOT) return saturate(c);
    float3 q = l.pos - p;
    float m = max(length(q), 1e-4);
    return c > 0 ? saturate(dot(n, q) / m + l.radius / max(m, l.radius)) : 0;
}

float3 lamp_face(Light l, float3 o, float3 d, out float t) {
    t = -1;
    float3 up = cross(l.dir, l.side);
    float2 uv = 0;
    float dl = dot(d, l.dir);
    if (l.kind == L_RECT || l.kind == L_DISC) {
        float s = dot(l.pos - o, l.dir) / (abs(dl) < 1e-6 ? 1e-6 : dl);
        float3 q = o + d * s - l.pos;
        uv = float2(dot(q, l.side), dot(q, up)) / (l.kind == L_RECT ? l.size : l.size.xx);
        if (s <= 0 || (l.kind == L_RECT ? any(abs(uv) > 1) : dot(uv, uv) > 1)) return 0;
        t = s;
        if (dl > 0 && (l.flags & LF_BOTH) == 0) return 0;
    } else {
        float half = l.kind == L_TUBE ? l.size.x : 0;
        float3 a = l.pos - l.side * half, ba = l.side * half * 2, oa = o - a;
        float bb = max(dot(ba, ba), 1e-8), bd = half > 0 ? dot(ba, d) : 0, bo = half > 0 ? dot(ba, oa) : 0;
        float A = bb - bd * bd, B = bb * dot(d, oa) - bo * bd, C = bb * dot(oa, oa) - bo * bo - sq(l.radius) * bb;
        float h = B * B - A * C;
        if (h < 0) return 0;
        float s = (-B - sqrt(h)) / A, y = bo + s * bd;
        if (half > 0 && (y <= 0 || y >= bb)) {
            float3 oc = y <= 0 ? oa : o - (a + ba);
            B = dot(d, oc);
            h = B * B - dot(oc, oc) + sq(l.radius);
            if (h < 0) return 0;
            s = -B - sqrt(h);
        }
        if (s <= 0) return 0;
        t = s;
        return l.color * l.shine;
    }
    float3 c = l.color * l.shine * (l.cone > -1.5 ? beam(l, -d, .1) : float3(1));
    if (l.tex != NONE && (l.flags & LF_PROFILE) == 0 && l.kind == L_RECT)
        c *= image(l.tex).SampleLevel(S_LINEAR, float2(uv.x, -uv.y) * .5 + .5, 0).rgb;
    return c;
}
