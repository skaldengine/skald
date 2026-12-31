#pragma once
#include "common.slang"
#include "math.slang"
#include "noise.slang"
#include "stretched.slang"

namespace own {

struct Point {
    float3 world;
    float3 local;
    float3 normal;
    float3 view;
    float3 eye;
    float2 uv;
    float4 color;
    float distance;
    float time;
    float age;
    float seed;
    float size;
    float3 at;
    bool ray;
    bool back;
    float rubber;
    float dry;

    float3 rest;
    float3 tangent, across;
    float3x3 turn;
    float3 wide;
    bool stretched;
    float3 dwx, dwy, dlx, dly;
    float2 dux, duy;

    float pixel() { return max(length(dwx), length(dwy)); }
};
struct Surface {
    float3 color;
    float3 normal;
    float rough;
    float metal;
    float3 glow;
    float ao;
    float opacity;
};

float3 sides(float3 n) {
    float3 a = max(abs(normalize(n)) - .35, 0);
    return a / (a.x + a.y + a.z);
}
struct Image {
    int color_id, normal_id, orm_id;

    float4 fetch(int id, float2 uv, float2 dx, float2 dy) {
        if (id < 0) return 1;
        return T2[NonUniformResourceIndex(uint(id))].SampleGrad(S_ANISO, uv, dx, dy);
    }
    float2 slope(float2 uv, float2 dx, float2 dy) {
        return normal_id < 0 ? float2(0) : fetch(normal_id, uv, dx, dy).xy * 2 - 1;
    }
    float4 spread(int id, Point p, float size, float3 shift) {
        float3 w = sides(p.rest), q = (p.local + shift) / size, x = p.dlx / size, y = p.dly / size;
        float4 c = 0;
        if (w.x > 0) c += w.x * fetch(id, float2(q.z, -q.y), float2(x.z, -x.y), float2(y.z, -y.y));
        if (w.y > 0) c += w.y * fetch(id, q.xz, x.xz, y.xz);
        if (w.z > 0) c += w.z * fetch(id, float2(q.x, -q.y), float2(x.x, -x.y), float2(y.x, -y.y));
        return c;
    }

    float4 at(float2 uv, float width = 0) { return fetch(color_id, uv, float2(width, 0), float2(0, width)); }
    float4 color(Point p, float scale = 1, float2 shift = 0) {
        return fetch(color_id, p.uv * scale + shift, p.dux * scale, p.duy * scale);
    }
    float4 orm(Point p, float scale = 1, float2 shift = 0) {
        return fetch(orm_id, p.uv * scale + shift, p.dux * scale, p.duy * scale);
    }
    float3 normal(Point p, float scale = 1, float strength = 1, float2 shift = 0) {
        float2 e = slope(p.uv * scale + shift, p.dux * scale, p.duy * scale);
        float up = sqrt(saturate(1 - dot(e, e)));
        return normalize((p.tangent * e.x + p.across * e.y) * strength + p.normal * max(up, .05));
    }
    float4 wrap(Point p, float size = 1, float3 shift = 0) { return spread(color_id, p, size, shift); }
    float4 wrap_orm(Point p, float size = 1, float3 shift = 0) { return spread(orm_id, p, size, shift); }
    float3 wrap_normal(Point p, float size = 1, float strength = 1, float3 shift = 0) {
        float3 w = sides(p.rest), q = (p.local + shift) / size, x = p.dlx / size, y = p.dly / size;
        float3 n = normalize(p.rest);
        if (w.x > 0) {
            float2 e = slope(float2(q.z, -q.y), float2(x.z, -x.y), float2(y.z, -y.y)) * strength * w.x;
            n += float3(0, -e.y, e.x);
        }
        if (w.y > 0) {
            float2 e = slope(q.xz, x.xz, y.xz) * strength * w.y;
            n += float3(e.x, 0, e.y);
        }
        if (w.z > 0) {
            float2 e = slope(float2(q.x, -q.y), float2(x.x, -x.y), float2(y.x, -y.y)) * strength * w.z;
            n += float3(e.x, -e.y, 0);
        }
        if (p.stretched) {
            float3 r = normalize(p.rest), now = normalize(mul(p.turn, r / p.wide));
            n = now + along(now, mul(p.turn, n - r));
        } else
            n = mul(p.turn, n);
        return normalize(n);
    }
};

struct Grid {
    float4* data;
    int3 size;
    bool wrap;

    float4 cell(int3 c) {
        if (size.x <= 0) return 0;
        c = wrap ? (c % size + size) % size : clamp(c, int3(0), size - 1);
        return data[uint(c.x + size.x * (c.y + size.y * c.z))];
    }
    float4 cell(int2 c) { return cell(int3(c, 0)); }
    float4 sheet(int3 c, float2 t) {
        float4 a = lerp(cell(c), cell(c + int3(1, 0, 0)), t.x);
        return lerp(a, lerp(cell(c + int3(0, 1, 0)), cell(c + int3(1, 1, 0)), t.x), t.y);
    }
    float4 at(float3 uv) {
        if (size.x <= 0) return 0;
        float3 q = clamp(uv, -1e3, 1e3) * float3(size) - .5, b = floor(q);
        int3 c = int3(b);
        float4 r = sheet(c, q.xy - b.xy);
        return size.z > 1 ? lerp(r, sheet(c + int3(0, 0, 1), q.xy - b.xy), q.z - b.z) : r;
    }
    float4 at(float2 uv) { return at(float3(uv, .5)); }
};

struct Picture {
    int id;
    int2 size;

