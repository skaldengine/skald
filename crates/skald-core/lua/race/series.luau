-- Meisterschaften aus `championships/<name>.toml`: Runden in mehreren Szenen, eine Klasse, Gegner, die in sie passen,
-- Preisgeld. Welche gerade läuft, steht im Spielstand und übersteht den Wechsel der Szene.
--   local series = require("skald/race/series")
--   series.begin("autumn")                       -- im Menü: merken und zur ersten Runde
--   series.race({ player = player })             -- in jeder Szene statt race.start
local S = {}
local race = require("skald/race")
local cup = require("skald/race/cup")
local FILE = {
    "title", "about", "class", "rounds", "points", "prize", "bonus", "after", "drivers", "laps", "pits", "wear",
    "damage", "level",
}
local ROUND = { "scene", "title", "laps", "weather", "pits", "wear" }
local DRIVER = { "name", "car", "level", "paint", "livery" }
local NOW, WON = "series/now", "series/won"
local read = {}

local function known(name, t, list, what)
    for k in t do
        if not table.find(list, k) then
            error(`championships/{name}.toml: {what} has no key '{k}'. There are: {table.concat(list, ", ")}`, 0)
        end
    end
end
-- Eine Meisterschaft, so wie sie in der Datei steht
function S.get(name)
    local d = read[name]
    if d then return d end
    d = data("championships/" .. name)
    known(name, d, FILE, "the file")
    if not d.rounds or #d.rounds == 0 then error(`championships/{name}.toml needs [[rounds]], each with a scene`, 0) end
    for i, r in d.rounds do
        known(name, r, ROUND, "[[rounds]]")
        if not r.scene then error(`championships/{name}.toml: round {i} needs scene`, 0) end
    end
    for _, r in d.drivers or {} do known(name, r, DRIVER, "[[drivers]]") end
    d.name, d.title = name, d.title or name
    read[name] = d
    return d
end
local function book(d)
    local scenes = {}
    for i, r in d.rounds do scenes[i] = r.scene end
    return cup({ name = "series/" .. d.name, rounds = scenes, points = d.points })
end
-- Bester Platz am Ende, nil: noch nie zu Ende gefahren
function S.won(name)
    local w = store[WON]
    return w and w[name]
end
-- Alle: { name, title, about, class, rounds, round, won, locked }. `locked`: Welche vorher unter die ersten drei muss
function S.list()
    local out = {}
    for _, name in folder("championships") do
        local d = S.get(name)
        local after = d.after and (S.won(d.after) or 99) > 3 and S.get(d.after).title or nil
        table.insert(out, {
            name = name, title = d.title, about = d.about, class = d.class, rounds = #d.rounds,
            round = book(d).round(), won = S.won(name), locked = after,
        })
    end
    return out
end
-- Darf dieses Auto mit? Zu schnell für die Klasse: nein, und warum
function S.allows(name, make)
    local d = S.get(name)
    if not d.class then return true end
    local shop = require("skald/race/workshop")
    local r = shop.rate(make)
    if r.points <= shop.limit(d.class) then return true end
    return false, `{r.points} points are too many for class {d.class}, at most {shop.limit(d.class)}`
end
function S.now() return store[NOW] end
-- Merken, dass sie läuft, ohne die Szene zu wechseln: für eine Szene, in der die erste Runde schon ist
function S.enter(name, again)
    local b = book(S.get(name))
    if again or b.done() then b.reset() end
    store[NOW] = name
    return b
end
-- Anfangen oder weitermachen, wo sie stehen blieb
function S.begin(name, again) S.enter(name, again).next() end
function S.leave() store[NOW] = nil end
function S.standings(name)
    local n = name or S.now()
    return if n then book(S.get(n)).standings() else {}
end

local function pay(d, list, place)
    local n = list and list[place]
    if n and n > 0 then require("skald/race/workshop").earn(n) end
    return n or 0
end
-- Was dieses Rennen einbrachte: { place, points, money, over, final }
S.result = nil
local function finish(d, b, results, who, then_)
    local place = 0
    for i, r in results do
        if r.car == who then place = i end
    end
    local list = b.add(results)
    local out = { place = place, points = b.points[place] or 0, money = pay(d, d.prize, place), over = b.done() }
    if out.over then
        for i, r in list do
            if who.alive and r.name == who.name then out.final = i end
        end
        local won = store[WON] or {}
        won[d.name] = math.min(won[d.name] or 99, out.final or 99)
        store[WON] = won
        out.money += pay(d, d.bonus, out.final)
        store[NOW] = nil
    end
    S.result = out
    emit("series", { name = d.name, place = place, over = out.over, final = out.final })
    if then_ then then_(results, out) end
end

-- Die Runde, die in dieser Szene dran ist. `o` wie bei race.start, was dort steht, gilt vor der Datei
function S.race(o)
    o = table.clone(o or {})
    local name = S.now()
    if not name then return race.start(o) end
    local d, who = S.get(name), o.player or world:find("player")
    local b = book(d)
    local round = d.rounds[math.min(b.round(), #d.rounds)]
    for _, k in { "laps", "pits", "wear", "damage", "level", "weather" } do
        if o[k] == nil then o[k] = if round[k] ~= nil then round[k] else d[k] end
    end
    local names, makes, paints = {}, {}, {}
    for i, r in d.drivers or {} do
        names[i], makes[i], paints[i] = r.name or "rival " .. i, r.car or who.car.make, r.paint or {}
    end
    if #names > 0 then o.rivals, o.names, o.makes, o.paints = #names, names, makes, paints end
    local after = o.on_finish
    o.on_finish = function(results) finish(d, b, results, who, after) end
    S.result = nil
    race.start(o)
    -- Jeder Gegner bekommt Teile, bis er knapp in die Klasse passt, und fährt so gut, wie es in der Datei steht
    for i, r in d.drivers or {} do
        local e = world:find(names[i])
        if not e or not e.car then continue end
        if d.class then
            local shop = require("skald/race/workshop")
            e.car:rebuild((shop.rival(e.car.make, d.class, i * 0.37 % 1)))
        end
        if r.level and e.car.driver then
            local m = e.car.driver
            m.level = r.level
            e.car.driver = m
        end
        if r.livery then require("skald/race/livery").apply(e, r.livery, { number = i + 1 }) end
    end
end
-- Zur nächsten Runde, oder false: Sie ist zu Ende
function S.next()
    local name = S.now()
    if not name then return false end
    local b = book(S.get(name))
    if b.done() then return false end
    b.next()
    return true
end
return S
