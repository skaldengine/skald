import json
WICK = '''-- A lamp that somebody has to light. It burns down, and a slime beside it blows it out.
local Wick = component({
    secs = slider(38, 1, 300, "s"), -- how long it burns
    left = 0, -- how much of that is still there
    calm = slider(6, 0, 30, "s"), -- from here on it flickers and gets small
})
Wick.saves = { "left" }

function Wick:start()
    self.k = 0
    self.object:add("use", { text = "Light", reach = 1.8, offset = v3(0, 1.7, 0),
        free = function() return self.left < self.secs * 0.7 end,
        run = function() self:light() end })
end
function Wick:light()
    self.left = self.secs
    local at = self.object.pos + v2(0, 0.9)
    fx:burst({ kind = "sparks", pos = at, count = 26, spread = 2.4, size = 0.05, life = 0.6, drag = 3,
        color = { 3, 1.7, 0.6, 1 } })
    audio:play("coin", { vol = 0.5, pitch = 0.8 })
    emit("lit", { who = self.object })
end
function Wick:tick(dt)
    if self.left > 0 then
        self.left = math.max(self.left - dt, 0)
        for _, e in world:near(self.object.pos, 1.1, "slime") do
            if e.dissolve == 0 then self.left = 0 end
        end
        if self.left == 0 then
            audio:play("hurt", { vol = 0.3, pitch = 0.6 })
            emit("dark", { who = self.object })
        end
    end
    local want = clamp(self.left / self.calm, 0, 1)
    self.k = damp(self.k, want, 6, dt)
    self.object.glow = 1.7 * self.k
    self.object:light({ power = 1.7 * self.k })
end
return Wick
'''
START = '''-- The night watch: all lamps have to burn at the same time before the night is over.
local topdown = require("skald/topdown")
local board = require("skald/board")
local menu = require("skald/menu")
local HEARTS, NIGHT = 4, 150

local who = world:find("hero")
local hero = topdown.new(who, { speed = 5.4 })
local hearts, safe, blow = HEARTS, 0, 0
local state, left = "play", NIGHT

local function again() world:load("start") end
local function ends(as)
    if state ~= "play" then return end
    state = as
    audio:play(if as == "won" then "win" else "hurt")
    emit("over", { how = as, left = left, hearts = hearts })
end
local function burning()
    local n, all = 0, 0
    for _, wick in world:components("wick") do
        all += 1
        if wick.left > 0 then n += 1 end
    end
    return n, all
end

on("stung", function(ev)
    if safe > 0 or hero.safe or state ~= "play" then return end
    hearts, safe = hearts - 1, 1
    local away = who.pos - ev.from
    who.vel = away / math.max(vector.magnitude(away), 0.1) * 9
    who:flash({ 1, 0.3, 0.3 }, 0.25)
    cam:shake(0.3)
    audio:play("hurt", { vol = 0.7 })
    if hearts == 0 then ends("fallen") end
end)
on("lit", function()
    local n, all = burning()
    if n == all then ends("won") end
end)

local function strike()
    blow = 0.32
    hero:hold(0.2, "slash")
    who.vel = hero.dir * 3
    for _, slime in world:components("slime") do
        local way = slime.object.pos - who.pos
        local far = vector.magnitude(way)
        if slime.hp > 0 and far < 1.9 and (far < 0.9 or vector.dot(way / far, hero.dir) > 0.25) then
            slime:hit(who.pos)
            cam:shake(0.12)
        end
    end
end

function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again }) end
    safe, blow = math.max(safe - dt, 0), math.max(blow - dt, 0)
    if state == "play" then
        left -= dt
        if left <= 0 then ends("late") end
        if input:pressed("attack") and blow == 0 and hero.state ~= "roll" then strike() end
    elseif input:pressed("use") then
        again()
    end
    hero:step(dt, if state == "play" then nil else { x = 0, y = 0 })
end

local TEXT = { won = "The village sleeps", late = "The night is over", fallen = "The watchman has fallen" }
function draw()
    local n, all = burning()
    board.bar(hearts / HEARTS, { at = "bottom left", text = "Watchman", low = 0.3 })
    board.count(`{n} / {all}`, { at = "top right", text = "Lamps" })
    if state == "play" then
        board.clock(math.max(left, 0), { low = 20 })
        board.keys({ { "move", "Walk" }, { "use", "Light a lamp" }, { "attack", "Strike" } }, { secs = 12 })
        return
    end
    ui:text(ui.width / 2, 340, TEXT[state], { size = 72, align = 0.5, color = { 1, 0.93, 0.8, 1 } })
    board.press("use", "Play again")
end
'''
BOT = '''-- scene: start
-- time: 150
-- Goes from lamp to lamp, fights what comes near, and wants all of them to burn.
local hero = world:find("hero")
local ORDER = { "lamp_gate", "lamp_west", "lamp_south", "lamp_east", "lamp_middle" }
local WAY = {
    lamp_gate = { { 27, 9 } },
    lamp_west = { { 27, 18 }, { 16, 18.4 }, { 11, 20 } },
    lamp_south = { { 16, 18.4 }, { 25, 20 }, { 27, 29 } },
    lamp_east = { { 29, 24 }, { 31, 19.4 }, { 38.5, 19 }, { 43, 20 } },
    lamp_middle = { { 38.5, 19 }, { 28, 19 } },
}
local at, step, wait_, since = 1, 1, 0, 0

on("over", function(ev)
    if ev.how == "won" then pass(`all lamps burn, {math.floor(ev.left)} s left`) else fail(ev.how) end
end)

return function(dt)
    wait_ -= dt
    since += dt
    if since > 40 then fail(`stuck before {ORDER[at]} at {hero.pos.x}, {hero.pos.y}`) end
    for _, foe in world:near(hero.pos, 2.6, "slime") do
        if foe.dissolve > 0 then continue end
        local way = foe.pos - hero.pos
        local far = vector.magnitude(way)
        way = way / math.max(far, 0.01)
        if far < 1.7 and wait_ <= 0 then
            wait_ = 0.36
            return { x = way.x, y = way.y, attack = true }
        end
        local k = if far < 1.2 then -1 elseif far > 1.5 then 1 else 0
        return { x = way.x * k, y = way.y * k }
    end
    local lamp = world:find(ORDER[at])
    local goal = WAY[ORDER[at]][step]
    local d = (if goal then v2(goal[1], goal[2]) else lamp.pos + v2(0, -0.9)) - hero.pos
    local far = vector.magnitude(d)
    if goal then
        if far < 0.6 then step += 1 end
        return { x = d.x / far, y = d.y / far }
    end
    if lamp:get("wick").left > 0 then
        at, step, since = math.min(at + 1, #ORDER), 1, 0
        return {}
    end
    if far > 0.25 then return { x = d.x / far, y = d.y / far } end
    if wait_ > 0 then return { y = 0.2 } end
    wait_ = 0.5
    return { y = 0.2, use = true }
end
'''
def dump(name, steps):
    json.dump(steps, open(f"trial/steps/{name}.json", "w", encoding="utf-8"), indent=1, ensure_ascii=False)
