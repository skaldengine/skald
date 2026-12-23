// A glowing flake that cools down: bright in the middle, torn at the edge, ash in the end.
struct Values {
    float3 hot = float3(14, 4.5, .8); // colour while it glows
    float heat = 1; // 0 is cold ash
}

float4 particle(Particle p, Values v) {
    float r = length(p.uv) + noise(float3(p.uv * 2.5, p.random * 50 + p.age * 2)) * .6;
    float body = smoothstep(1, .55, r);
    float glow = v.heat * pow(1 - p.age, 2);
    float3 ash = p.color.rgb * p.light;
    return float4((ash + v.hot * glow) * body, body) * p.color.a * p.soft;
}
