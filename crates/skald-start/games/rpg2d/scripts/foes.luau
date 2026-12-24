-- Clerks throw ink from a distance, coffers look like strongboxes until they bite. Numbers: balance.toml
local topdown = require("skald/topdown")
local bag = require("skald/bag")
local level = require("skald/level")
local show = require("show")
local hero = require("hero")
local rules = data("balance")
local who = hero.who
local F = { all = {}, shots = {}, calm = false } -- calm: office hours are over, nobody fights any more
local coins = {}
local STILL = { x = 0, y = 0 }

function F.add(e, kind, awake)
    local r = rules[kind]
    local f = { e = e, kind = kind, rule = r, hp = r.hp, t = rand(0.4, r.rest), awake = awake == true, home = e.pos }
    f.hop, f.cast, f.lost, f.side, f.push = 0, 0, 0, 1, v2(0, 0)
    if kind == "clerk" then
        f.body = topdown.new(e, { speed = r.speed, accel = 22, brake = 22, roll_speed = 0 })
    end
    table.insert(F.all, f)
    return f
end
function F.start(calm)
    F.calm = calm
    for _, kind in { "clerk", "coffer" } do
        for _, e in world:all(kind) do
            F.add(e, kind)
        end
    end
end

-- Ink and coins -----------------------------------------------------------------
-- They fly over the ground at the height of a hand. A blow sends them back
function F.shoot(image, from, dir, speed)
    local e = world:spawn({
        sprite = { image = image, glow = 1.6, order = 0.6 },
        pos = from + v2(0, 0.6),
        light = { pos = { 0, 0, 0.7 }, color = { 0.5, 0.8, 1 }, power = 0.6, range = 2.5, shadow = false },
    })
    table.insert(F.shots, { e = e, at = from, vel = dir * speed, t = 4, mine = false })
end
local function splash(s)
    show.sparks(s.e.pos, 12, show.ink, 2.5)
    s.e:remove()
end
local function fly(s, dt)
    s.t -= dt
    s.at += s.vel * dt
    s.e.pos = s.at + v2(0, 0.6)
    if s.t <= 0 or not canvas:free(s.at + v2(0, 0.1), v2(0.2, 0.2)) then return true end
    if not s.mine then
        local _, far = show.way(s.at, who.pos)
        return far < 0.55 and hero.hurt(s.at - s.vel, 6)
    end
    for _, f in table.clone(F.all) do
        local _, far = show.way(s.at, f.e.pos)
        if far < 0.8 then
            F.hit(f, s.at - s.vel, 2)
            return true
        end
    end
    return F.on_return ~= nil and F.on_return(s)
end
F.on_return = nil -- f(shot) returns true if it hit somebody else: scripts/collector.luau

-- Hearts and blows --------------------------------------------------------------
function F.drop(at, n)
    for _ = 1, n do
        local e = world:spawn({ sprite = { image = "coin", glow = 1.3 }, pos = at })
        table.insert(coins, { e = e, vel = v2(rand(-3, 3), rand(-3, 3)), t = 0 })
    end
end
local function fall(f)
    local e = f.e
    table.remove(F.all, table.find(F.all, f))
    e:collider(false)
    e.vel = v2(0, 0)
    show.sparks(e.pos + v2(0, 0.6), 36, show.bone, 4)
    show.dust(e.pos, 14, 2.4)
    show.sound("build", 0.5, 1.3)
    F.drop(e.pos, f.rule.coins)
    level.gain(f.rule.xp)
    go(function()
        tween(0.35, function(k) e.dissolve = k end)
        e:remove()
    end)
end
function F.hit(f, from, power)
    f.hp -= power
    f.awake, f.lost = true, 0
    f.push = -show.way(f.e.pos, from) * f.rule.back
    f.cast, f.hop, f.t = 0, 0, math.max(f.t, 0.5)
    f.e.vel = f.push
    f.e:flash()
    f.e:squash(1.25, 0.8)
    show.sparks(f.e.pos + v2(0, 0.7), 12, show.bone, 4)
    if f.hp <= 0 then fall(f) end
