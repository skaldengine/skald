// Water in a stone basin. It reads its waves from the memory of ripple.slang, `[[compute]]` "ripples" of the scene.
struct Values {
    Grid ripples;
    float half = .82; // from the middle to the rim, in metres of the model
    float3 deep = float3(.01, .03, .035); // colour of the water
}

void surface(inout Surface s, Point p, Values v) {
    float2 q = p.local.xz;
    float wet = smoothstep(.02, -.02, max(abs(q.x), abs(q.y)) - v.half) * step(.6, p.normal.y);
    float2 uv = q / (v.half * 2) + .5;
    float e = 1.5 / max(v.ripples.size.x, 1);
    float2 slope = float2(
        v.ripples.at(uv + float2(e, 0)).x - v.ripples.at(uv - float2(e, 0)).x,
        v.ripples.at(uv + float2(0, e)).x - v.ripples.at(uv - float2(0, e)).x);
    s.color = lerp(s.color, v.deep, wet);
    s.rough = lerp(s.rough, .03, wet);
    s.normal = normalize(lerp(s.normal, normalize(float3(-slope.x, .25, -slope.y)), wet));
}
