#pragma once
#include "ground_maps.slang"
#include "raster_water_types.slang"

static const float WIDE = 9, NARROW = 3.4, TEXELS = 256;
static const uint2 QUAD[6] = { uint2(0, 0), uint2(1, 0), uint2(1, 1), uint2(0, 0), uint2(1, 1), uint2(0, 1) };

struct Sheet {
    float4 pos: SV_Position;
    [[vk::location(0)]] float3 world: WORLD;
    [[vk::location(1)]] float4 flow: FLOW;
    [[vk::location(2)]] float3 normal: NORMAL;
    [[vk::location(3)]] float2 uv: UV;
    [[vk::location(4)]] nointerpolation uint pool: POOL;
};

[shader("vertex")]
Sheet face_vs(uint vi: SV_VertexID, uint ii: SV_InstanceID) {
    Scene f = scene(pc.f);
    Piece a = piece_at(ii);
    uint q = vi / CORNERS;
    uint2 c = uint2(q % SIDE, q / SIDE) + QUAD[vi % CORNERS];
    Sheet o;
    o.pool = a.pool;
    if (a.rows == 0) {
        float2 p = a.at + a.size * float2(c) / SIDE;
        o.world = float3(p.x, pool_at(a.pool).level, p.y);
        o.flow = 0;
        o.normal = float3(0, 1, 0);
        o.uv = p;
    } else {
        Bank b = bank_at(min(a.first + c.y * a.rows * (SIDE + 1), a.last) + c.x);
        o.world = b.pos;
        o.flow = float4(b.flow, b.steep, b.turb);
        o.normal = b.normal;
        o.uv = b.uv;
    }
    o.pos = PLACED(mul(f.vp, float4(o.world, 1)));
    return o;
}

float4 ripples(float2 p, float2 q, float px) {
    float4 a = tile_at(p / WIDE, log2(max(px * TEXELS / WIDE, 1)));
    float4 b = tile_at(float2(q.y, -q.x) / NARROW, log2(max(px * TEXELS / NARROW, 1)));
    return float4(a.xy + float2(-b.y, b.x) * .8, (a.z + b.z) * .5, a.w);
}
float froth(float amount, float noise) {
    return smoothstep(.95 - amount * .9, 1.25 - amount * .7, noise + .35) * saturate(amount * 2);
}

[shader("fragment")]
float4 face_fs(Sheet v): SV_Target {
    Scene f = scene(pc.f);
    int2 px = int2(v.pos.xy);
    float bed = front_at(px);
    if (bed > v.pos.z) discard;
    Pool w = pool_at(v.pool);
    if (w.bound > 0 && water_at(f, v.world.xz) < w.level - .5) discard;
    float3 d = v.world - f.cam;
    float dist = max(length(d), 1e-3), steep = saturate(v.flow.z), speed = length(v.flow.xy);
    float down = abs(d.y) / dist, wide = dist * pixel_size(f) / max(max(down, steep), .12);
    float t = f.time, strong = w.waves * .16 + .02 * saturate(air(f).rain * 2);
    float4 r;
    if (speed > .03) {
        float2 p = float2(v.uv.x, v.uv.y - t * w.speed * 4.5), way = v.flow.xy / speed;
        r = ripples(p.yx, p.yx * float2(1.13, 1) + 5, wide);
        r.xy = way * r.x + float2(-way.y, way.x) * r.y;
        strong *= 1 + min(speed, 4) * .6 + v.flow.w * 2;
    } else {
        r = ripples(v.world.xz - float2(.62, .21) * t, v.world.xz + float2(.17, .43) * t, wide);
    }
    float2 slope = r.xy * strong * (1 - steep * .7);
    float3 n = normalize(normalize(v.normal) + float3(-slope.x, 0, -slope.y));
    float way = bed > 0 ? f.near / bed - f.near / v.pos.z : 1e3;
    float shore = smoothstep(.16, 0, way * dist * v.pos.z / f.near * down) * (.12 + min(speed, 2) * .34 + w.waves * .3);
    float fast = smoothstep(.06, .45, steep + (r.z - .5) * .2) * 1.15 + smoothstep(1.2, 3.5, speed) * .35;
    float foam = froth(saturate((shore + fast + v.flow.w * 1.1) * w.foam), r.z);
    return float4(oct_enc(n), foam, float(v.pool) + 1);
}
