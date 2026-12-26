#pragma once

static const uint AIR_SKY = 1;
static const uint AIR_CLOUDS = 2;
static const uint AIR_WEATHER = 4;
static const uint AIR_SOIL = 8;

struct Air {
    uint on;
    uint trans, multi, view;
    uint aerial, clouds, cloud_info, pano;
    uint cloud_shade, noise, fine, plan;
    uint roof, roof_far, soil, dome_share;
    float3 sun_dir;
    float haze;
    float3 sun_light;
    float ozone;
    float3 moon_dir;
    float moon_age;
    float3 moon_light;
    float stars;
    float3 key_light;
    float altitude;
    float3 star_x;
    float night;
    float3 star_y;
    float glow;
    float3 star_z;
    float moon_size;
    float4 cloud_a;
    float4 cloud_b;
    float3 front;
    float front_width;
    float cloud_low, cloud_high;
    float2 cloud_drift;
    float2 cloud_move;
    float2 shade_center;
    float shade_size, bank_y;
    float bank_h, bank;
    float lens, gust;
    float3 flash_pos;
    float flash;
    float3 flash_color;
    float bow;
    float rain, snow, hail, sand;
    float wet, pool, snow_depth, snow_line;
    float autumn, drip, key_y, melt;
    float2 wind;
    float2 drift;
    float3 rain_dir;
    float rain_speed;
    float3 rain_path;
    float roof_size;
    float roof_far_size;
    float soil_scale;
    float2 soil_corner;
    float3 sand_color;
    float dome_x;
    float3 snow_path;
    float dome_y;
    float2 cloud_lean;
    float2 dome_now;
#ifdef RASTER
    float4 roof_at;
    float4 roof_far_at;
#endif
};
