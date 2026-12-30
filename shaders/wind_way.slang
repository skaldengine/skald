#pragma once

static const float3 WIND_WAY = float3(.9, -.10, .4);
static const float3 SWAY_WAY = float3(.93, 0, .37);
static const float2 WIND_HIGH =
    float2(SWAY_WAY.z, -SWAY_WAY.x) * (WIND_WAY.y / (WIND_WAY.x * SWAY_WAY.z - WIND_WAY.z * SWAY_WAY.x));

float3 blown_from(float2 away) { return float3(away.x, dot(away, WIND_HIGH), away.y); }
float2 blown_to(float3 o) { return o.xz + WIND_HIGH * ((o.y - dot(o.xz, WIND_HIGH)) / dot(WIND_HIGH, WIND_HIGH)); }
