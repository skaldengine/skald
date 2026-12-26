#define RASTER
#include "common.slang"
#include "portrait_types.slang"

struct Push {
    uint first;
    uint color;
    uint shape;
    uint inner;
    uint to_color;
    uint to_shape;
    uint to_inner;
};
PASS(Push);

#ifdef WEB
[[vk::binding(0, 2)]] Texture2D<float4> COLOR;
[[vk::binding(1, 2)]] Texture2D<float4> SHAPE;
[[vk::binding(2, 2)]] Texture2D<float4> INNER;
[[vk::binding(3, 2)]] [format("rgba16f")] WTexture2D<float4> TO_COLOR;
[[vk::binding(4, 2)]] [format("rgba8")] WTexture2D<float4> TO_SHAPE;
[[vk::binding(5, 2)]] [format("rgba8")] WTexture2D<float4> TO_INNER;
float4 color_at(uint2 px) { return COLOR.Load(int3(px, 0)); }
float4 shape_at(uint2 px) { return SHAPE.Load(int3(px, 0)); }
float4 inner_at(uint2 px) { return INNER.Load(int3(px, 0)); }
void keep(uint2 px, float4 color, float4 shape, float4 inner) {
    TO_COLOR.Store(px, color);
    TO_SHAPE.Store(px, shape);
    TO_INNER.Store(px, inner);
}
#else
float4 color_at(uint2 px) { return T2[pc.color].Load(int3(px, 0)); }
float4 shape_at(uint2 px) { return T2[pc.shape].Load(int3(px, 0)); }
float4 inner_at(uint2 px) { return T2[pc.inner].Load(int3(px, 0)); }
void keep(uint2 px, float4 color, float4 shape, float4 inner) {
    RW[pc.to_color][px] = color;
    RW[pc.to_shape][px] = shape;
    RW[pc.to_inner][px] = inner;
}
#endif

static const uint FINE = 4;

[shader("compute")] [numthreads(8, 8, 1)]
void shrink_sheet(uint3 id: SV_DispatchThreadID) {
    uint2 cell = id.xy / PORTRAIT_EDGE;
    if (any(cell > 1)) return;
    float4 color = 0, shape = 0, inner = 0;
    for (uint k = 0; k < FINE * FINE; k++) {
        uint2 at = id.xy * FINE + uint2(k % FINE, k / FINE);
        float4 c = color_at(at);
        color += float4(c.rgb * c.rgb, c.a);
        shape += shape_at(at);
        inner += inner_at(at);
    }
    uint pic = pc.first + cell.y * 2 + cell.x;
    uint2 to = uint2(pic % PORTRAIT_SIDE, pic / PORTRAIT_SIDE) * PORTRAIT_EDGE + id.xy % PORTRAIT_EDGE;
    float all = float(FINE * FINE);
    keep(to, color / all, shape / all, inner / all);
}
