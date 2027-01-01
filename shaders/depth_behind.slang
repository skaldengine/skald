#pragma once

interface IFarthest {
    float farthest(float2 uv, float mip);
}
struct Squares {
    float2 first, last, dots;
};

Squares squares(float2 lo, float2 hi, uint2 size, uint mip) {
    Squares s;
    s.dots = float2(max(size >> mip, 1));
    s.first = floor(min(lo * s.dots, s.dots - 1));
    s.last = floor(min(hi * s.dots, s.dots - 1));
    return s;
}
float2 ball_ends(float x, float w, float r, float scale) {
    float rest = max(w * w - r * r, 1e-6), side = r * sqrt(x * x + rest);
    return float2(x * w - side, x * w + side) / rest * scale * .5 + .5;
}

bool ball_behind<D: IFarthest>(D depths, float4 q, float r, float2 scale, float near, uint2 size, uint mips) {
    if (q.w <= r) return false;
    float2 x = ball_ends(q.x / scale.x, q.w, r, scale.x), y = ball_ends(q.y / scale.y, q.w, r, scale.y);
    float2 edge = .1 / float2(size), lo = saturate(float2(x.x, y.x) - edge), hi = saturate(float2(x.y, y.y) + edge);
    if (any(hi <= lo)) return false;
    float2 px = (hi - lo) * float2(size);
    uint whole = uint(ceil(log2(max(max(px.x, px.y), 1))));
    if (whole >= mips) return false;
    uint mip = max(whole, 2) - 2;
    Squares s = squares(lo, hi, size, mip);
    if (any(s.last - s.first > 3)) s = squares(lo, hi, size, ++mip);
    float2 a = (s.first + 1) / s.dots, b = max(s.last, s.first + 1) / s.dots;
    float z = min(min(depths.farthest(a, mip), depths.farthest(b, mip)),
        min(depths.farthest(float2(a.x, b.y), mip), depths.farthest(float2(b.x, a.y), mip)));
    return near / max(q.w - r, near) < z;
}
