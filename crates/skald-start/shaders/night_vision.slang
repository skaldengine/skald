// Night vision: green, grainy, and it lights the way itself. Even where the scene is black. Over the whole picture.
//
// scenes/start.toml, off at first:
//     [[screen]]
//     shader = "night_vision"
//     strength = 0
// In a script:
//     local on = 0
//     if input:pressed("use") then
//         on = 1 - on
//         world:screen("night_vision", on, 0.2)
//     end
struct Values {
    float3 color = float3(.25, 1, .35); // colour of the screen
    float gain = 5; // how much it amplifies, 1 to 20
    float lamp = 12; // reach of its own invisible light, in metres, 0 to 60
    float grain = .25; // 0 to 1
    float round = 1; // 0 is the whole screen, 1 the view through a tube, 0 to 1
}

float3 screen(Pixel p, Values v) {
    float2 q = (p.uv * 2 - 1) * float2(p.size.x / p.size.y, 1);
    // Its lamp sits beside the eye: near things that face us are bright, the material shows even without any light
    float lamp = 0;
    if (!p.sky && v.lamp > 0) {
        float away = p.distance / v.lamp;
        float facing = saturate(-dot(p.normal_at(p.uv), p.view));
        lamp = dot(p.base_at(p.uv), float3(.3, .6, .1)) * facing / (1 + 12 * away * away) * smoothstep(1.6, .8, away);
    }
    float light = dot(p.color, float3(.35, .5, .15)) * v.gain;
    light = 1 - exp(-light - lamp * 2.5);
    float speck = random(float3(float2(p.id / 2), floor(p.time * 30))) - .5;
    light = saturate(light + speck * v.grain * (1.1 - light * .7));
    light *= .93 + .07 * sin(p.uv.y * 540 * 3.1416);
    float tube = smoothstep(1.12, .9, length(q)) * (1 - .35 * dot(q, q) * .5);
    // The brightest parts burn out to white
    float3 c = lerp(v.color * light, float3(1), pow(light, 6) * .6);
    return c * lerp(1, saturate(tube), v.round);
}