obj = lambda **a: {"call": "object", "args": a}
dump("02", [
    {"note": "The place"},
    obj(do="list", full=True),
    obj(do="delete", what=["king", "shrine"]),
    {"write": "scripts/components/wick.luau", "text": WICK},
    {"write": "prefabs/lamp.toml", "text": '# A lamp somebody has to light: scripts/components/wick.luau\n[root]\nsprite = { image = "lantern", glow = 0 }\nbody2d = { size = [0.7, 0.4] }\nlight = { pos = [0, 0.9, 1.1], color = [1.0, 0.62, 0.28], power = 0, range = 8, radius = 0.35, flicker = 0.15 }\nwick = {}\n'},
    obj(do="add", name="lamp_gate", prefab="lamp", **{"with": {"pos": [28.4, 9.6]}}),
    obj(do="add", name="lamp_west", prefab="lamp", **{"with": {"pos": [10.5, 21.2]}}),
    obj(do="add", name="lamp_south", prefab="lamp", **{"with": {"pos": [27, 30.6]}}),
    obj(do="add", name="lamp_east", prefab="lamp", **{"with": {"pos": [44, 21.2]}}),
    obj(do="add", name="lamp_middle", prefab="lamp", **{"with": {"pos": [27, 20.4]}}),
    {"write": "scripts/start.luau", "text": START},
    {"run": "rm bots/finish.luau"},
    {"write": "bots/watch.luau", "text": BOT},
    {"call": "check"},
])
dump("03", [
    {"note": "Does it work"},
    {"call": "change"},
    {"call": "state"},
    {"call": "describe"},
    {"call": "inspect"},
    {"call": "query", "args": {"filter": "lamp_gate"}},
    {"call": "test"},
])

dump("04", [
    {"note": "Playing by hand, and the finished game"},
    {"call": "eval", "args": {"code": "world:find('hero').pos = v2(28.4, 8.6)"}},
    {"call": "press", "args": {"keys": ["use"], "after": 20}},
    {"call": "query", "args": {"filter": "lamp_gate"}},
    {"call": "eval", "args": {"code": "return world:find('lamp_gate'):get('wick').left"}},
    {"note": "The watchman does not look at the lamp: first a step towards it"},
    {"call": "press", "args": {"move": "0;1", "frames": 6}},
    {"call": "press", "args": {"keys": ["use"], "after": 20}},
    {"call": "eval", "args": {"code": "return world:find('lamp_gate'):get('wick').left"}},
    {"call": "describe", "args": {"only": "visible"}},
    {"call": "project", "args": {"command": "build"}},
    {"run": "ls -la dist/*"},
    {"call": "project", "args": {"command": "pack check", "args": ["dist/Lamps"]}},
    {"call": "quit"},
])
