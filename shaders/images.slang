#pragma once

#ifdef WEB
[[vk::binding(0, 1)]] Texture2DArray<float4> IMAGES_SMALL;
[[vk::binding(1, 1)]] Texture2DArray<float4> IMAGES_MIDDLE;
[[vk::binding(2, 1)]] Texture2DArray<float4> IMAGES_LARGE;
[[vk::binding(3, 1)]] Texture2DArray<float4> MAPS;
[[vk::binding(4, 1)]] Texture3D<float4> NOISE;
[[vk::binding(5, 1)]] SamplerState S_ANISO;
[[vk::binding(6, 1)]] SamplerState S_LINEAR;
[[vk::binding(7, 1)]] SamplerState S_POINT;
[[vk::binding(8, 1)]] SamplerState S_MIN;
[[vk::binding(9, 1)]] SamplerState S_REPEAT;
[[vk::binding(10, 1)]] Texture2DArray<float> SHADOWS;
[[vk::binding(11, 1)]] Texture3D<float4> FOG;
[[vk::binding(12, 1)]] Texture3D<float4> FAR_AIR;
[[vk::binding(13, 1)]] Texture3D<float4> CLOUDS_LARGE;
[[vk::binding(14, 1)]] Texture3D<float4> CLOUDS_FINE;

struct Image {
    uint size, layer;
    float4 SampleLevel(SamplerState s, float2 uv, float level) {
        float3 at = float3(uv, layer);
        switch (size) {
        case 0: return IMAGES_SMALL.SampleLevel(s, at, level);
        case 1: return IMAGES_MIDDLE.SampleLevel(s, at, level);
        default: return IMAGES_LARGE.SampleLevel(s, at, level);
        }
    }
    float4 SampleGrad(SamplerState s, float2 uv, float2 dx, float2 dy) {
        float3 at = float3(uv, layer);
        switch (size) {
        case 0: return IMAGES_SMALL.SampleGrad(s, at, dx, dy);
        case 1: return IMAGES_MIDDLE.SampleGrad(s, at, dx, dy);
        default: return IMAGES_LARGE.SampleGrad(s, at, dx, dy);
        }
    }
    float4 GatherRed(SamplerState s, float2 uv) {
        float3 at = float3(uv, layer);
        switch (size) {
        case 0: return IMAGES_SMALL.GatherRed(s, at);
        case 1: return IMAGES_MIDDLE.GatherRed(s, at);
        default: return IMAGES_LARGE.GatherRed(s, at);
        }
    }
};
struct Map {
    uint layer;
    float4 SampleLevel(SamplerState s, float2 uv, float level) {
        return MAPS.SampleLevel(s, float3(uv, layer), level);
    }
    float4 Load(int3 at) { return MAPS.Load(int4(at.xy, layer, at.z)); }
};
struct Volume {
    uint id;
    void GetDimensions(out uint w, out uint h, out uint n) {
        switch (id) {
        case 0: NOISE.GetDimensions(w, h, n); break;
        case 1: FOG.GetDimensions(w, h, n); break;
        case 2: FAR_AIR.GetDimensions(w, h, n); break;
        case 3: CLOUDS_LARGE.GetDimensions(w, h, n); break;
        default: CLOUDS_FINE.GetDimensions(w, h, n); break;
        }
    }
    float4 SampleLevel(SamplerState s, float3 at, float level) {
        switch (id) {
        case 0: return NOISE.SampleLevel(s, at, level);
        case 1: return FOG.SampleLevel(s, at, level);
        case 2: return FAR_AIR.SampleLevel(s, at, level);
        case 3: return CLOUDS_LARGE.SampleLevel(s, at, level);
        default: return CLOUDS_FINE.SampleLevel(s, at, level);
        }
    }
};
Volume volume(uint id) { return { id }; }
struct ShadowMap {
    uint layer;
    float4 GatherRed(SamplerState s, float2 uv) { return SHADOWS.Gather(s, float3(uv, layer)); }
};
Image image(uint id) { return { id >> 16, id & 0xffff }; }
Map map(uint id) { return { id }; }
ShadowMap shadow_map(uint id) { return { id }; }
Texture3D<float4> noise_volume() { return NOISE; }
float tex_size(uint id) { return float(512u << (id >> 16)); }
uint2 image_size(uint id) { return 512u << (id >> 16); }
#else
[[vk::binding(0, 0)]] Texture2D<float4> T2[];
[[vk::binding(0, 0)]] Texture3D<float4> T3[];
[[vk::binding(0, 0)]] Texture2D<uint> TU[];
[[vk::binding(1, 0)]] WTexture2D<float4> RW[];
[[vk::binding(1, 0)]] WTexture3D<float4> RW3[];
[[vk::binding(2, 0)]] SamplerState SMP[];

#define S_ANISO SMP[0]
#define S_LINEAR SMP[1]
#define S_POINT SMP[2]
#define S_MIN SMP[3]
#define S_REPEAT SMP[4]

[ForceInline] Texture2D<float4> image(uint id) { return T2[NonUniformResourceIndex(id)]; }
[ForceInline] Texture2D<float4> map(uint id) { return T2[id]; }
[ForceInline] Texture3D<float4> volume(uint id) { return T3[id]; }
[ForceInline] Texture2D<float4> shadow_map(uint id) { return T2[NonUniformResourceIndex(id)]; }
[ForceInline] Texture3D<float4> noise_volume() { return T3[0]; }
float tex_size(uint id) {
    uint w, h;
    T2[NonUniformResourceIndex(id)].GetDimensions(w, h);
    return float(max(w, h));
}
uint2 image_size(uint id) {
    uint w, h;
    T2[NonUniformResourceIndex(id)].GetDimensions(w, h);
    return uint2(w, h);
}
#include "image_access.slang"
#endif
float tex_level(uint id, float px) { return max(0, log2(tex_size(id) / px)); }
