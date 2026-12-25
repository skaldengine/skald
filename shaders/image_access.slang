#pragma once

static const uint RW_READS = 16384;

float4 rw_load(uint image, int2 at) { return T2[RW_READS + image].Load(int3(at, 0)); }

extension WTexture2D<float4> {
    __subscript(uint2 at) -> float4 {
        [ForceInline] [nonmutating]
        set(float4 value) { Store(at, value); }
    }
}
extension WTexture3D<float4> {
    __subscript(uint3 at) -> float4 {
        [ForceInline] [nonmutating]
        set(float4 value) { Store(at, value); }
    }
}
