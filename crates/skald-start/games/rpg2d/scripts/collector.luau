-- The tax collector: he waits in his office, listens, fights and gives in. Numbers: balance.toml
local dialogue = require("skald/dialogue")
local logic = require("skald/logic")
local level = require("skald/level")
local save = require("skald/save")
local show = require("show")
local hero = require("hero")
local foes = require("foes")
local places = require("places")
local people = require("people")
local rules = data("balance")
local rule = rules.collector
local who = hero.who
local e = world:find("collector")
local home = e.pos
local C = { state = "wait", hp = rule.hp, most = rule.hp } -- wait, talk, fight, kneel, done, gone
local t, turn, ring, walk = 0, 0, nil, v2(0, 0)
local called = false -- his strongboxes, once half of him is gone
local ROOM = "The Collector"

function C.start()
    if facts.collector.hired then
        -- He has a window now, in the village
        C.state, e.visible = "gone", false
        e:collider(false)
        e:light({ power = 0 })
    elseif facts.collector.beaten then
        C.state = "done"
    end
    local talk = function() return if facts.collector.hired then "collector/packing" else "collector/desk" end
    people.talk(e, "Talk", talk, function() return C.state == "done" end, 3.9)
end

-- Attacks -----------------------------------------------------------------------
local ACT = {}
-- He drops the ledger. The wave runs over the floor, whoever rolls lets it pass
function ACT.slam()
    e:play("slam", { again = true })
    show.sound("slide", 0.5, 0.7)
    wait(0.58)
    if C.state ~= "fight" then return end
    ring = { at = e.pos, r = 0.8, hit = false }
    canvas:shock(e.pos, { strength = 0.9, size = rule.ring, secs = rule.wave })
    cam:shake(0.35)
    show.sound("boom", 0.6)
    show.dust(e.pos, 30, 5)
    wait(0.35)
end
-- A fan of coins, one of them straight at the hero
function ACT.throw()
    e:play("throw", { again = true })
    wait(0.34)
    if C.state ~= "fight" then return end
    local way = show.way(e.pos, who.pos)
    local mid = math.atan2(way.y, way.x)
    for i = 1, rule.fan do
        local a = mid + math.rad(rule.spread) * ((i - 1) / (rule.fan - 1) - 0.5)
        foes.shoot("coin", e.pos + v2(0, 0.2), v2(math.cos(a), math.sin(a)), rules.coin.speed)
    end
    show.sound("coin", 0.5, 0.7)
    wait(0.3)
end
function ACT.call()
    e:play("slam", { again = true })
    show.sound("door", 0.6, 1.2)
    wait(0.5)
    if C.state ~= "fight" then return end
    for _, x in { -4.5, 4.5 } do
        local at = v2(clamp(e.pos.x + x, 14.5, 31.5), clamp(e.pos.y, 45, 48.5))
        local box = world:spawn({
            tags = { "coffer" },
            sprite = { image = "coffer", clip = "idle", glow = 1.4 },
            body = { kind = "mover", size = { 1.0, 0.5 }, apart = 0.9 },
            pos = at,
        })
        foes.add(box, "coffer", true)
        show.dust(at, 20, 3)
    end
    wait(0.4)
end
local PLAN = { "slam", "throw", "slam", "throw", "throw" }
local acting = false
local function act()
    turn += 1
    local what = PLAN[(turn - 1) % #PLAN + 1]
    if not called and C.hp < C.most / 2 then
        called, what = true, "call"
    end
    acting = true
    go(function()
        ACT[what]()
        acting = false
        t = rule.rest * (if C.hp < C.most / 2 then 0.65 else 1)
        if C.state == "fight" then e:play("idle") end
    end)
end

-- Beginning and end --------------------------------------------------------------
local wants_fight = false
on("fight", function() wants_fight = true end)
local function fight()
    C.state, C.hp, t, turn, called = "fight", rule.hp, 0.8, 0, false
    save.hold(true)
    show.sound("boom", 0.4, 0.8)
end
-- The hero has left or lies on the floor: the office waits for the next one
local function rest()
    C.state, C.hp, ring = "wait", rule.hp, nil
    save.hold(false)
    e:play("idle")
end
local function beaten()
    C.state, ring = "kneel", nil
    foes.calm = true
    e.vel = v2(0, 0)
    e:play("kneel", { again = true })
    show.sound("lose", 0.5, 0.8)
    show.sparks(e.pos + v2(0, 1.5), 90, show.ink, 6)
    cam:shake(0.4)
    save.hold(false)
    go(function()
        tween(0.35, function(k) time.scale = 0.25 + 0.75 * k end)
        wait(0.9)
        dialogue.play("collector/beaten")
        C.state = "done"
        e:play("idle")
        level.gain(12)
        show.sparks(who.pos + v2(0, 1.4), 60, show.gold, 4)
        show.sound("chime", 0.6)
        save.auto("The way back")
    end)
end
on("talk_end", function()
    if wants_fight then fight() end
    wants_fight = false
end)

local function struck(power, from)
    C.hp -= power
    e:flash()
    e:squash(1.08, 0.94)
    walk = -show.way(e.pos, from) * 2
    show.sparks(e.pos + v2(0, 1.4), 14, show.bone, 4)
    if C.hp <= 0 then beaten() end
end
hero.on_strike(function(reached, power)
    if C.state ~= "fight" or not reached(e.pos, 0.9) then return false end
    struck(power, who.pos)
    return true
end)
-- His own coins, sent back
function foes.on_return(s)
    if C.state ~= "fight" then return false end
    local _, far = show.way(s.at, e.pos)
    if far > 1.3 then return false end
    struck(2, s.at)
    return true
end

local function wave(dt)
    ring.r += rule.ring / rule.wave * dt
    local _, far = show.way(ring.at, who.pos)
    if not ring.hit and math.abs(far - ring.r) < 0.45 then ring.hit = hero.hurt(ring.at, 8) end
    for _ = 1, 6 do
        local a = rand(0, math.pi * 2)
        show.sparks(ring.at + v2(math.cos(a), math.sin(a)) * ring.r, 2, show.ink, 0.8)
    end
    if ring.r > rule.ring then ring = nil end
end
function C.ring() return ring end
function C.step(dt)
    if C.state == "gone" then return end
    local here = places.inside(ROOM)
    if C.state == "wait" and here and who.pos.y > 44 and hero.state == "play" and not dialogue.active then
        C.state = "talk"
        dialogue.start(if logic.check("seen('collector/meet')") then "collector/again" else "collector/meet")
    end
    if ring then wave(dt) end
    if C.state ~= "fight" then
        e.vel = damp(e.vel, v2(0, 0), 8, dt)
        -- Back to the place behind which his desk stands
        local way, far = show.way(e.pos, home)
        if C.state == "wait" and far > 0.3 then e.vel = way * rule.speed end
        return
    end
    if hero.state ~= "play" or not here then return rest() end
    local way, far = show.way(e.pos, who.pos)
    e.flip = way.x < -0.2
    walk = damp(walk, if acting or far < 1.8 then v2(0, 0) else way * rule.speed, 5, dt)
    e.vel = walk
    if acting then return end
    t -= dt
    if t <= 0 then act() end
end

return C
