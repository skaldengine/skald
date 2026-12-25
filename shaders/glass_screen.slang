#pragma once
#include "glass_types.slang"

struct Spot {
    bool any;
    float t, w;
    float2 at;
};
static const float SKYWARD = 1e4;

float depth_at(Frame* f, float2 at) { return f->near / max(T2[pc.s->depth].SampleLevel(S_POINT, at, 0).x, 1e-7); }
bool place_of(Frame* f, float3 p, out float2 at, out float w) {
    float4 q = mul(f->vp, float4(p, 1));
    w = q.w;
    at = q.xy / max(q.w, 1e-6) * .5 + .5;
    return q.w > f->near && all(at > .002) && all(at < .998);
}
Spot pictured(Frame* f, float3 o, float3 d, float guess, float loose, bool sure) {
    float3 e = -float3(f->view[2].xyz);
    float from = dot(o - f->cam, e), ahead_ = dot(d, e);
    Spot s = {};
    if (ahead_ < .12) return s;
    s.t = guess;
    for (uint k = 0; k < 4; k++) {
        if (!place_of(f, o + d * s.t, s.at, s.w)) return s;
        float z = depth_at(f, s.at);
        if (abs(z - s.w) < s.w * loose + .006) {
            s.any = true;
            break;
        }
        s.t = (z - from) / ahead_;
        if (s.t < .002) return s;
    }
    if (!s.any || !sure) return s;
    for (uint j = 1; j < 4; j++) {
        float2 at;
        float w;
        if (!place_of(f, o + d * min(s.t, 100) * (j * .25), at, w) || depth_at(f, at) < w * .99 - .004) {
            s.any = false;
            break;
        }
    }
    return s;
}
