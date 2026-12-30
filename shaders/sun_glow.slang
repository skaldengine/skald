#pragma once
#include "math.slang"

static const float SUN_GLOW = 12;

float3 sun_spread(float3 disc, float3 bright, float far, float through) {
    if (far >= SUN_GLOW) return 0;
    float sharp = pow(saturate(through), 20), wide = lerp(3, 1.5, saturate(through));
    float soft = .014 / sq(1 + sq(far / wide)) * sq(1 - far / SUN_GLOW);
    return disc * sharp + bright * through * (1 - sharp) * soft;
}
