#define RASTER
#include "ambient.slang"
#include "ground_maps.slang"
#include "mask.slang"
#include "noise.slang"
#include "sun_shadow.slang"
#include "view.slang"

struct Push {
    Frame* f;
    Fall* falls;
    uint depth;
};
[[vk::push_constant]] Push pc;

static const float2 CORNER[6] = { float2(-1, -1), float2(1, -1), float2(1, 1), float2(-1, -1), float2(1, 1),
    float2(-1, 1) };
static const float DRAG = 1.1;

struct Wet {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 uv: UV;
    [[vk::location(1)]] nointerpolation float4 color: COLOR;
    [[vk::location(2)]] nointerpolation float seed: SEED;
    [[vk::location(3)]] float w: W;
    [[vk::location(4)]] float2 at: AT;
};
struct Flown {
    float3 pos;
    float3 vel;
    float age;
    float life;
    float size;
};
Flown flown(Frame* f, Fall a, uint own, bool puff) {
    uint s = pcg(own);
    Flown o;
    o.life = puff ? lerp(1.2, 3.6, rnd(s)) : lerp(.4, 1.3, rnd(s));
    float turns = f->time / o.life + rnd(s);
    o.age = frac(turns) * o.life;
    s = pcg(own * 31 + uint(turns));
    float3 aside = float3(-a.dir.y, 0, a.dir.x), ahead = float3(a.dir.x, 0, a.dir.y);
    float force = min(sqrt(19.6 * max(a.top.y - a.base.y, .1)), 11), across = (rnd(s) + rnd(s) - 1) * .55 * a.width;
    o.pos = a.base + aside * across + ahead * (rnd(s) * 1.1 - .1) + float3(0, .05, 0);
    float3 n = normalize(ahead * (.35 + .9 * rnd(s)) + aside * (rnd(s) - .5) * 2.4 + float3(0, .9, 0));
    float z = rnd(s), t = o.age;
    if (puff) {
        o.vel = n * force * (.10 + .45 * z * z) + float3(0, rnd(s) * .7, 0);
        float gone = (1 - exp(-DRAG * t)) / DRAG;
        o.pos += o.vel * gone + float3(.5, 0, .22) * f->wind * (t - gone);
        o.size = (.3 + .7 * sq(rnd(s))) * (1 + t * 1.5);
    } else {
        o.vel = n * force * (.18 + .42 * z);
        o.pos += o.vel * t - float3(0, 4.9 * t * t, 0);
        o.vel.y -= 9.8 * t;
        o.size = lerp(.005, .018, pow(rnd(s), 3));
    }
    return o;
}
bool still(Frame* f, float2 a, float2 b, out float level) {
    float there = water_at(f, b);
    level = (water_at(f, a) + there) * .5;
    return there > -9000 && abs(there - level) < .2;
}
Wet froth_at(Frame* f, Fall a, uint vi, uint who) {
    Wet o = {};
    float2 q = CORNER[vi], aside = float2(-a.dir.y, a.dir.x), heart = a.base.xz + a.dir * a.width * .45;
    float level;
    if (!still(f, heart, heart + a.dir * a.width * .5, level) || abs(level - a.base.y) > .7) return o;
    o.at = q * a.width * float2(.95, 1.1);
    float2 p = heart + aside * o.at.x + a.dir * o.at.y;
    float3 at = float3(p.x, level + .04, p.y), mid = float3(heart.x, level + .3, heart.y);
    float sun = sun_in_air(f, mid, a.width * .3) * saturate(f->sun_dir.y);
    float3 c = ambient_foam(f, mid, normalize(f->cam - mid)) * .8 + f->sun_color * sun * .24;
    o.uv = q;
    o.seed = -1 - float(who);
    o.pos = mul(f->vp, float4(at, 1));
    o.w = o.pos.w;
    o.color = float4(c, .85);
    return o;
}
float ridge(float3 p) { return sq(sq(1 - abs(vnoise(p) * 2 - 1))); }
float froth(Wet v, float t) {
    float2 p = v.at - float2(0, t * .5) + v.seed * 13;
    float3 q = float3(p, t * .3);
    q.xy += (float2(vnoise(q * float3(2, 2, 1)), vnoise(q * float3(2, 2, 1) + 19)) - .5) * .35;
    float web = ridge(q * float3(2.3, 2.3, 1)) * .6 + ridge(q * float3(5.1, 5.1, 1.5) + 7) * .5;
    float wide = vnoise(q * float3(.9, .9, .6) + 3), grain = vnoise(q * float3(12, 12, 2));
    float near = smoothstep(1, .05, length(v.uv));
    float milk = smoothstep(.3, .95, wide * .55 + vnoise(q * float3(3.4, 3.4, 1) + 5) * .45 + near * .35 - .1);
    float lace = smoothstep(.07, .7, web * (.35 + .65 * grain) * (.45 + 1.1 * wide) * near);
    return saturate(lace * .7 + milk * (.3 + .4 * grain) * near) * smoothstep(0, .35, near);
}
[shader("vertex")]
Wet spray_vs(uint vi: SV_VertexID, uint who: SV_InstanceID) {
    Frame* f = pc.f;
    Wet o = {};
    Fall a = pc.falls[who];
    uint k = vi / 6;
    if (k == 0) return froth_at(f, a, vi, who);
    bool puff = k % 12 == 6;
    Flown s = flown(f, a, k + who * 7919, puff);
    float3 v = f->cam - s.pos, rt = float3(f->view[0].xyz), up = float3(f->view[1].xyz);
    float d = max(length(v), 1e-3), alpha;
    if (!puff && s.pos.y < a.base.y - .05) return o;
    v /= d;
    float2 q = CORNER[vi % 6];
    o.uv = q;
    o.seed = puff ? frac(k * .618034 + who * .37) + 1 : 0;
    if (puff) {
        s.size = min(s.size, d * .25);
        alpha = .21 * smoothstep(0, .25, s.age) * smoothstep(0, .9, s.life - s.age) / (1 + s.age * .7);
        alpha *= smoothstep(.4, 2, d);
    } else {
        float px = s.size / (pixel_size(f) * d), l = max(length(s.vel), .01);
        s.size *= clamp(1 / px, 1, 1e4);
        alpha = saturate(px) * .85 * smoothstep(.6, 2.2, d);
        float3 dir = s.vel / l, side = cross(dir, v);
        if (dot(side, side) > 1e-5) {
            rt = normalize(side);
            up = dir * (1 + l * .006 / s.size);
        }
    }
    float ahead = pow(saturate(dot(-v, f->sun_dir)), 6), sun = sun_in_air(f, s.pos, max(s.size, .1));
    float3 c = ambient_foam(f, s.pos, v) + f->sun_color * sun * (.12 + .30 * ahead);
    o.pos = mul(f->vp, float4(s.pos + (rt * q.x + up * q.y) * s.size, 1));
    o.w = o.pos.w;
    o.color = float4(c, alpha);
    return o;
}
[shader("fragment")]
Over spray_fs(Wet v) {
    Frame* f = pc.f;
    float r = length(v.uv), z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x;
    float room = (z <= 0 ? SKY_FAR : f->near / z) - v.w;
    if (r > 1 || room < 0) discard;
    float a = smoothstep(1, .25, r);
    if (v.seed < 0) {
        a = froth(v, f->time) * saturate(room * 6);
    } else if (v.seed > 0) {
        float n = vnoise(float3(v.uv * 1.8 + v.seed * 40, f->time * .4)) * .65
            + vnoise(float3(v.uv * 4.1 - v.seed * 23, f->time * .6)) * .35;
        a = smoothstep(1, .15, r) * smoothstep(.22, .75, n + .28 * (1 - r)) * saturate(room * 2.2);
    }
    a = saturate(a * v.color.a);
    return over(f, float4(v.color.rgb * a, a));
}