    float4 at(float2 uv) {
        if (size.x <= 0) return 0;
        return T2[NonUniformResourceIndex(uint(id))].SampleLevel(S_LINEAR, saturate(uv), 0);
    }
    float4 cell(int2 c) {
        if (size.x <= 0) return 0;
        return T2[NonUniformResourceIndex(uint(id))].Load(int3(clamp(c, int2(0), size - 1), 0));
    }
    float2 texel() { return 1 / float2(max(size, int2(1))); }
};

float noise(float3 p) { return vnoise(p); }
float fbm(float3 p, int octaves = 4) { return fbm3(p, clamp(octaves, 1, 8)); }
float random(float3 p) { return hash31(p); }
float2 cells(float3 p) {
    float3 c = floor(p);
    float2 near = 9;
    [loop]
    for (int k = 0; k < 27; k++) {
        float3 o = c + float3(k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1);
        float3 d = o + float3(hash31(o), hash31(o + 19.7), hash31(o + 41.3)) - p;
        float l = dot(d, d);
        near = l < near.x ? float2(l, near.x) : float2(near.x, min(near.y, l));
    }
    return sqrt(near);
}
float2 rotate(float2 p, float degrees) {
    float a = degrees * (PI / 180), s = sin(a), c = cos(a);
    return float2(c * p.x - s * p.y, s * p.x + c * p.y);
}
float edge(Point p, float power = 3) { return pow(1 - saturate(abs(dot(normalize(p.normal), p.view))), power); }
}

struct Mine {
    uint nr;
    uint now, before;
    float reach;
};
Mine own_of(Frame* f, Instance* i, uint slot) {
    float4 h = f->own[i->materials[slot]];
    Mine o;
    o.nr = uint(h.x);
    o.now = uint(h.y);
    o.before = uint(h.z);
    o.reach = h.w;
    if (i->own != 0) {
        float4 q = f->own[i->own + slot];
        if (q.x > 0) {
            o.now = uint(q.x);
            o.before = uint(q.y);
        }
    }
    return o;
}
own::Point own_begin(Frame* f, Instance* i, float3 world) {
    own::Point p = {};
    p.world = world;
    p.view = normalize(f->cam - world);
    p.distance = length(f->cam - world);
    p.eye = f->cam;
    p.time = f->time;
    p.seed = i->variation;
    p.size = i->scale;
    p.at = i->skinned != nullptr ? i->origin.xyz : float3(i->m0.w, i->m1.w, i->m2.w);
    p.wide = max(i->scale, 1e-6);
    p.stretched = (i->flags & I_STRETCHED) != 0;
    if (p.stretched) {
        p.wide = stretch(i->m0, i->m1, i->m2);
        p.turn = float3x3(i->m0.xyz / p.wide, i->m1.xyz / p.wide, i->m2.xyz / p.wide);
    } else {
        float k = 1 / max(i->scale, 1e-6);
        p.turn = float3x3(i->m0.xyz * k, i->m1.xyz * k, i->m2.xyz * k);
    }
    return p;
}
void own_soil(inout own::Point p, Frame* f, float3 dwx, float3 dwy) {
    p.at = f->origin;
    p.local = p.world - f->origin;
    p.rest = p.normal;
    p.uv = p.local.xz;
    p.seed = 0;
    p.size = 1;
    p.wide = 1;
    p.stretched = false;
    p.turn = float3x3(1, 0, 0, 0, 1, 0, 0, 0, 1);
    float3 x = float3(1, 0, 0) - p.normal * p.normal.x;
    p.tangent = dot(x, x) > 1e-6 ? normalize(x) : float3(0, 0, 1);
    p.across = cross(p.tangent, p.normal);
    p.dwx = p.dlx = dwx;
    p.dwy = p.dly = dwy;
    p.dux = dwx.xz;
    p.duy = dwy.xz;
}
float3 own_push(Frame* f, uint nr, uint at, float reach, own::Point p) {
    p.ray = false;
    float3 d = own_move_of(f, nr, at, p);
    float l = length(d);
    return l > reach ? d * (reach / l) : l >= 0 ? d : float3(0);
}
own::Point own_beside(own::Point p, float3 s) {
    p.world += s;
    p.local += mul(transpose(p.turn), s) / p.wide;
    float a = dot(p.dwx, p.dwx), b = dot(p.dwx, p.dwy), c = dot(p.dwy, p.dwy), det = a * c - b * b;
    if (det > 1e-24) {
        float u = dot(p.dwx, s), v = dot(p.dwy, s);
        p.uv += p.dux * ((c * u - b * v) / det) + p.duy * ((a * v - b * u) / det);
    }
    return p;
}
float3 own_bent(Frame* f, Mine o, own::Point p, float3 n) {
    float e = max(p.distance * .0015, .004);
    float3 t, b;
    basis(n, t, b);
    float3 at = own_push(f, o.nr, o.now, o.reach, p);
    float3 x = t * e + own_push(f, o.nr, o.now, o.reach, own_beside(p, t * e)) - at;
    float3 y = b * e + own_push(f, o.nr, o.now, o.reach, own_beside(p, b * e)) - at;
    float3 g = cross(x, y);
    float l = length(g);
    return l > 1e-12 ? g / l : n;
}
