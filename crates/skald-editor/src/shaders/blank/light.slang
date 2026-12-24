// NAME: the light goes in steps. Write here what it is for, the first line shows up in the list.
//
// In a scene:
//     [[screen]]
//     shader = "NAME"
//     at = "light"
struct Values {
    float steps = 3; // of the sun, from bright to dark, 1 to 8
    float around = 1; // light from everywhere else, 0 to 2
}

float3 light(Lit l, Values v) {
    float sun = l.lit * saturate(dot(l.normal, l.sun_dir));
    sun = ceil(sun * v.steps - .1) / max(v.steps, 1);
    float3 c = l.color * (l.sun * sun + l.around * v.around);
    return c + l.mirror * l.metal + l.glow;
}
