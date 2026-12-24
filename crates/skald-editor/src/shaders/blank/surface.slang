// NAME: patches of a second colour. Write here what it is for, the first line shows up in the list.
//
// materials.toml:
//     [NAME]
//     shader = "NAME"
struct Values {
    float3 color = float3(.1, .45, .55); // colour of the patches
    float amount = .5; // how much they cover, 0 to 1
    float size = 4; // patches per metre, .5 to 20
}

void surface(inout Surface s, Point p, Values v) {
    float n = noise(p.local * v.size);
    float k = smoothstep(1 - v.amount, 1.15 - v.amount, n);
    s.color = lerp(s.color, v.color, k);
    s.rough = lerp(s.rough, .3, k);
}
