// The missing half of a column, made of light. It grows out of the break.
struct Values {
    float grown = 0; // 0 is nothing, 1 is the whole column
    float foot = 1.2; // where it begins and ends, in metres above the foot of the model
    float top = 3.7;
    float3 light = float3(1.5, 5, 9); // colour of the front
}

void surface(inout Surface s, Point p, Values v) {
    float2 c = cells(p.local * 5);
    float front = lerp(v.foot, v.top + .3, v.grown) - c.x * .3;
    float there = front - p.local.y;
    float mesh = smoothstep(.08, 0, c.y - c.x);
    s.opacity *= smoothstep(0, .05, there) * smoothstep(v.foot, v.foot + .4, p.local.y) * (.5 + .5 * mesh);
    s.glow += v.light * (exp(-max(there, 0) * 9) * (1 - .95 * v.grown) + mesh * .12);
}
