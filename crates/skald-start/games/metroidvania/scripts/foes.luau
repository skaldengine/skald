-- Crawlers and bats. Those of a room wake when the hero enters it, all at their places again. Numbers: balance.toml.
local show = require("show")
local rooms = require("rooms")
local wanderer = require("wanderer")
local rules = data("balance")
local F = {}
local all = {}

for _, kind in { "crawler", "bat" } do
    for _, e in world:all(kind) do
        local r = rules[kind]
        table.insert(all, {
            e = e, kind = kind, rule = r, home = e.pos, size = v2(r.size[1], r.size[2]),
            hp = 0, struck = 0, t = 0, awake = false,
        })
    end
end

local function sleep(f)
    f.hp, f.awake = 0, false
    f.e.visible = false
    f.e.vel = v2(0, 0)
    f.e:collider(false)
end
function F.reset(room)
    for _, f in all do
        if rooms.at(f.home) ~= room then
            sleep(f)
            continue
        end
        f.hp, f.struck, f.awake, f.t = f.rule.hp, 0, false, rand() * 6
        f.e:teleport(f.home)
        f.e:collider(true)
        f.e.dissolve, f.e.visible, f.e.vel = 0, true, v2(0, 0)
    end
end
rooms.on_enter(F.reset)

local move = {}
-- To and fro, back at walls and where the ground ends
function move.crawler(f)
    local e = f.e
    local dir = if e.flip then -1 else 1
    local front = e.pos + v2(dir * 0.8, 0.3)
    if e.wall ~= 0 or not world:ray(front, v2(0, -1), 0.8) then
        e.flip = not e.flip
        dir = -dir
    end
    e.vel = v2(dir * f.rule.speed, e.vel.y)
end
-- Waits in the air. Once it has seen somebody it comes, in curves
function move.bat(f, dt)
    local e, goal = f.e, wanderer.who.pos + v2(0, 0.6)
    local way = goal - e.pos
    local far = vector.magnitude(way)
    if far < f.rule.sees and not f.awake then
        f.awake = true
        show.sound("jump", 0.25, 2)
    end
    local want = v2(0, math.sin(f.t * 2.6) * 0.5)
    if f.awake and wanderer.state == "play" then
        want = way / math.max(far, 0.1) * f.rule.speed + v2(0, math.sin(f.t * 5) * 2.2)
        e.flip = way.x < 0
    end
    e.vel = damp(e.vel, want, 2.2, dt)
end

local function fall(f)
    local e = f.e
    e:collider(false)
    e.vel = v2(0, 0)
    show.sparks(e.pos + v2(0, 0.4), 30, show.violet, 5)
    show.sound("hurt", 0.35, 1.6)
    wanderer.killed()
    go(function()
        tween(0.4, function(k)
            if f.hp <= 0 then e.dissolve = k end
        end)
        if f.hp <= 0 then e.visible = false end
    end)
end
wanderer.on_strike(function(at, size, way)
    local hit = false
    for _, f in all do
        if f.hp <= 0 or not show.touch(at, size, f.e.pos, f.size) then continue end
        hit = true
        f.hp, f.struck = f.hp - 1, 0.22
        f.e:flash()
        f.e.vel = way * 7 + v2(0, if f.kind == "crawler" and way.y >= 0 then 3 else 0)
        show.sparks(f.e.pos + v2(0, 0.4), 12, show.gold, 4)
        show.sound("hit", 0.45)
        cam:shake(0.1)
        if f.hp <= 0 then fall(f) end
    end
    return hit
end)

function F.step(dt)
    local who = wanderer.who
    for _, f in all do
        if f.hp <= 0 then continue end
        f.t, f.struck = f.t + dt, math.max(f.struck - dt, 0)
        if f.struck == 0 then move[f.kind](f, dt) end
        if show.touch(f.e.pos, f.size * 0.85, who.pos, who.size * 0.9) and wanderer.hero.state ~= "dash" then
            wanderer.hurt(f.e.pos)
        end
    end
end

return F
