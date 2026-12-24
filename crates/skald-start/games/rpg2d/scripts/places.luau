-- Ways between the scenes, names of the rooms, where one wakes after a defeat, and saved games. Numbers: places.toml
local board = require("skald/board")
local save = require("skald/save")
local logic = require("skald/logic")
local dialogue = require("skald/dialogue")
local show = require("show")
local hero = require("hero")
local here = data("places")[world.scene]
local who = hero.who
local P = { room = nil, busy = false }

local function inside(a, at) return at.x > a[1] and at.x < a[3] and at.y > a[2] and at.y < a[4] end
local function room_at(at)
    for _, r in here.room do
        if inside(r.area, at) then return r end
    end
    return nil
end
function P.inside(name)
    for _, r in here.room do
        if r.name == name then return inside(r.area, who.pos) end
    end
    return false
end

-- A saved game puts him back to where he stood
on("saving", function()
    if not store.playing or P.busy then return end
    store.run.at = { who.pos.x, who.pos.y }
end)
on("saved", function() if not P.busy and store.run then store.run.at = nil end end)
function save.place() return if P.room then P.room.name else "Tallow" end

-- Into another scene, or into the same once more. `at`: where he stands there
function P.leave(scene, at)
    if P.busy then return end
    P.busy, hero.state = true, "still"
    go(function()
        show.iris(who.pos, true)
        world.fade = 0
        store.run.at = at
        world:load(scene)
    end)
end
-- Where he stands when the scene begins, with the picture opening around him
function P.arrive()
    local at = store.run.at
    store.run.at = nil
    if at then who:teleport(v2(at[1], at[2])) end
    canvas:jump()
    show.iris(who.pos, true, 0)
    world.fade, hero.state = 1, "still"
    go(function()
        wait(0.1)
        show.iris(who.pos, false, 0.6)
        hero.state = "play"
    end)
end

-- No heart left: he wakes at the last safe place. What was found stays found, who worked there is back
hero.on_fallen(function()
    store.run.falls += 1
    show.sound("lose", 0.6)
    go(function()
        tween(0.8, function(k) who.dissolve = k end)
        wait(0.4)
        local w = store.run.wake
        store.run.hearts = hero.most()
        P.busy = true
        store.run.at = w and w.at
        tween(0.5, function(k) world.fade = 1 - k end)
        world:load(if w then w.scene else world.scene)
    end)
end)

local function enter(r)
    P.room = r
    if r.wake then store.run.wake = { scene = world.scene, at = r.wake } end
    if r.save then save.auto(r.name) end
    local key = world.scene .. r.name
    if store.run.shown[key] then return end
    store.run.shown[key] = true
    board.banner(r.name, 2.4, { small = r.small })
end
local told = nil -- the way whose refusal was said last
function P.step()
    if P.busy or hero.state ~= "play" or dialogue.active then return end
    local r = room_at(who.pos)
    if r and r ~= P.room then enter(r) end
    local stands = nil
    for _, w in here.way do
        if not inside(w.area, who.pos) then continue end
        stands = w
        if not w.when or logic.check(w.when, "places.toml") then
            show.sound("land", 0.5, 0.8)
            return P.leave(w.to, w.at)
        end
        if told ~= w and w.refused then dialogue.bark(w.refused) end
    end
    told = stands
end

return P
