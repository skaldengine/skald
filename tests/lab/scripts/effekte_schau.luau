-- Belongs to scenes/effekte_schau.toml. Four parts, one after the other or the one in `store.want`:
-- "guns" five weapons fire at five materials, "blasts" grenades and company, "tyre" a car on tar and on dry ground,
-- "forces" what pulls, circles, leaves a trail or comes off the surface of a figure
local camera = require("skald/camera")
local hero, car = world:find("hero"), world:find("car")
local targets = world:all("target")
table.sort(targets, function(a, b) return a.pos.x < b.pos.x end)
local WALK, RUN = 1.9, 5.2
store.want, store.shots, store.marks = store.want or "", 0, 0

--- One shot: flash, case, and what it strikes. Only the thing that is hit knows its material
local function shot(from: vector, to: vector)
    local way = vector.normalize(to - from)
    fx:play("muzzle_flash", { pos = from, normal = way })
    fx:play("casing", { pos = from - way * 0.3 })
    local hit = world:ray(from, way, 80)
    if hit then
        fx:play("bullet", { pos = hit.pos, normal = hit.normal, on = hit.entity or true })
        store.shots += 1
    end
end
local function guns()
    for _ = 1, 14 do
        for _, t in targets do
            local from = v3(t.pos.x + rand(-0.03, 0.03), 1.35, t.pos.z + 5)
            shot(from, t.pos + v3(rand(-0.6, 0.6), rand(0.3, 0.95), 0))
        end
        wait(0.12)
    end
    wait(1.2)
end

local BLASTS = {
    { "grenade", v3(-3, 0, 12), 3.0 },
    { "flashbang", v3(2, 0, 3), 1.6 },
    { "explosion", v3(4, 0, 14), 4.0 },
    { "smoke_grenade", v3(-5, 0, 1), 1.0 },
    { "fire_pool", v3(0, 0, 0.5), 5.0 },
    { "firework", v3(0, 32, -60), 4.0 },
    { "confetti", v3(0, 0.6, -1), 5.0 },
}
local function blasts()
    for _, b in BLASTS do
        local id = fx:play(b[1], { pos = b[2] })
        if b[1] == "explosion" then fx:play("blast_wave", { pos = b[2] }) end
        wait(b[3])
        fx:stop(id)
    end
end

--- One pass from left to right: braking hard on tar, a drift on dry ground
local WHEELS = { v3(-0.8, 0, 1.3), v3(0.8, 0, 1.3), v3(-0.8, 0, -1.3), v3(0.8, 0, -1.3) }
local function pass(z: number, kind: string, rate: number)
    local dust = {}
    for i, p in WHEELS do
        local strong = if i <= 2 then rate else rate * 0.4
        dust[i] = fx:play("tyre", { follow = car, pos = p, on = kind, rate = strong })
    end
    local gas = fx:play("exhaust", { follow = car, pos = v3(-0.5, 0.3, 2.15) })
    local x, speed, popped = -30, 24, false
    while x < 22 do
        if kind == "stone" then speed = math.max(speed - 7 * time.dt, 7) end
        x += speed * time.dt
        car.pos = v3(x, 0, z + 0.6 * math.sin(x * 0.12))
        car.yaw = -90 + (if kind == "stone" then 4 else 24) * math.sin(x * 0.12 + 1)
        if not popped and x > -4 then
            popped = true
            fx:play("backfire", { follow = car, pos = v3(-0.5, 0.3, 2.15) })
        end
        wait(0)
    end
    for _, id in dust do fx:stop(id) end
    fx:stop(gas)
    store.marks += 1
    wait(1.5)
end
local function tyre()
    pass(2.5, "stone", 1.5)
    pass(12, "earth", 1)
end

--- Everything that lives on forces, on surfaces and on the wind
local function forces()
    local steel = world:find("steel")
    local charge = fx:play("charge", { pos = v3(-1.5, 1.2, 1) })
    local whirl = fx:play("whirl", { pos = v3(2, 0, 0) })
    local fire = fx:play("burning", { follow = hero })
    wait(3)
    fx:stop(charge)
    fx:move(whirl, v3(4, 0, 2))
    fx:play("dissolve", { follow = steel })
    wait(2)
    -- Its shock wave tears the dust devil apart
    fx:play("grenade", { pos = v3(1, 0, 3) })
    fx:play("crumble", { follow = world:find("sacks") })
    wait(2.5)
    fx:stop(whirl)
    fx:stop(fire)
end

local PARTS = { { "guns", guns }, { "blasts", blasts }, { "tyre", tyre }, { "forces", forces } }
function start()
    camera.yaw, camera.pitch, camera.dist = 0, 6, 4
    world.fade = 1
    go(function()
        wait(1)
        while true do
            for _, p in PARTS do
                if store.want == "" or store.want == p[1] then
                    store.part = p[1]
                    p[2]()
                end
            end
            wait(0.2)
        end
    end)
end

function tick(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 then
        hero.vel = v3()
        return
    end
    hero.vel = vector.normalize(way) * amount * (if input:down("sprint") then RUN else WALK)
    turn(hero, yaw_to(v3(), way), 480, dt)
end
