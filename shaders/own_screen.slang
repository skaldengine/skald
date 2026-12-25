#pragma once
#include "math.slang"
#include "own_api.slang"
#include "own_sight.slang"
#include "view.slang"

namespace own {

struct Pixel {
    float2 uv;
    float3 color;
    int2 id;
    float2 size;
    float2 texel;
    float distance;
    float3 world;
    float3 view;
    float3 eye;
    bool sky;
    float white;
    float time;
    float dt;
    float3 sun, sun_dir;
    int turn, turns;
    bool first;

    Frame* f;
    uint2* visible;
    uint* things;
    uint count;
    uint image, depth, normals, motion, albedo, material, vis;
    uint mine, shade, near_light, mirror;

    float depth_of(float2 q) { return T2[depth].SampleLevel(S_POINT, saturate(q), 0).x; }
    float3 at(float2 q) { return T2[image].SampleLevel(S_LINEAR, saturate(q), 0).rgb; }
    float4 old(float2 q) { return mine == NONE ? float4(0) : T2[mine].SampleLevel(S_LINEAR, saturate(q), 0); }
    float4 old_cell(int2 c) {
        return mine == NONE ? float4(0) : T2[mine].Load(int3(clamp(c, int2(0), int2(size) - 1), 0));
    }
    float lit_at(float2 q) { return T2[shade].SampleLevel(S_LINEAR, saturate(q), 0).x; }
    float3 around_at(float2 q) { return T2[near_light].SampleLevel(S_LINEAR, saturate(q), 0).rgb; }
    float3 mirror_at(float2 q) { return T2[mirror].SampleLevel(S_LINEAR, saturate(q), 0).rgb; }
    Hit ray(float3 from, float3 dir, float far = 100) { return own_look(f, from, dir, far); }
    bool free(float3 a, float3 b) { return own_free(f, a, b); }
    float3 world_at(float2 q) { return world_of(f, saturate(q), depth_of(q)); }
    float distance_at(float2 q) { return length(world_at(q) - f->cam); }
    float3 normal_at(float2 q) {
        if (depth_of(q) <= 0) return 0;
        return oct_dec(T2[normals].SampleLevel(S_POINT, saturate(q), 0).xy * 2 - 1);
    }
    float2 motion_at(float2 q) {
        float2 m = T2[motion].SampleLevel(S_POINT, saturate(q), 0).xy;
        if (any(m != 0) || depth_of(q) > 0) return -m;
        float4 o = mul(f->vp_prev, float4(world_at(q), 1));
        return o.w > 0 ? saturate(q) - (o.xy / o.w * .5 + .5) : float2(0);
    }
    float3 base_at(float2 q) {
        return depth_of(q) > 0 ? T2[albedo].SampleLevel(S_POINT, saturate(q), 0).rgb : float3(0);
    }
    float rough_at(float2 q) { return T2[material].SampleLevel(S_POINT, saturate(q), 0).x; }
    float metal_at(float2 q) { return T2[material].SampleLevel(S_POINT, saturate(q), 0).y; }
    uint known_at(float2 q) {
        uint n = TU[vis].Load(int3(clamp(int2(saturate(q) * f->res), int2(0), int2(f->res) - 1), 0));
        if (n == 0) return 0;
        uint t = visible[(n - 1) >> 7].x & 0x1fffff;
        return t < count ? things[t] : 0;
    }
    uint thing_at(float2 q) { return known_at(q) & 0xffffff; }
    uint mark_at(float2 q) { return known_at(q) >> 24; }
};
}
