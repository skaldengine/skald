#pragma once
#include "math.slang"

static const float SUN_GLOW = 12;

float3 sun_spread(float3 disc, float3 bright, float far, float through) {
    if (far >= SUN_GLOW) return 0;
    through = saturate(through);
    float sharp = pow(through, 5), wide = lerp(3, 1.5, through), rim = exp(-(2 + 14 * sq(through)) * max(far - 1, 0));
    float soft = .014 / sq(1 + sq(far / wide)) * sq(1 - far / SUN_GLOW);
    return disc * sq(sharp) + bright * (1 - sharp) * (sharp * rim + through * soft);
}
