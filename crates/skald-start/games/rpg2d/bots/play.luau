-- scene: start
-- time: 600
-- Bot for `skald test`: begins a new game, talks to everybody, goes under the hill, finds key, goose and spoons, saves
-- and loads on the way, beats the collector, and brings light, spoons and goose home.
local dialogue = require("skald/dialogue")
local quests = require("skald/quests")
local save = require("skald/save")
local bag = require("skald/bag")
local me = require("hero")
local show = require("show")
local who = me.who
local village = world.scene == "start"
local foes = if village then nil else require("foes")
local boss = if village then nil else require("collector")
local mind = store._bot or { stage = 1 }
store._bot = mind
local beat, since, rest = 0, 0, 0
local want_way, way_age, goal = nil, 0, nil
local was, still, dodge_, side = who.pos, 0, 0, 1

on("won", function(e)
    if not facts.goose.home then fail("the goose is not at home") end
    if not facts.odo.spoons then fail("Odo has no spoons") end
    if quests.state("light") ~= "done" or quests.state("goose") ~= "done" then fail("a quest is still open") end
    pass(`Tallow has light after {math.floor(e.secs)} s, {e.falls} falls, {e.hearts} hearts left`)
end)

-- Walking: along the tiles, and a step aside where something stands in the way
local function to(at, near)
    if select(2, show.way(who.pos, at)) < near then return nil end
    if goal ~= at or way_age <= 0 or not want_way then
        goal, way_age = at, 0.4
        want_way = canvas:way(who.pos, at) or { at }
    end
    while #want_way > 1 and select(2, show.way(who.pos, want_way[1])) < 0.45 do
        table.remove(want_way, 1)
    end
    local dir = show.way(who.pos, if #want_way <= 1 then at else want_way[1])
    if dodge_ > 0 then dir = v2(-dir.y, dir.x) * side + dir * 0.2 end
    return { x = dir.x, y = dir.y }
end
local function tap(key) return { [key] = beat % 12 == 0 } end
local function use(at, near) return to(at, near) or tap("use") end
-- To somebody and through the conversation, with these answers where they are on offer
local function talk(name, answers)
    if not dialogue.active then return use(world:find(name).pos, 1.4) end
    local list = dialogue.choices()
    if #list == 0 then
        dialogue.next()
        return {}
    end
    for _, a in answers do
        if dialogue.choose(a) then return {} end
    end
    dialogue.choose(1)
    return {}
end

-- Fighting ------------------------------------------------------------------------
local function hit(at, far, reach)
    local dir = show.way(who.pos, at)
    if far < reach and rest <= 0 then
        rest = 0.36
        return { x = dir.x, y = dir.y, attack = true }
    end
    local k = if far > reach - 0.1 then 1 else 0.3
    return { x = dir.x * k, y = dir.y * k }
end
local function against(shots)
    for _, s in shots do
        local _, far = show.way(who.pos, s.at)
        if not s.mine and far < 2.0 then return hit(s.at, far, 2.0) end
    end
    return nil
end
local function fight()
    if not foes or foes.calm then return nil end
    if store.run.hearts <= 2 and bag.has("potion") then return tap("drink") end
    local back = against(foes.shots)
    if back then return back end
    local best, near = nil, 5.5
    for _, f in foes.all do
        local dir, far = show.way(who.pos, f.e.pos)
        if far < near and (f.awake or far < 3) and not world:ray(who.pos + v2(0, 0.2), dir, far, who) then
            best, near = f, far
        end
    end
    return best and hit(best.e.pos, near, 1.6)
end
local function duel()
    local ring, e = boss.ring(), world:find("collector")
    if store.run.hearts <= 2 and bag.has("potion") then return tap("drink") end
    if ring then
        local dir, far = show.way(who.pos, ring.at)
        if ring.r < far + 0.2 and far - ring.r < 1.4 then return { x = dir.x, y = dir.y, dodge = beat % 2 == 0 } end
    end
    local _, far = show.way(who.pos, e.pos)
    return against(foes.shots) or fight() or hit(e.pos, far, 2.3)
end

-- What is to be done, one after another ----------------------------------------------
local function walk(x, y) return { go = function() return to(v2(x, y), 0.5) end } end
local function chest(name)
    return { go = function()
        local e = world:find(name .. "/chest")
        if e.clip == "open" then return nil end
        return use(e.pos, 1.3)
    end }
end
local function person(name, answers, done)
    return { go = function()
        if done() and not dialogue.active then return nil end
        return talk(name, answers)
    end }
end
local LIST = {
    start = {
        person("marrit", { "I'll get it back" }, function() return quests.state("light") ~= "none" end),
        person("odo", { "Did he take", "I'll find", "Nothing" }, function()
            return quests.state("spoons") ~= "none"
        end),
        person("pim", { "That is a brave" }, function() return quests.state("goose") ~= "none" end),
        person("bram", { "What's down", "I'm going" }, function() return dialogue.visits("bram/meet") > 0 end),
        walk(22, 26.4),
    },
    vault = {
        walk(23.6, 17),
        walk(10.2, 14),
        walk(4, 16.4),
        chest("west"),
        { go = function()
            if not bag.has("key") then fail("there is no key in the chest") end
            if mind.saved then
                if not store.run.taken then fail("the saved game has forgotten the chests") end
                return nil
            end
            mind.saved = true
            store._bot = mind
            save.write("bot")
            save.load("bot")
            return {}
        end },
        walk(35.2, 14.3),
        { go = function()
            if facts.goose.found and not dialogue.active then return nil end
            return talk("goose", { "Pim is waiting" })
        end },
        walk(41.4, 12.7),
        chest("east"),
        { go = function()
            if facts.vault.open then return nil end
            return use(v2(23, 20.2), 0.7)
        end },
        walk(23, 24),
        walk(29, 29.8),
        walk(28.8, 36.6),
        chest("hall"),
        walk(23, 40),
        { go = function()
            if boss.state == "done" and not dialogue.active then return nil end
            if boss.state == "fight" then return duel() end
            if dialogue.active then return talk("collector", { "I", "It's dark", "The king" }) end
            return to(v2(23, 46), 0.4) or {}
        end },
        { go = function()
            if not bag.has("light") then fail("the collector has kept the light") end
            return to(v2(20.5, 8.45), 0.2) or {}
        end },
    },
    home = {
        { go = function()
            if facts.lamp.lit and me.state == "play" then return nil end
            if me.state ~= "play" then return {} end
            return use(world:find("beacon").pos, 2.2)
        end },
        person("odo", { "Nothing" }, function() return facts.odo.spoons end),
        { go = function()
            if facts.goose.home then return nil end
            return if dialogue.active then talk("pim", {}) else to(world:find("pim").pos, 1.4) or {}
        end },
        person("marrit", {}, function() return facts.lamp.thanked end),
        { go = function() return if dialogue.active then talk("marrit", {}) else {} end },
    },
}

return function(dt)
    beat += 1
    if not store.playing then
        if time.now > 30 then fail("the game does not begin") end
        return { menu_ok = beat % 20 == 0 }
    end
    if me.state == "dead" then return {} end
    if store.run.falls > 5 then fail("he falls again and again") end
    since, rest, way_age, dodge_ = since + dt, rest - dt, way_age - dt, dodge_ - dt
    local what = if not village then "vault" elseif bag.has("light") or facts.lamp.lit then "home" else "start"
    if mind.what ~= what or mind.falls ~= store.run.falls then
        mind.what, mind.falls, mind.stage, since = what, store.run.falls, 1, 0
    end
    local list = LIST[what]
    local now = list[math.min(mind.stage, #list)]
    if since > 90 then fail(`stuck at step {mind.stage} of '{what}' at {who.pos}`) end
    if me.state == "play" and not dialogue.active and boss and boss.state ~= "fight" then
        local blow = fight()
        if blow then return blow end
    end
    local keys = now.go()
    if not keys then
        mind.stage, since = mind.stage + 1, 0
        store._bot = mind
        return {}
    end
    -- Not getting anywhere: a step to the side
    if (keys.x or 0) ~= 0 or (keys.y or 0) ~= 0 then
        still += dt
        if select(2, show.way(was, who.pos)) > 0.5 then
            was, still = who.pos, 0
        elseif still > 0.8 then
            dodge_, still, side = 0.35, 0, -side
        end
    else
        still = 0
    end
    return keys
end