end
hero.on_strike(function(reached, power)
    local hit = false
    for _, s in F.shots do
        if not s.mine and reached(s.at, 0.5) then
            s.mine, s.t, hit = true, 3, true
            s.vel = hero.hero.dir * vector.magnitude(s.vel) * 1.6
            show.sparks(s.e.pos, 10, show.gold, 3)
        end
    end
    if F.calm then return hit end
    for _, f in table.clone(F.all) do
        if reached(f.e.pos, 0.3) then
            F.hit(f, who.pos, power)
            hit = true
        end
    end
    return hit
end)

-- What they do ------------------------------------------------------------------
local function sees(f, way, far)
    if hero.state ~= "play" or far > f.rule.sees * (if f.awake then 1.5 else 1) then return false end
    local hit = world:ray(f.e.pos + v2(0, 0.2), way, far, f.e)
    return hit == nil or hit.entity == who
end
local move = {}
function move.clerk(f, dt, way, far)
    local r, body = f.rule, f.body
    local clear = sees(f, way, far)
    if clear and not f.awake then
        f.awake, f.t = true, 0.55
        f.e:squash(0.85, 1.2)
        show.sound("click", 0.5, 1.4)
    end
    f.lost = if clear then 0 else f.lost + dt
    if f.lost > 5 then f.awake = false end
    if f.cast > 0 then
        f.cast -= dt
        if f.cast <= 0 then
            F.shoot("blot", f.e.pos, way, rules.ink.speed)
            show.sound("jump", 0.35, 0.8)
        end
        return body:step(dt, STILL)
    end
    f.t -= dt
    if clear and f.t <= 0 then
        body.dir = way
        body:hold(0.5, "throw")
        f.cast, f.t = 0.28, r.rest * rand(0.85, 1.25)
        f.side = if rand() < 0.5 then 1 else -1
        return body:step(dt, STILL)
    end
    -- Neither close nor far, otherwise slowly round him. Without an opponent back to the desk
    local go_ = v2(0, 0)
    if clear then
        go_ = if far < r.near then -way elseif far > r.far then way else v2(-way.y, way.x) * f.side * 0.45
    elseif f.awake then
        go_ = way * 0.7
    else
        local back, rest = show.way(f.e.pos, f.home)
        if rest > 0.4 then go_ = back * 0.5 end
    end
    body:step(dt, { x = go_.x, y = go_.y })
end
function move.coffer(f, dt, way, far)
    local e, r = f.e, f.rule
    if not f.awake then
        e.vel = v2(0, 0)
        if far > r.sees or not sees(f, way, far) then return end
        f.awake, f.t = true, 0.35
        e:play("idle")
        e:squash(0.8, 1.3)
        return show.sound("door", 0.35, 2)
    end
    if f.hop > 0 then
        f.hop -= dt
        if f.hop > 0 then return end
        e:squash(1.25, 0.75)
        e:play("idle")
        show.dust(e.pos, 5)
    end
    f.push = damp(f.push, v2(0, 0), 9, dt)
    e.vel = f.push
    f.t -= dt
    if f.t > 0 or hero.state ~= "play" then return end
    f.t = r.rest * rand(0.8, 1.3)
    f.hop = clamp(far / r.speed, 0.2, 0.45)
    e.vel = way * r.speed
    e.flip = way.x < 0
    e:play("hop", { again = true })
    show.sound("jump", 0.25, 0.7)
end

function F.step(dt)
    for i = #F.shots, 1, -1 do
        local s = F.shots[i]
        if fly(s, dt) then
            table.remove(F.shots, i)
            splash(s)
        end
    end
    for i = #coins, 1, -1 do
        local c = coins[i]
        local way, far = show.way(c.e.pos, who.pos)
        c.t += dt
        c.vel = if c.t < 0.45 then damp(c.vel, v2(0, 0), 5, dt) else way * (4 + c.t * 9)
        c.e.pos += c.vel * dt
        if c.t > 0.45 and far < 0.5 then
            c.e:remove()
            table.remove(coins, i)
            bag.give("coin")
        end
    end
    for _, f in table.clone(F.all) do
        if F.calm then
            if f.body then f.body:step(dt, STILL) end
            continue
        end
        local way, far = show.way(f.e.pos, who.pos)
        move[f.kind](f, dt, way, far)
        if f.kind == "coffer" and f.awake and far < 0.85 then hero.hurt(f.e.pos) end
    end
end

return F
