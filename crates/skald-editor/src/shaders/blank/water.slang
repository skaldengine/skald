// NAME: water in two colours that drift. Write here what it is for, the first line shows up in the list.
//
// In a scene:
//     [[water]]
//     pos = [0, 0, 0]
//     size = [20, 20]
//     shader = "NAME"
struct Values {
    float3 deep = float3(.02, .15, .25); // one colour
    float3 light = float3(.1, .5, .5); // the other colour
    float size = 2; // of the patches, in metres, .2 to 10
    float speed = .3; // how fast they change, 0 to 2
}

void water(inout Water w, Point p, Values v) {
    float n = noise(float3(p.world.xz / max(v.size, .01), p.time * v.speed));
    w.color = lerp(v.deep, v.light, n);
}
