#pragma once
#include "math.slang"

static const float LEAF_KEPT = 118 / 255.;

bool keeps_normal(float pane) { return pane < 0; }
float3 to_seen_side(float3 n, float3 seen, bool keeps) { return and(!keeps, dot(n, seen) < 0) ? -n : n; }
bool is_kept(float special) { return abs(special - LEAF_KEPT) < .002; }
float3 far_side_of(float special, float3 n, float3 seen) { return is_kept(special) ? seen : n; }
float from_behind(float3 n, float3 seen, float3 light) {
    return max(saturate(-dot(seen, light)) - saturate(dot(n, light)), 0);
}
float leaf_thin(float sss) { return sss * (2.3 - 1.05 * sss); }
float3 leaf_tone(float3 c) { return max(lerp(float3(lum(c)), c, 1.25), 0) * 1.35; }
