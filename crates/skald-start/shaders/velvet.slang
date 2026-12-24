// Velvet: dark where you look straight at it, bright at the edge, and a hand has stroked it here and there.
//
// materials.toml:
//     [curtain]
//     shader = "velvet"
//     values = { color = [0.25, 0.01, 0.03] }
// The engine has cloth with threads and folds of its own, see `fabric` in skald docs materials.
struct Values {
    float3 color = float3(.05, .02, .2); // colour of the pile
    float3 sheen = float3(.5, .4, .9); // colour of the edge
    float soft = .8; // strength of the sheen, 0 to 2
    float stroked = .5; // traces where the pile lies the other way, 0 to 1
    float traces = 2.5; // per metre, 0.2 to 20
}

void surface(inout Surface s, Point p, Values v) {
    float3 q = p.local * v.traces;
    // Long, bent patches in which all hairs lie to one side
    float bent = fbm(q * float3(1, .35, 1) + fbm(q * .5, 2) * 1.8, 3);
    float lies = smoothstep(.42, .58, bent) * 2 - 1;
    float3 way = normalize(cross(p.normal, float3(.3, .1, 1)) + 1e-3);
    float3 n = normalize(p.normal + way * lies * v.stroked * .35);
    float rim = pow(1 - saturate(abs(dot(n, p.view))), 2.2);
    float hair = (noise(p.local * 700) - .5) * saturate(1 - p.pixel() * 500);
    float3 shine = v.sheen * (v.color * 2 + rim * .3) * rim * v.soft;
    s.color = saturate(v.color * (.55 + hair * .5) + shine);
    s.normal = n;
    s.rough = 1;
    s.metal = 0;
}
