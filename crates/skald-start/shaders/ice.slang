// Ice: clear and deep, cracks lie at several depths below the surface and move against each other when you walk past.
//
// materials.toml:
//     [ice]
//     shader = "ice"
struct Values {
    float3 color = float3(.32, .6, .72); // colour of the deep
    float depth = .25; // how deep one can see into it, in metres, 0.02 to 2
    float cracks = 1.6; // per metre, 0.2 to 10
    float white = .7; // how clearly the cracks show, 0 to 1
    float frost = .35; // how much of it is covered with frost, 0 to 1
    float melt = 0; // 0 is dry and cold, 1 is wet, 0 to 1
}

void surface(inout Surface s, Point p, Values v) {
    // The way of the look into the ice, in metres of the model. It is bent at the surface as in real ice
    float3 n = normalize(p.normal), in_world = refract(-p.view, n, .76);
    float3 way = mul(transpose(p.turn), in_world) / max(p.size, 1e-4);
    float down = max(-dot(in_world, n), .2), px = p.pixel() * v.cracks;

    float seen = 0;
    int layers = p.ray ? 1 : 3;
    for (int k = 0; k < layers; k++) {
        float deep = v.depth * (k + .3) / 3;
        float3 q = (p.local + way * deep / down) * v.cracks * (1 + k * .35) + k * 17.3;
        q += (noise(q * 2.2) - .5) * .5;
        float2 c = cells(q);
        seen += smoothstep(.05 + px, 0, c.y - c.x) * (1 - k * .3);
    }
    float cloud = fbm(p.local * v.cracks * .8 + way * v.depth, 3);
    s.color = lerp(v.color * (.35 + .5 * cloud), float3(.8, .92, .97), saturate(seen * v.white * .6));

    // Frost sits in patches, and more on what faces up
    float grain = noise(p.local * 90);
    float cover = fbm(p.local * 3 + 9, 4) + n.y * .12 + (grain - .5) * .12 * saturate(1 - p.pixel() * 60);
    float frost = smoothstep(.72 - v.frost * .6, .82 - v.frost * .5, cover) * saturate(v.frost * 8) * (1 - v.melt);
    s.color = lerp(s.color, float3(.84, .9, .94), frost * .85);
    s.rough = lerp(lerp(.09, .03, v.melt), .75, frost);
    s.metal = 0;
    // A little of the light comes back out of the depth
    s.glow = v.color * v.color * (1 - frost) * edge(p, 2) * .06;
}
