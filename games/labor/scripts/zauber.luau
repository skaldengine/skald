-- Belongs to scenes/zauber.toml. Plays the effects in stock, group after group. `store.want` holds one group, such as
-- "blades", or one effect, such as "fire_burst": it then comes again and again, first after one second
local camera = require("skald/camera")
local hero = world:find("hero")
local HAND = v3(0.1, 1.25, -0.55)
store.want, store.part, store.played, store.rounds = store.want or "", "", 0, 0

local function play(name: string, opts)
    store.played += 1
    return fx:play(name, opts)
end
--- Wants it now? A group is wanted when one of its effects is
local function wanted(group: string, name: string): boolean
    return store.want == "" or store.want == group or store.want == name
end

local BLADES = {
    { "slash_sword", v3(0, 1.15, 0), 22 },
    { "slash_sword", v3(0, 1.15, 0), 158 },
    { "slash_heavy", v3(0, 1.2, 0), -35 },
    { "slash_dagger", v3(0, 1.2, 0), 40 },
    { "slash_spear", v3(0, 1.2, -0.3), 0 },
    { "slash_staff", v3(0, 1.0, 0), 4 },
    { "slash_claws", v3(0, 1.3, 0), -60 },
}
local function blades()
    for _, b in BLADES do
        if wanted("blades", b[1]) then
            play(b[1], { follow = hero, pos = b[2], rot = { 0, 0, b[3] } })
            wait(0.8)
        end
    end
end

--- Blows on the targets. The surface is written out: the point is to see all five side by side
local BLOWS = { { "strike_stone", -4.4 }, { "strike_wood", -1.5 }, { "strike_metal", 1.5 }, { "strike_flesh", 4.4 } }
local function blows()
    for _, b in BLOWS do
        if wanted("blows", b[1]) then
            play(b[1], { pos = v3(b[2], 1.15, -3.6), normal = v3(0, 0.25, 1) })
            wait(0.5)
        end
    end
    if wanted("blows", "strike") then
        play("strike", { pos = v3(0, 1.2, 0), normal = v3(0, 0.3, 1) })
        wait(0.9)
    end
end

--- What stands on the ground: group, name, seconds until the next, height, distance to the back
local GROUND = {
    { "force", "shockwave", 1.6 },
    { "force", "ground_crack", 2.4 },
    { "force", "ground_slam", 2.2 },
    { "magic", "heal_circle", 3.2 },
    { "magic", "summon", 3.4 },
    { "magic", "blink_out", 1.2 },
    { "magic", "blink_in", 1.4 },
    { "magic", "portal", 3.4, 1.25 },
    { "blasts", "explosion_small", 2 },
    { "blasts", "explosion_large", 5, 0, 34 },
    { "whirls", "leaf_whirl", 4 },
    { "whirls", "snow_whirl", 4 },
    { "whirls", "sand_whirl", 4 },
    { "whirls", "splash_big", 2.4 },
    { "party", "coin_rain", 4 },
    { "party", "confetti_rain", 7 },
}
local function ground(group: string)
    for _, g in GROUND do
        if g[1] == group and wanted(group, g[2]) then
            local upright = g[2] == "portal"
            local at = v3(1, g[4] or 0, -(g[5] or 0))
            local id = play(g[2], { pos = at, normal = if upright then v3(-0.4, 0, 1) else UP })
            wait(g[3])
            fx:stop(id)
        end
    end
end

--- A spell from hand to target: wind-up, flight, impact
local function spell(kind: string)
    play(kind .. "_cast", { follow = hero, pos = HAND, rot = { 0, -90, 0 } })
    wait(0.5)
    local from, to = hero.pos + v3(0.6, 1.25, 0), v3(2.6, 0.05, 0)
    local bolt, t = play(kind .. "_bolt", { pos = from, normal = to - from }), 0
    while t < 0.42 do
        wait(0)
        t += time.dt
        fx:move(bolt, from + (to - from) * math.min(t / 0.42, 1))
    end
    fx:stop(bolt)
    play(kind .. "_burst", { pos = to })
    wait(2.2)
end
local function spells()
    for _, kind in { "fire", "ice", "lightning", "poison", "light" } do
        if wanted("spells", kind) then spell(kind) end
    end
end

--- What a figure wears
local function worn()
    local MIDDLE = v3(0, 0.95, 0)
    if wanted("worn", "power_up") then
        play("power_up", { follow = hero, pos = HAND })
        wait(1.6)
    end
    if wanted("worn", "aura") then
        local id = play("aura", { follow = hero })
        wait(2.6)
        fx:stop(id)
    end
    if wanted("worn", "shield") then
        local id = play("shield", { follow = hero, pos = MIDDLE })
        wait(1.6)
        fx:play("shield_hit", { pos = hero.pos + v3(1.2, 1.2, 0.3), normal = v3(1, 0.2, 0.3) })
        wait(0.6)
        fx:stop(id)
        play("shield_break", { follow = hero, pos = MIDDLE })
        wait(1.4)
    end
    if wanted("worn", "burn_away") then
        play("burn_away", { follow = world:find("sacks") })
        wait(2.6)
    end
end

local function muzzles()
    for i, name in { "muzzle_shotgun", "muzzle_cannon", "muzzle_plasma" } do
        if wanted("muzzles", name) then
            play(name, { pos = v3(-1.5, 1.4, 1.5 - i), normal = v3(1, 0.05, 0) })
            wait(if i == 2 then 2.4 else 1)
        end
    end
end

local function on_ground(group: string): () -> ()
    return function() ground(group) end
end
local PARTS = {
    { "blades", blades },
    { "blows", blows },
    { "force", on_ground("force") },
    { "worn", worn },
    { "spells", spells },
    { "magic", on_ground("magic") },
    { "muzzles", muzzles },
    { "blasts", on_ground("blasts") },
    { "whirls", on_ground("whirls") },
    { "party", on_ground("party") },
}
function start()
    camera.yaw, camera.pitch, camera.dist = 0, 8, 6
    world.fade = 1
    go(function()
        wait(1)
        while true do
            for _, p in PARTS do
                store.part = p[1]
                p[2]()
            end
            store.rounds += 1
            wait(0.2)
        end
    end)
end
