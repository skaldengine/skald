-- The hero: how he walks, rolls and strikes, what hurts and what heals him. Numbers: balance.toml
local topdown = require("skald/topdown")
local bag = require("skald/bag")
local act = require("skald/act")
local logic = require("skald/logic")
local players = require("skald/who")
local dialogue = require("skald/dialogue")
local show = require("show")
require("run")
local rules = data("balance").hero
local who = world:find("hero")
-- Every number of the movement can be changed here: skald docs 2d
local hero = topdown.new(who, { speed = rules.speed, roll_speed = 10.5, safe = 0.28 })
local H = { who = who, hero = hero, state = "play", safe = 0 } -- play, still (nothing moves him), dead

function H.most() return rules.hearts + store.run.more + bag.stat("hearts") end
function H.heal(n)
    local had = store.run.hearts
    store.run.hearts = math.min(had + (n or 99), H.most())
    if store.run.hearts > had then
        show.sparks(who.pos + v2(0, 0.9), 24, show.red, 2)
        show.sound("chime", 0.4, 1.5)
    end
end
-- Words that texts may use: items.toml and experience.toml
logic.add("heal", H.heal)
logic.add("heart", function()
    store.run.more += 1
    H.heal()
end)
function H.drink()
    if store.run.hearts >= H.most() or not bag.has("potion") then return end
    act.ask("use", "potion")
end
-- What can be worn is put on at once if there is room for it
on("item", function(e)
    local slot = bag.item(e.id).slot
    if e.change > 0 and slot and not bag.worn(slot) then bag.wear(e.id) end
    if e.id == "coin" and e.change > 0 then show.sound("coin", 0.35, rand(0.95, 1.1)) end
end)
on("worn", function() store.run.hearts = math.min(store.run.hearts, H.most()) end)
on("level", function()
    show.sparks(who.pos + v2(0, 0.8), 60, show.gold, 5)
    show.sound("win", 0.5)
end)

hero:on("roll", function()
    show.dust(who.pos, 9, 2.2)
    show.sound("jump", 0.3, 1.3)
end)
on("anim", function(e)
    if e.who ~= who or e.name ~= "step" then return end
    show.sound("land", 0.07, rand(1.5, 1.8))
    if world.scene == "start" then show.dust(who.pos, 1, 0.6) end
end)

local fallen -- f(), in places.luau: what happens when no heart is left
function H.on_fallen(f) fallen = f end
function H.hurt(from, push)
    if H.safe > 0 or hero.safe or H.state ~= "play" or dialogue.active then return false end
    store.run.hearts -= 1
    H.safe = rules.safe
    who.vel = -show.way(who.pos, from) * (push or 9)
    who:flash({ 1, 0.3, 0.3 }, 0.25)
    cam:shake(0.3)
    show.sound("hurt", 0.7)
    show.sparks(who.pos + v2(0, 0.7), 18, show.red, 4)
    if store.run.hearts <= 0 then
        H.state = "dead"
        fallen()
    end
    return true
end

-- The blade reaches to the front and a little to the sides
local blow, strikes = 0, {}
-- f(reached, power) returns true if it struck something. reached(place, how much wider it is than a point)
function H.on_strike(f) table.insert(strikes, f) end
function H.reached(at, more)
    local way, far = show.way(who.pos, at)
    more = more or 0
    return far < rules.reach + more and (far < 0.7 + more or vector.dot(way, hero.dir) > 0.25)
end
local function strike()
    blow = rules.rest
    hero:hold(0.2, "slash")
    who.vel = hero.dir * 3
    show.sound("jump", 0.28, 1.8)
    local hit = false
    for _, f in strikes do
        hit = f(H.reached, rules.power + bag.stat("power")) or hit
    end
    if not hit then return end
    cam:shake(0.12)
    show.sound("hit", 0.45, rand(0.9, 1.1))
end

-- The light of Tallow, once he has it: it floats behind him and lights his way home
local flame, given = nil, false
function H.flame() -- from now on it belongs to somebody else
    local e = flame
    flame, given = nil, true
    return e
end
local function carry(dt)
    if bag.has("light") and not flame and not given then
        flame = world:spawn({
            sprite = { image = "light", glow = 1.8, order = 1.2 },
            pos = who.pos + v2(0, 1.6),
            light = { pos = { 0, 0, 1.4 }, color = { 1, 0.72, 0.36 }, power = 1.7, range = 9, flicker = 0.06 },
        })
    end
    if not flame then return end
    local at = who.pos - hero.dir * 0.8 + v2(0, 1.35 + math.sin(time.now * 2.6) * 0.12)
    flame.pos = damp(flame.pos, at, 6, dt)
end

local STILL = { x = 0, y = 0 }
function H.step(dt)
    local free = H.state == "play" and not dialogue.active
    local me = players.of(who)
    if me then me.still = not free end
    H.safe, blow = math.max(H.safe - dt, 0), math.max(blow - dt, 0)
    who.alpha = if H.safe > 0 and free and H.safe * 12 % 2 < 1 then 0.45 else 1
    if free then
        if input:pressed("attack") and blow == 0 and hero.state ~= "roll" then strike() end
        if input:pressed("drink") then H.drink() end
    end
    hero:step(dt, if free then nil else STILL)
    if H.state ~= "dead" then carry(dt) end
end

return H
