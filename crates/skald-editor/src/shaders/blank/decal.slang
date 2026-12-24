// NAME: a glowing ring. Write here what it is for, the first line shows up in the list.
//
// materials.toml:
//     [NAME]
//     decal = { angle = 60 }
//     shader = "NAME"
struct Values {
    float3 light = float3(6, 2, .4); // colour of the ring
    float width = .1; // of the ring, .02 to .5
}

void decal(inout Surface s, Point p, Values v) {
    float r = length(p.uv - .5) * 2;
    float ring = smoothstep(v.width, 0, abs(r - .8));
    s.opacity *= ring;
    s.color = 0;
    s.glow = v.light * ring;
}
