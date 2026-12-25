#pragma once

struct Contact {
    uint height, color, tilt;
    uint far_height, far_color, far_tilt;
    float2 size;
    float reach, creep, dirt, damp;
    float3 dust_color;
    float dust;
    float litter;
    float pad0;
    float2 pad1;
};
