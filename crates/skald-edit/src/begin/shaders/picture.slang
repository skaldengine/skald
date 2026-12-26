// NAME: pale colours and dark corners. Write here what it is for, the first line shows up in the list.
//
// In a scene:
//     [[screen]]
//     shader = "NAME"
struct Values {
    float vivid = .5; // 0 is black and white, 1 keeps the colours, 0 to 2
    float dark = .6; // how dark the corners are, 0 to 1
}

float3 screen(Pixel p, Values v) {
    float grey = dot(p.color, float3(.3, .6, .1));
    float corner = smoothstep(.3, .75, length(p.uv - .5));
    return lerp(float3(grey), p.color, v.vivid) * (1 - corner * v.dark);
}
