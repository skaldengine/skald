// A rock that breathes: `move` pushes its points outwards, `surface` lets the veins glow in the same rhythm.
struct Values {
    float deep = .07; // how far it swells, in metres
    float pace = .25; // breaths per second
    float3 veins = float3(4, .9, .2); // light between the plates
}

float breath(float time, float pace, float seed) { return .5 + .5 * sin((time * pace + seed) * 6.2832); }

float3 move(Point p, Values v) {
    float swell = noise(p.local * 2 + p.seed * 9) * breath(p.time, v.pace, p.seed);
    return normalize(p.world - p.at) * v.deep * swell;
}

void surface(inout Surface s, Point p, Values v) {
    float2 c = cells(p.local * 2.2);
    float vein = smoothstep(.09, 0, c.y - c.x);
    s.color *= 1 - .6 * vein;
    s.glow = v.veins * vein * (.15 + .85 * breath(p.time, v.pace, p.seed));
}
