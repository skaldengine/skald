// NAME: small rings of light. Write here what it is for, the first line shows up in the list.
//
// effects/rings.toml:
//     [[emitter]]
//     shader = "NAME"
struct Values {
    float3 light = float3(1, 3, 5); // colour of a ring
    float width = .25; // of its line, .02 to .7
}

float4 particle(Particle p, Values v) {
    float ring = smoothstep(v.width, 0, abs(length(p.uv) - .7));
    // The first three are light that is added, the last one hides what is behind
    return float4(v.light * p.color.rgb * ring, 0) * p.color.a;
}
