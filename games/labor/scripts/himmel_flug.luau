-- Belongs to scenes/himmel_flug.toml: a dragon flies one round after the other through the clouds, the camera behind
-- it. E looks from the side.
local creature = require("skald/creature")

local SPEED = 62 -- metres per second
local BEHIND = 64 -- the dragon is 45 metres long
-- One round: above the clouds, down through them, along the valley, up again. The last point leads to the first
local round = {
    v3(-150, 1130, 1500),
    v3(-60, 1080, 900),
    v3(0, 930, 350),
    v3(-40, 740, -150),
    v3(-20, 540, -650),
    v3(60, 370, -1150),
    v3(250, 340, -1600),
    v3(560, 480, -1800),
    v3(850, 740, -1500),
    v3(950, 950, -950),
    v3(880, 1090, -350),
    v3(760, 1160, 300),
    v3(620, 1180, 950),
    v3(480, 1170, 1500),
    v3(280, 1160, 1880),
    v3(0, 1140, 1900),
}
local dragon, lap
local side = 0 -- 0 behind the dragon, 1 beside it
local aside = false
local rough = 0 -- how much the air shakes: only inside a cloud

function start()
    -- One point before the round and three after it, so that the curve closes without a kink
    local n, keys, t = #round, {}, 0
    for i = 0, n + 3 do
        local p = round[(i - 1) % n + 1]
        if i > 0 then t += vector.magnitude(p - round[(i - 2) % n + 1]) / SPEED end
        table.insert(keys, { t, p })
        if i == 1 then lap = -t end
        if i == n + 1 then lap += t end
    end
    dragon = creature.fly(world:find("dragon"), {
        keys = keys,
        t = keys[2][1] + 3,
        legs = { "leg_fl", "leg_fr", "leg_hl", "leg_hr" },
        jaw = "jaw",
        beat = 1.4,
    })
    world.fade = 0
    tween(1.2, function(k) world.fade = k end)
end

local function follow(dt)
    side = damp(side, if aside then 1 else 0, 1.5, dt)
    local head = creature.at(dragon, dragon.s - 14)
    local back = creature.at(dragon, dragon.s - BEHIND)
    local ahead = vector.normalize(head - back)
    local right = vector.normalize(vector.cross(ahead, UP))
    cam.pos = lerp(back + UP * 8 - right * 8, head - ahead * 24 + right * 52 + UP * 3, smooth(side))
    cam.target = head + (ahead * 20 + UP * 7) * (1 - side)
    rough = damp(rough, world.weather:cloud(cam.pos), 2, dt)
    local t = time.now
    cam.pos += (UP * math.sin(t * 7.1) * math.sin(t * 2.3) + right * math.sin(t * 5.3 + 1) * 0.6) * rough * 0.5
end

function tick(dt)
    if input:pressed("use") then aside = not aside end
    if store.second then dragon.t = store.second end -- for pictures: stands still at this second of the round
    creature.update(if store.second then 0 else dt)
    if dragon.t > lap + 6 then dragon.t -= lap end
    follow(dt)
end
