// A stone that burns away from above: there is nothing beyond the line, and just before it everything glows.
struct Values {
    float height = 9; // height of the fire in metres above the foot of the model, everything above is gone
    float torn = .7; // how uneven the edge is, in metres
    float3 fire = float3(12, 3.5, .5); // colour of the edge
}

float over(Point p, Values v) { return p.local.y + (fbm(p.local * 2.5, 3) - .5) * v.torn - v.height; }

bool hole(Point p, Values v) { return over(p, v) > 0; }

void surface(inout Surface s, Point p, Values v) {
    float below = -over(p, v);
    s.color *= lerp(.08, 1, smoothstep(.02, .45, below));
    s.rough = lerp(.95, s.rough, smoothstep(.02, .45, below));
    s.glow = v.fire * exp(-max(below, 0) * 28);
}
