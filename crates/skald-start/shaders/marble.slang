// Marble: veins run through the whole stone, around corners and through broken edges. No texture, no UVs.
//
// materials.toml:
//     [altar]
//     shader = "marble"
struct Values {
    float3 color = float3(.82, .8, .77); // colour of the stone
    float3 vein = float3(.16, .15, .17); // colour of the veins
    float3 gold = float3(.6, .36, .1); // colour in the middle of the strongest ones
    float size = 1.2; // distance of the large veins, in metres, 0.1 to 20
    float bent = 1.1; // how much they are bent, 0 to 3
    float many = .5; // 0 to 1
    float rough = .12; // 0 to 1
}

void surface(inout Surface s, Point p, Values v) {
    float3 q = p.local / max(v.size, .01);
    float3 off = float3(fbm(q * 1.3, 4), fbm(q * 1.3 + 21, 4), fbm(q * 1.3 + 47, 4)) - .5;
    q += off * v.bent;
    // A vein is where a noise is just one half. Fine ones branch off the large ones
    float px = p.pixel() / v.size;
    float large = abs(noise(q * float3(1, 1.9, 1)) - .5), fine = abs(noise(q * 3.7 + 9) - .5);
    float wide = lerp(.01, .06, v.many) * (.4 + noise(q * 2 + 3));
    float a = smoothstep(wide * 2.5 + px, 0, large);
    float b = smoothstep(wide + px * 2, 0, fine) * smoothstep(.3, .05, large);
    float cloud = fbm(q * 2 + 5, 4);
    float3 c = v.color * (.82 + .3 * cloud);
    c = lerp(c, v.vein, saturate(a * .7 + b * .5) * (.45 + .55 * cloud));
    float rich = smoothstep(wide * .7, 0, large) * smoothstep(.5, .7, cloud);
    s.color = lerp(c, v.gold, rich);
    s.metal = rich * .8;
    s.rough = v.rough * (1 + a * .8);
}
