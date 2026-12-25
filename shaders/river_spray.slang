#pragma once
#include "ground_maps.slang"
#include "math.slang"
#include "noise.slang"
#include "rays.slang"
#include "river_types.slang"

struct Birth {
    float3 n;
    float force;
    bool vapour;
};

void fly(inout Spray s, float dt) {
    bool vapour = s.kind > .5;
    s.age += dt;
    s.life -= dt;
    if (vapour) {
        float t = pc.f->time;
        float3 swirl = float3(vnoise(s.pos * .5 + t * .3), vnoise(s.pos * .5 + 9), vnoise(s.pos * .5 + 17)) - .5;
        float3 wind = float3(.5, .0, .22) * pc.f->wind + swirl * 1.6;
        s.vel = lerp(s.vel, wind, saturate(dt * 1.1));
    } else {
        s.vel.y -= 9.81 * dt;
        s.vel *= 1 - saturate(dt * length(s.vel) * .0009 / s.size);
    }
    s.pos += s.vel * dt;
    float y = water_at(pc.f, s.pos.xz);
    if (!vapour && y > -9000 && s.pos.y < y - .02) s.life = 0;
}

void strike(Fall a, float u, inout Spray s, inout Birth b, inout uint r) {
    float3 sideways = float3(-a.dir.y, 0, a.dir.x), ahead = float3(a.dir.x, 0, a.dir.y);
    float t0 = rnd(r) < .55 ? 0 : rnd(r) * .7;
    float3 o = lerp(a.top, a.base, float3(pow(t0, .35), t0, pow(t0, .35))) + sideways * u * a.width * 1.1
        + ahead * (.1 + .5 * rnd(r));
    o.y -= .25;
    float3 z = a.base + sideways * u * a.width * 1.1 + ahead * (rnd(r) * 1.2 - .1);
    float3 dd = z - o;
    float dl = length(dd);
    dd /= max(dl, .01);
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc ry;
    ry.Origin = o;
    ry.Direction = dd;
    ry.TMin = .05;
    ry.TMax = max(dl, ry.TMin);
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 8, ry);
    WALK(q, pc.f)
    bool rock = q.CommittedStatus() != COMMITTED_NOTHING;
    float t = rock ? q.CommittedRayT() - .06 : dl;
    s.pos = o + dd * t;
    b.force = min(sqrt(2 * 9.8 * max(a.top.y - s.pos.y, .1)), 11);
    b.n = normalize(ahead * (.35 + .9 * rnd(r)) + sideways * (rnd(r) - .5) * 2.4 + float3(0, rock ? .35 : .9, 0));
    if (!rock) s.pos.y += .05;
    if (rock && s.pos.y > a.base.y + .4) b.vapour = b.vapour && rnd(r) < .4;
}
void born_at_fall(inout Spray s, inout Birth b, inout uint r) {
    Fall a = pc.f->falls[min(uint(rnd(r) * pc.falls_n), pc.falls_n - 1)];
    float d = length(a.base - pc.f->cam);
    float u = (rnd(r) + rnd(r) - 1) * .5;
    if (d < 70 && rnd(r) < saturate(1.2 - d / 80) * (b.vapour ? saturate(a.width / 6) : 1)) strike(a, u, s, b, r);
}

int2 pick_cell(inout uint r) {
    int2 c = 0;
    for (int m = 8; m >= 0; m--) {
        c *= 2;
        float4 w = float4(T2[pc.a].Load(int3(c, m)).x, T2[pc.a].Load(int3(c + int2(1, 0), m)).x,
            T2[pc.a].Load(int3(c + int2(0, 1), m)).x, T2[pc.a].Load(int3(c + int2(1, 1), m)).x);
        float z = rnd(r) * (w.x + w.y + w.z + w.w);
        if (z > w.x + w.y + w.z)
            c += int2(1, 1);
        else if (z > w.x + w.y)
            c += int2(0, 1);
        else if (z > w.x)
            c += int2(1, 0);
    }
    return c;
}
void born_at_stone(inout Spray s, inout Birth b, inout uint r) {
    float ges = T2[pc.a].Load(int3(0, 0, 9)).x;
    if (rnd(r) < saturate(ges * 6e3 * pc.dt)) {
        int2 c = pick_cell(r);
        float st = T2[pc.a].Load(int3(c, 0)).x;
        float4 g = LOADT(pc.c, c);
        if (st > .02 && g.x > 0) {
            float2 xz = at_cell(float2(c) + float2(rnd(r), rnd(r)) - .5);
            s.pos = float3(xz.x, g.w + .03, xz.y);
            b.force = 1.3 + st * 2.4;
            float a = rnd(r) * 6.283;
            b.n = normalize(float3(cos(a) * .5 - g.y * .25, 1, sin(a) * .5 - g.z * .25));
            b.vapour = b.vapour && pc.pad > 0 && st > .6;
        }
    }
}

void launch(inout Spray s, Birth b, inout uint r) {
    float z = rnd(r);
    if (b.vapour) {
        s.kind = 1;
        s.vel = b.n * b.force * (.10 + .55 * z * z) + float3(rnd(r) - .5, rnd(r) * .8, rnd(r) - .5) * 1.6;
        s.size = .14 + .42 * sq(rnd(r));
        z = rnd(r);
        s.life = .7 + 3.2 * z * z;
    } else {
        s.vel = b.n * b.force * (.18 + .42 * rnd(r));
        s.size = lerp(.0035, .013, z * z * z);
        s.life = .5 + 1.4 * rnd(r);
    }
}

[shader("compute")] [numthreads(64, 1, 1)]
void spray_step(uint3 id: SV_DispatchThreadID) {
    if (id.x >= pc.n) return;
    Spray s = pc.spray[id.x];
    float dt = pc.dt;
    uint r = pcg(id.x * 7919 + pcg(pc.turn * 31));
    if (pc.fresh == 1) s.life = 0;
    s.pos.xz += pc.moved;
    if (s.life > 0) fly(s, dt);
    if (s.life <= 0) {
        s = {};
        s.seed = rnd(r);
        Birth b = {};
        b.vapour = id.x % 10 == 0;
        if (pc.falls_n > 0 && id.x % 4 != 1)
            born_at_fall(s, b, r);
        else
            born_at_stone(s, b, r);
        if (b.force > 0) launch(s, b, r);
    }
    if (s.life > 0 && ((id.x + pc.turn) % 4 == 0 || s.age <= dt))
        s.sun = shadowed(pc.f, s.pos, pc.f->sun_dir, .05, 200, 1) ? 0 : 1;
    pc.spray[id.x] = s;
}
