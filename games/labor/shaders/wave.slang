// A ring of light that breaks up into rays while it runs outwards.
struct Values {
    float rays = 5; // per metre
}

float4 ribbon(Ribbon r, Values v) {
    float crest = smoothstep(0, .8, r.uv.y) * smoothstep(1, .85, r.uv.y);
    float ray = noise(float3(r.way * v.rays, r.time * 1.5, 0));
    float broken = lerp(1, smoothstep(.35, .7, ray), saturate(r.uv.x * 2));
    return float4(r.color.rgb * crest * broken, 0) * (1 - r.uv.x) * r.color.a;
}
