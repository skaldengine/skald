#pragma once
#include "common.slang"
#include "field_types.slang"
#include "math.slang"

static const float TINY = .35;
static const float TALL = 1000;
static const float GROW = .6;

struct Copy {
    float3 pos;
    float scale;
    float girth;
    float4 rot;
    uint kind;
    float v;
};
Copy rooted(float3 pos, float scale, int4 rot, uint kind, uint variation, uint paint) {
    Copy c;
    c.pos = pos;
    c.scale = scale;
    c.girth = paint == 0 ? 1 : unpack_u8(paint).w * 2;
    c.rot = normalize(float4(rot));
    c.kind = kind;
    c.v = float(variation) / 65535;
    return c;
}
float4 seed_tint(uint paint) { return paint == 0 ? float4(1, 1, 1, 0) : float4(unpack_u8(paint).rgb * 2, 1); }

void rows_of(Copy s, float size, out float4 a, out float4 b, out float4 c) {
    float4 q = s.rot;
    float3 x = q.xyz * 2, xx = q.xyz * x, w = q.w * x;
    float xy = q.x * x.y, xz = q.x * x.z, yz = q.y * x.z;
    float3 wide = float3(size * s.girth, size, size * s.girth);
    a = float4(float3(1 - xx.y - xx.z, xy - w.z, xz + w.y) * wide, s.pos.x);
    b = float4(float3(xy + w.z, 1 - xx.x - xx.z, yz - w.x) * wide, s.pos.y);
    c = float4(float3(xz - w.y, yz + w.x, 1 - xx.x - xx.y) * wide, s.pos.z);
}

bool stands(Scene e, FieldView f, Kind kind, float radius, uint nr, float d, inout Copy s, out float shrink) {
    shrink = 1;
    float far = f.far * (.4 + .6 * s.v) * (1 - f.fewer * .45);
    float uneven = kind.far >= TALL ? .6 : .3;
    if (kind.far > 0) far = kind.far * (1 - uneven + uneven * s.v) * kind.limit;
    float gone = far > 0 ? d / far : 0;
    if (gone >= 1) return false;
    if (kind.far > 0) {
        shrink = min((1 - gone) * 7, 1);
        if (kind.amount >= 0) {
            float rest = min(1.35 - gone * kind.limit * 1.2, 1.08) * kind.amount - s.v;
            if (rest <= 0) return false;
            shrink *= min(rest * 12.5, 1);
        } else if (kind.far >= TALL) {
            s.girth *= 1 + .25 * saturate((d / (kind.far * kind.limit) - .4) / .6);
        }
    } else if (gone > .8) shrink = (1 - gone) * 5;
    if (f.fewer > 0) {
        float luck = float(nr * 0x9E3779B1 >> 16) / 65536;
        shrink *= saturate((1 - f.fewer * saturate((d - 7) / 12) - luck) * 9);
        if (shrink <= 0) return false;
    }
    if (given(f.marks)) {
        float age = saturate((f.time - f.marks[nr / 64].y) / GROW);
        if (age <= 0) return false;
        shrink *= age * age * (3 - 2 * age);
    }
    float points = radius * s.scale * e.lod_px / (TINY * d);
    if (points <= 1) return false;
    shrink *= min((points - 1) * 2, 1);
    return true;
}

float4 seed_ball(Copy s, Kind kind, float4 ball, float shrink) {
    float4 q = s.rot;
    float3 o = ball.xyz * float3(s.girth, 1, s.girth);
    float3 c = s.pos + (o + 2 * cross(q.xyz, cross(q.xyz, o) + q.w * o)) * s.scale * shrink;
    return float4(c, ball.w * s.scale * max(s.girth, 1) * shrink + ((kind.flags & I_WIND) != 0 ? .25 : 0));
}

float flatness(Scene e, float radius, Copy s, float d, float far_px) {
    float px = 2 * radius * s.scale * max(s.girth, 1) / (pixel_size(e) * max(d, e.near));
    return saturate((far_px - px) / max(far_px * .15, .001));
}

Instance grown(Scene e, FieldView f, Copy s, Copy old, Kind kind, float shrink, float flat_, float4 tint) {
    float size = s.scale * shrink;
    MeshView m = mesh(e, kind.mesh);
    Instance i;
    rows_of(s, size, i.m0, i.m1, i.m2);
    if (!given(f.walkers)) {
        i.p0 = i.m0;
        i.p1 = i.m1;
        i.p2 = i.m2;
    } else {
        rows_of(old, size, i.p0, i.p1, i.p2);
    }
    i.skinned = nothing<SkinnedVertex>();
    i.mesh = kind.mesh;
    i.flags = kind.flags;
    float near = length(xform(i.m0, i.m1, i.m2, m.sphere.xyz) - e.cam) - m.sphere.w * size * max(s.girth, 1);
    float far = seen_through(e, i.flags);
    if (far > 0 && near < max(far, 6)) i.flags |= I_HOLES;
    i.scale = size * max(s.girth, 1);
    i.snow = max(f.snow * (.55 + .6 * s.v), f.least);
    i.glow = 1;
    i.variation = s.v;
    i.tint = tint;
    i.lod_bias = kind.lod_bias;
    i.dissolve = -flat_;
    if (flat_ > 0) i.flags |= I_HOLES;
    if (abs(s.girth - 1) > .01) i.flags |= I_STRETCHED;
    i.materials = m.materials;
    i.origin = 0;
    i.rt_first = 0;
    i.lod_error = 0;
    i.wet = 0;
    i.face = nothing<Face>();
    i.decals = nothing<Decal>();
    i.rays = nothing_near<uint>();
    i.channels = 1;
    i.dirt = 0;
    i.scars = 0;
    i.lift = 0;
    i.own = 0;
    i.reach = kind.reach;
    return i;
}
