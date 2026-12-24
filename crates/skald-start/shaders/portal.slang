// Portal: a whirl in a glowing ring that opens and closes. For a flat square with UVs and a material with `veil`.
//
// materials.toml:
//     [portal]
//     veil = { opacity = 1, distort = 0.02 }
//     two_sided = true
//     shader = "portal"
// In a script:
//     go(function() tween(1.2, function(k) gate:shade{ open = k } end) end)
struct Values {
    float open = 1; // 0 is closed
    float3 rim = float3(2, 7, 16); // light of the ring
    float3 deep = float3(.01, .015, .05); // colour inside
    float spin = 60; // degrees per second
}

void surface(inout Surface s, Point p, Values v) {
    float2 q = p.uv * 2 - 1;
    float r = length(q);
    // The middle is ahead of the edge, that makes it a whirl
    float2 turned = rotate(q, p.time * v.spin + 260 * (1 - saturate(r)));
    float whirl = fbm(float3(turned * 3, p.time * .25), 4);
    float size = v.open * (.78 + .2 * (fbm(float3(q * 2.5, p.time * .8), 3) - .4));
    float inside = smoothstep(0, .03, size - r);
    float ring = exp(-abs(size - r) * 16) * saturate(v.open * 8) * smoothstep(1, .92, r);

    s.color = v.deep;
    s.opacity = max(inside * saturate(v.open * 8), ring);
    s.glow = v.rim * (ring + pow(whirl, 4) * inside * 2);
}
