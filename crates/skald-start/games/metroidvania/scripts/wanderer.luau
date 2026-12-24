-- The hero: how he moves and strikes, what hurts him, and what the three relics change.
local platformer = require("skald/platformer")
local show = require("show")
local rooms = require("rooms")
local rules = data("balance").hero
local W = { hearts = 0, safe = 0, state = "play", kills = 0 } -- play, still (nothing moves him), hurt

local who = world:find("hero")
W.who = who
-- Every number of the movement can be changed here: skald docs 2d. Climbing, the second jump and the dash come later
local hero = platformer.new(who, { speed = 7, height = 2.7, wall = false, jumps = 1, dashes = 0, dash_ways = 2 })
W.hero = hero

-- What a relic does, what it is called, and the line below its name
W.relics = {
    claws = { set = { wall = true }, name = "Claws", what = "Slide down walls and jump off them", key = "jump" },
    wings = { set = { jumps = 2 }, name = "Wings", what = "Jump once more in the air", key = "jump" },
    dash = { set = { dashes = 1 }, name = "Arrow", what = "Dash, also through veils", key = "dodge" },
}
function W.learn()
    for name in store.run.relics do
        for k, v in W.relics[name].set do
            hero.set[k] = v
        end
    end
end
function W.most() return rules.hearts + store.run.hearts end
function W.heal() W.hearts = W.most() end

hero:on("jump", function()
    show.dust(who.pos, 8)
    show.sound("jump", 0.45)
end)
hero:on("air_jump", function()
    show.sparks(who.pos, 14, show.blue, 2)
    show.sound("jump", 0.4, 1.25)
end)
hero:on("wall_jump", function()
    show.dust(who.pos + v2(0, 0.4), 8, 1.4)
    show.sound("jump", 0.45, 1.1)
end)
hero:on("dash", function()
    show.sparks(who.pos + v2(0, 0.6), 18, show.violet, 2.5)
    show.sound("jump", 0.4, 1.7)
end)
hero:on("land", function(speed)
    show.dust(who.pos, math.floor(speed), 1.5)
    if speed > 5 then show.sound("land", clamp(speed / 22, 0.1, 0.6)) end
end)

-- The place he comes back to after spikes: ground on both sides and nothing sharp
local spot = who.pos
local ground = canvas:map("ground")
local function spiky(at) return ground:get(at) == "spikes" end
local function remember()
    if not who.grounded or who.ground then return end
    for _, x in { -0.9, 0.9 } do
        local at = who.pos + v2(x, 0.3)
        if spiky(at) or spiky(at - v2(0, 1)) or not world:ray(at, v2(0, -1), 0.9) then return end
    end
    spot = who.pos
end

-- Put him somewhere at once
function W.place(at)
    who:teleport(at)
    who.vel, spot, hero.state = v2(0, 0), at, "fall"
    rooms.step(at)
    canvas:jump()
end

local fallen -- f(), in start.luau: what happens when no heart is left
function W.on_fallen(f) fallen = f end

-- `from`: where it came from. `sharp`: spikes, which put him back to the last safe place
function W.hurt(from, sharp)
    if W.state ~= "play" or W.safe > 0 and not sharp then return end
    W.hearts, W.safe = W.hearts - 1, rules.safe
    who:flash({ 1, 0.3, 0.3 }, 0.25)
    cam:shake(0.35)
    show.sound("hurt", 0.7)
    show.sparks(who.pos + v2(0, 0.7), 24, show.red, 5)
    if W.hearts <= 0 then
        W.state, who.vel = "hurt", v2(0, 0)
        return fallen()
    end
    if not sharp then
        who.vel = v2(if who.pos.x < from.x then -6 else 6, 7)
        hero.t.lock = 0.18 -- so long the keys do not count
        return
    end
    W.state, who.vel = "hurt", v2(0, 0)
    go(function()
        tween(0.25, function(k) who.dissolve = k end)
        show.blink()
        W.place(spot)
        who.dissolve = 0
        W.state = "play"
    end)
end

-- The blade. It goes to the front, or up or down with the stick, and follows him while it can be seen
local blade, cut = nil, 0
local strikes = {}
-- f(middle of the lower edge, size, way) returns true if it struck something
function W.on_strike(f) table.insert(strikes, f) end

local function strike()
    local y = input.y
    local way = if y > 0.5 then v2(0, 1) elseif y < -0.5 and not who.grounded then v2(0, -1) else v2(hero.face, 0)
    cut = rules.strike
    if blade then blade:remove() end
    blade = world:spawn({ sprite = { image = "slash", order = 6, glow = 1.4 }, pos = who.pos })
    blade.flip = way.x < 0
    blade.angle = way.y * 90
    who:play("strike", { again = true })
    show.sound("jump", 0.3, 1.9)
    local size = if way.x ~= 0 then v2(2.0, 1.7) else v2(1.7, 1.9)
    local at = who.pos + (if way.x ~= 0 then v2(way.x * 1.2, -0.1) elseif way.y > 0 then v2(0, 1.1) else v2(0, -1.3))
    local hit = false
    for _, f in strikes do
        hit = f(at, size, way) or hit
    end
    -- Striking downwards carries him, off spikes too
    if way.y < 0 and (hit or spiky(who.pos - v2(0, 0.6)) or spiky(who.pos - v2(0, 1.2))) then
        who.vel = v2(who.vel.x, hero:jump_speed(1.9))
        hero.left, hero.dashes, hero.held = hero.set.jumps - 1, hero.set.dashes, false
        if not hit then show.sound("hit", 0.3, 1.6) end
    elseif hit and way.x ~= 0 then
        who.vel -= v2(way.x * 3, 0)
    end
end
local function follow(dt)
    cut = math.max(cut - dt, 0)
    if not blade then return end
    if cut < rules.strike - 0.18 then
        blade:remove()
        blade = nil
        return
    end
    blade.pos = who.pos + v2(0, 0.75)
end

-- Every few foes give a heart back
function W.killed()
    if W.hearts >= W.most() then return end
    W.kills += 1
    if W.kills < rules.kills then return end
    W.kills, W.hearts = 0, W.hearts + 1
    show.sparks(who.pos + v2(0, 0.8), 30, show.red, 3)
    show.sound("coin", 0.6, 0.8)
end
function W.charge() return W.kills / rules.kills end

local STILL = { x = 0, y = 0 }
function W.step(dt)
    W.safe = math.max(W.safe - dt, 0)
    who.alpha = if W.safe > 0 and W.state == "play" and W.safe * 12 % 2 < 1 then 0.45 else 1
    if W.state == "play" and input:pressed("attack") and cut == 0 and hero.state ~= "dash" then strike() end
    hero.set.clips = cut < rules.strike - 0.18 -- while he strikes, his picture is not that of running
    hero:step(dt, if W.state == "play" then nil else STILL)
    follow(dt)
    if W.state ~= "play" then return end
    if spiky(who.pos + v2(0, 0.2)) then return W.hurt(who.pos, true) end
    remember()
end

return W
