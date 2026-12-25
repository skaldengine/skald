// Ice on a stone. `melt` lets it go, cracks and all.
struct Values {
    float melt = 0; // 0 is frozen, 1 is wet stone
    float3 rim = float3(.25, .6, 1); // light at the edge
    float scale = 3; // cracks per metre
}

void surface(inout Surface s, Point p, Values v) {
    float2 c = cells(p.local * v.scale);
    // A crack that is finer than a pixel would flicker, so it fades out far away
    float seen = saturate(.1 / (v.scale * max(p.pixel(), 1e-4)));
    float crack = smoothstep(.12, 0, c.y - c.x) * (1 - v.melt) * seen;
    s.color = lerp(s.color * (1 - .4 * v.melt), float3(.75, .88, .95), (1 - v.melt) * .8);
    s.color *= 1 - crack * .5;
    s.rough = lerp(.25, .08, v.melt);
    s.glow = v.rim * edge(p, 4) * (1 - v.melt) * .6;
}
