// Cosmos: the thing is a window into a sky full of stars and coloured clouds, wherever you stand. For a cloak or a gate.
//
// materials.toml:
//     [cloak]
//     shader = "cosmos"
struct Values {
    float3 cloud = float3(.5, .12, .9); // colour of the clouds
    float3 second = float3(.05, .45, .9); // colour of others behind them
    float light = 1; // how bright it all is, 0 to 6
    float stars = .5; // how many, 0 to 1
    float size = 1; // of clouds and stars, 0.2 to 5
    float drift = .01; // how fast it turns, 0 to 0.2
    float3 rim = float3(.6, .8, 2); // colour of the edge
}

/// One layer of stars in this direction
float3 stars(float3 q, float dense, float time) {
    float3 id = floor(q), d = frac(q) - .5;
    float3 r = float3(random(id), random(id + 19.7), random(id + 41.3));
    float l = length(d - (r - .5) * .6);
    float beat = .75 + .25 * sin(time * (1 + r.x * 3) + r.y * 40);
    float there = step(random(id + 7), dense);
    return lerp(float3(1, .75, .5), float3(.6, .8, 1), r.z) * smoothstep(.09, 0, l) * beat * there * (r.x + .3);
}

void surface(inout Surface s, Point p, Values v) {
    // Only the direction counts, not the place: so the sky stays where it is while the thing moves
    float3 way = -p.view;
    way.xz = rotate(way.xz, p.time * v.drift * 57.3);
    float3 q = way * 2.2 / max(v.size, .05);
    float a = fbm(q + fbm(q * 1.7, 3) * .9, 5), b = fbm(q * 1.4 + 11, 4);
    float3 c = v.cloud * pow(smoothstep(.42, .85, a), 1.5) * 2 + v.second * smoothstep(.5, .9, b) * .8 + .004;
    if (!p.ray) {
        c += stars(q * 14, v.stars * .5, p.time) * 3;
        c += stars(q * 29 + 5, v.stars * .6, p.time) * 1.2;
    }
    s.color = 0;
    s.metal = 0;
    s.rough = .5;
    s.glow = (c + v.rim * pow(edge(p, 4), 1.2) * .5) * v.light;
}
