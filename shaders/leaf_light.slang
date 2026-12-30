#pragma once
#include "math.slang"

float leaf_thin(float sss) { return sss * (2.3 - 1.05 * sss); }
float3 leaf_tone(float3 c) { return max(lerp(float3(lum(c)), c, 1.25), 0) * 1.35; }
