// Pearl: mother of pearl, a shell, the wing of a beetle. Its colours wander over the surface when you walk past.
//
// materials.toml:
//     [shell]
//     shader = "pearl"
struct Values {
    float3 color = float3(.86, .82, .78); // colour below the shimmer
    float shimmer = .45; // 0 to 1
    float bands = 1.4; // how often the colours repeat from the middle to the edge, 0 to 6
    float waves = 2.5; // how much they are bent, per metre, 0 to 20
    float rough = .18; // 0 to 1
    float metal = 0; // 1 is the shell of a beetle, 0 to 1
}

void surface(inout Surface s, Point p, Values v) {
    // Thin layers of different thickness: the flatter the look, the longer the way through them
    float3 q = p.local * v.waves;
    float thick = fbm(q + fbm(q * .7 + 5, 3) * 1.5, 4);
    float turned = saturate(dot(normalize(s.normal), p.view));
    float3 hue = .5 + .5 * cos(6.283 * (turned * v.bands + thick * 1.2 + float3(0, .33, .67)));
    s.color = lerp(v.color, saturate(v.color * (.55 + hue * .8)), v.shimmer);
    s.color = lerp(s.color, hue, edge(p, 3) * v.shimmer * .5);
    s.rough = v.rough * (.85 + .3 * thick);
    s.metal = v.metal;
}
