#pragma once

struct Paint {
    float3 flip;
    float metal;
    float rough;
    float coat_rough;
    float flakes;
    float flake_size;
    float peel;
    float coat;
};
static const uint M_PAINT = 1u << 25;
static const uint M_PLAIN = 1u << 26;
