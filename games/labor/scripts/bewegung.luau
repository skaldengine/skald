-- Test ground for movement: slopes, stairs, a wound, a crate in both hands, a sword that points at somebody, two at
-- once.
-- Move, sprint, walk (hold), use = lift or put down the crate, block = aim at the partner, attack = fell the partner,
-- heavy = a wound.
local camera = require("skald/camera")

local hero, partner, crate = world:find("hero"), world:find("partner"), world:find("crate")
local WALK, JOG, RUN, LADEN = 1.7, 4.4, 6.6, 1.5
local S = { pain = 0, aiming = false, carry = false, busy = false, pair = {} }

local function note()
    store.course = { carry = S.carry, busy = S.busy, pain = S.pain, pair = S.pair, heels = S.heels or 0 }
end

function start()
    camera.yaw, camera.pitch, camera.dist = hero.yaw + 150, 8, 4.4
    note()
end

-- Lift the crate or put it down. Both hands stay on its handles, wherever it goes
function lift(yes)
    S.carry = yes
    if yes then
        hero:reach("hand_l", crate, { at = v3(0.44, 0.34, -0.12), rot = { 0, 0, 0 }, fade = 0.35 })
        hero:reach("hand_r", crate, { at = v3(-0.44, 0.34, -0.12), rot = { 0, 0, 0 }, fade = 0.35 })
    else
        hero:reach("hand_l", nil)
        hero:reach("hand_r", nil)
    end
    note()
end
function fell(name)
    local secs = world:pair(name or "fell", hero, partner)
    if secs then
        S.busy = true
        hero:param("pain", 0)
    end
    note()
    return secs
end

on("pair", function(ev)
    table.insert(S.pair, ev.what)
    if ev.what == "meet" then
        -- Measured by the bot: where the partner stands, seen from the hero
        local turned = (yaw_to(hero.pos, partner.pos) - hero.yaw + 180) % 360 - 180
        store.gap = { across = dist(partner.pos, hero.pos), turn = turned }
        cam:shake(0.15)
    else
        S.busy = false
        go(function()
            wait(1.2)
            partner:play("rise", { fade = 0.2 })
        end)
    end
    note()
end)
on("anim", function(ev)
    if ev.who == hero and ev.name == "heel" then
        S.heels = (S.heels or 0) + 1
        note()
    end
end)

-- For pictures and films: go in this direction without a key
function run_to(way, speed) S.auto, S.speed = way, speed end
-- Camera at this distance from the hero, nil = the usual one
function look_from(offset) S.eye = offset end

local function wish()
    if S.auto then return vector.normalize(S.auto), 1 end
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local amount = math.min(vector.magnitude(way), 1)
    if amount < 0.1 then return nil, 0 end
    return vector.normalize(way), amount
end

function tick(dt)
    local way, amount = wish()
    if input:pressed("use") then lift(not S.carry) end
    if input:pressed("attack") and not S.busy then fell() end
    if input:pressed("heavy") then
        S.pain = 1 - S.pain
        hero:param("pain", S.pain)
        note()
    end
    if input:down("block") ~= S.aiming then
        S.aiming = input:down("block")
        hero:aim(if S.aiming then partner else nil)
    end
    if not S.busy then
        local v = if input:down("walk") then WALK elseif input:down("sprint") then RUN else JOG
        v = S.speed or if S.carry then LADEN else v
        hero.vel = if way then way * v * (if amount < 0.6 then 0.45 else 1) else v3()
        if way then turn(hero, yaw_to(v3(), way), 520, dt) end
    end
    if S.carry then
        local ahead = vector.create(-math.sin(math.rad(hero.yaw)), 0, -math.cos(math.rad(hero.yaw)))
        local goal = hero.pos + ahead * 0.52 + UP * 0.84
        crate.pos = vector.lerp(crate.pos, goal, 1 - math.exp(-12 * dt))
        crate:rotate(hero.yaw + 180, 0, 0)
    end
    if S.eye then
        cam.pos, cam.target = hero.pos + S.eye, hero.pos + UP * 0.8
    else
        camera.follow(hero, nil, dt)
    end
end
