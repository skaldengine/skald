-- Was in einer Partie herumliegt: `[items.<name>]`, wo es liegt: `[[loot]]`, und was jemand tragen kann: `[bag]`.
-- Hier wird gelesen und gerechnet, das Übrige steht in `loot` und `bag`. Beschreibung in docs/en/matches.md#loot
local arms = require("skald/arms")
local I = {}

local KINDS = {
    -- n: so viel liegt da, stack: so viel davon geht in einen Platz, amount: was eines bewirkt
    ammo = { n = 30, stack = 60, amount = 0 },
    heal = { n = 1, stack = 3, amount = 50 },
    armour = { n = 1, stack = 2, amount = 50 },
    room = { n = 1, stack = 1, amount = 4 },
    weapon = { n = 1, stack = 1, amount = 0 },
}
local KEYS = {
    kind = "ammo", title = "", model = "", scale = 1, rot = { 0, 0, 0 }, up = 0, glow = 1, n = 0, stack = 0,
    amount = -1, most = 0, secs = 3, fits = {}, weapon = "", with = 0, odds = 1, worth = 0, icon = "",
}
I.BAG = { room = 6, places = 2, armour = 100, start = {}, reach = 1.8 }
I.PLACE = { pos = { 0, 0, 0 }, radius = 0, n = 1, of = {} }

local function sorted(t)
    local out = {}
    for n in t do
        table.insert(out, n)
    end
    table.sort(out)
    return out
end
local function weapon(x, at, bad)
    if x.weapon == "" then x.weapon = x.name end
    local ok, w = pcall(arms.load, x.weapon)
    if not ok then return bad(`{at}: weapon "{x.weapon}" is missing or wrong: {w}`) end
    if x.title == "" then x.title = w.title end
    -- Liegt auf der Seite
    if x.model == "" then
        x.model, x.scale = w.hold.model, x.scale * w.hold.scale
        x.rot, x.up = { 0, 0, 90 }, if x.up == 0 then 0.04 else x.up
    end
    -- Ohne eigene Angabe zählt, was sie in einer Sekunde anrichtet
    if x.worth == 0 then x.worth = w.damage * w.pellets * math.min(w.rate, 600) / 60 end
end
function I.check(c, at, bad)
    local fill = require("skald/arms/desc").fill
    local all = {}
    for name, raw in c.items do
        local here = `{at}: items.{name}`
        if type(name) ~= "string" or #name > 40 or string.find(name, "[@,]") then
            bad(`{here}: the name has to be a word of at most 40 letters`)
            continue
        end
        local x = fill(raw, KEYS, here, bad, { kind = sorted(KINDS) })
        x.name = name
        local k = KINDS[x.kind]
        if not k then continue end
        if x.kind == "weapon" then weapon(x, here, bad) end
        for key in k do
            if x[key] == KEYS[key] then x[key] = k[key] end
        end
        if x.title == "" then x.title = name end
        if x.model == "" then bad(`{here}: needs a model`) end
        if x.n < 1 or x.stack < 1 or x.odds < 0 or x.secs < 0 then
            bad(`{here}: n and stack have to be at least 1, odds and secs at least 0`)
        end
        if x.kind == "ammo" and #x.fits == 0 then bad(`{here}: fits = ["smg"] has to say which weapons it is for`) end
        for _, w in x.fits do
            if not pcall(arms.load, w) then bad(`{here}: fits: there is no weapon "{w}"`) end
        end
        all[name] = x
    end
    c.items = all
    -- Was man mit einer Taste benutzt, in fester Reihenfolge: erst Heilen, dann Rüstung
    c.uses = {}
    for _, kind in { "heal", "armour" } do
        for _, n in sorted(all) do
            if all[n].kind == kind then table.insert(c.uses, n) end
        end
    end
    for i, x in c.loot do
        for _, n in x.of do
            if not all[n] then bad(`{at}: [[loot]] {i}: there is no [items.{n}]`) end
        end
        if x.n < 1 or x.radius < 0 then bad(`{at}: [[loot]] {i}: n has to be at least 1, radius at least 0`) end
    end
    if #c.loot > 0 and next(all) == nil then bad(`{at}: [[loot]] needs at least one [items.<name>]`) end
    for n in c.bag.start do
        if not all[n] then
            bad(`{at}: [bag] start: there is no [items.{n}]`)
        elseif all[n].kind == "weapon" or all[n].kind == "room" then
            bad(`{at}: [bag] start: "{n}" cannot lie in a bag. Weapons at the start belong into loadouts`)
        end
    end
end

-- Gibt es in dieser Partie Beute?
function I.on(c) return c ~= nil and c.items ~= nil and next(c.items) ~= nil end
-- Munition für eine Waffe, in fester Reihenfolge
function I.ammo(c, name)
    c.feeds = c.feeds or {}
    local list = c.feeds[name]
    if not list then
        list = {}
        for _, n in sorted(c.items) do
            if c.items[n].kind == "ammo" and table.find(c.items[n].fits, name) then table.insert(list, n) end
        end
        c.feeds[name] = list
    end
    return list
end
-- Belegte Plätze
function I.used(c, items)
    local n = 0
    for k, v in items do
        n += math.ceil(v / c.items[k].stack)
    end
    return n
end
-- Wie viele Stück davon noch hineingehen
function I.space(c, items, room, name)
    local x, have = c.items[name], items[name] or 0
    local free = math.max(0, room - I.used(c, items))
    return free * x.stack + math.ceil(have / x.stack) * x.stack - have
end
-- Eines davon nach `odds`. `roll`: 0 … 1
function I.draw(c, of, roll)
    local list, sum = if #of > 0 then of else sorted(c.items), 0
    for _, n in list do
        sum += c.items[n].odds
    end
    local at = roll * sum
    for _, n in list do
        at -= c.items[n].odds
        if at < 0 then return n end
    end
    return list[#list]
end

return I
