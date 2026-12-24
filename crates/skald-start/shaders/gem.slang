// Gem: ruby, emerald, amethyst. Facets inside break the light, and sparks jump when you move. Without any glass.
//
// materials.toml:
//     [ruby]
//     shader = "gem"
//     values = { color = [0.7, 0.02, 0.06] }
struct Values {
    float3 color = float3(.05, .5, .3); // colour of the stone
    float facets = 5; // per metre inside, 0.5 to 60
    float fire = .5; // colours at the breaks, 0 to 1
    float sparks = 1; // 0 to 4
    float clear = .6; // how deep the look goes, 0 to 1
}

/// Direction of the facet at this place inside
float3 facet(float3 q) {
    float3 id = floor(q);
    float3 best = 0;
    float near = 9;
    for (int k = 0; k < 8; k++) {
        float3 o = id + float3(k & 1, k >> 1 & 1, k >> 2);
        float3 r = float3(random(o), random(o + 19.7), random(o + 41.3));
        float3 d = o + (r - .5) * .8 - q;
        float l = dot(d, d);
        if (l < near) {
            near = l;
            best = r;
        }
    }
    return normalize(best * 2 - 1 + 1e-3);
}

void surface(inout Surface s, Point p, Values v) {
    float3 n = normalize(p.normal), to = refract(-p.view, n, .6);
    float3x3 back = transpose(p.turn);
    float3 way = mul(back, to), at = p.local * p.size * v.facets;
    // The look meets a facet, is thrown to another one, and leaves
    float bright = 1, first = 0;
    int bounces = p.ray ? 1 : 3;
    for (int k = 0; k < bounces; k++) {
        float3 f = facet(at);
        float turned = dot(way, f);
        if (k == 0) first = turned;
        bright *= .35 + 1.3 * turned * turned;
        way = way - f * turned * 2;
        at += way * (.6 + v.clear);
    }
    float lit = saturate(bright);
    // Thin rims let more light through than the middle
    s.color = saturate(v.color * (.12 + 1.6 * lit + edge(p, 2) * .5));
    float3 hue = .5 + .5 * cos(6.283 * (first * 2 + float3(0, .33, .67)));
    s.color = lerp(s.color, hue * lit, v.fire * .35 * smoothstep(.3, .8, lit));
    // The way out is up: light that falls in from above comes out here
    float spark = pow(saturate(dot(mul(p.turn, way), normalize(float3(.3, .9, .2)))), 40);
    s.glow = (v.color + .15) * spark * v.sparks * 2;
    s.normal = normalize(n + mul(p.turn, facet(p.local * p.size * v.facets * .6)) * .06);
    s.rough = .04;
    s.metal = 0;
}
