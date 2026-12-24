-- Werkstatt: Teile und Regler aus `workshop.toml`, was davon jemand hat und eingebaut hat, und wie schnell das Auto
-- damit ist. Was sie ändern, rechnet die Physik: car:rebuild(shop.build("kestrel")).
--   local shop = require("skald/race/workshop")
--   shop.start({ money = 5000 })
--   shop.buy("kestrel", "turbo")
--   shop.apply(player.car)
local S = { parts = {}, sliders = {}, classes = {}, locked = nil }
local OPTIONS = { money = 0, file = "workshop", name = "workshop", free = false }
local PART = { "name", "slot", "title", "about", "price", "cars", "set", "scale", "add", "model", "at", "rot" }
local SLIDER = { "name", "title", "about", "path", "how", "from", "to", "step", "unit", "needs", "cars" }
local CLASSES = {
    { name = "E", points = 400 }, { name = "D", points = 500 }, { name = "C", points = 575 },
    { name = "B", points = 650 }, { name = "A", points = 725 }, { name = "S", points = 825 },
    { name = "X", points = 999 },
}
local rules = nil
-- Der Spielstand einmal gelesen: { money, cars = { [Auto] = { owned, fitted, tune } } }
local saved = nil
-- Punkte je Auto mit einem einzigen Teil, und die Dinge, die ein Umbau an ein Auto hängt
local alone, hung = {}, {}

local function known(t, list, what)
    for k in t do
        if not table.find(list, k) then
            error(`{rules.file}.toml: {what} has no key '{k}'. There are: {table.concat(list, ", ")}`, 0)
        end
    end
end
local function read()
    local d = data(rules.file)
    known(d, { "part", "slider", "class" }, "the file")
    S.parts, S.sliders, S.classes, alone = {}, {}, d.class or CLASSES, {}
    local named = {}
    for i, p in d.part or {} do
        known(p, PART, "[[part]]")
        if not (p.name and p.slot) then error(`{rules.file}.toml: [[part]] {i} needs name and slot`, 0) end
        if named[p.name] then error(`{rules.file}.toml: there are two parts called '{p.name}'`, 0) end
        named[p.name] = true
        p.title, p.price = p.title or p.name, p.price or 0
        table.insert(S.parts, p)
    end
    for i, s in d.slider or {} do
        known(s, SLIDER, "[[slider]]")
        if not (s.name and s.from and s.to) or s.to <= s.from then
            error(`{rules.file}.toml: [[slider]] {i} needs name, from and to, and to is the larger one`, 0)
        end
        s.how = s.how or "scale"
        if not table.find({ "scale", "add", "set" }, s.how) then
            error(`{rules.file}.toml: slider '{s.name}': how is scale, add or set`, 0)
        end
        if s.needs and not named[s.needs] then
            error(`{rules.file}.toml: slider '{s.name}' needs '{s.needs}', and there is no [[part]] of that name`, 0)
        end
        s.title, s.path, s.step = s.title or s.name, s.path or s.name, s.step or (s.to - s.from) / 10
        table.insert(S.sliders, s)
    end
    table.sort(S.classes, function(a, b) return a.points < b.points end)
end
local function ready()
    if not rules then error("call shop.start{} before anything else of skald/race/workshop", 3) end
end
local function save() store[rules.name] = saved end
-- Was jemand für dieses Auto hat. `new`: gleich anlegen
local function own(make, new)
    ready()
    local c = saved.cars[make]
    if not c then
        c = { owned = {}, fitted = {}, tune = {} }
        if new then saved.cars[make] = c end
    end
    return c
end
local function find(list, name, what)
    for _, x in list do
        if x.name == name then return x end
    end
    error(`{rules.file}.toml has no {what} called '{name}'`, 3)
end
local function fits(x, make) return not x.cars or table.find(x.cars, make) ~= nil end

function S.start(o)
    rules = table.clone(OPTIONS)
    for k, v in o or {} do
        if OPTIONS[k] == nil then error(`shop.start has no option '{k}', see racing-game.md`, 2) end
        rules[k] = v
    end
    read()
    saved = store[rules.name] or { money = rules.money, cars = {} }
    -- Leere Tabellen kommen aus einem Spielstand als Listen zurück, das stört hier nicht
    saved.cars = saved.cars or {}
end
function S.money()
    ready()
    return saved.money
end
function S.earn(n)
    ready()
    saved.money += n
    save()
    return saved.money
end
function S.reset()
    saved = { money = rules.money, cars = {} }
    save()
end

-- Alle Teile für dieses Auto: { part, owned, fitted, missing }. `missing` sagt, warum es nicht zu haben ist
function S.list(make)
    local c, out = own(make), {}
    for _, p in S.parts do
        if not fits(p, make) then continue end
        local owned = rules.free or p.price == 0 or c.owned[p.name] == true
        local why = S.locked and S.locked(p, make)
        if not why and not owned and p.price > saved.money then why = "too expensive" end
        table.insert(out, { part = p, owned = owned, fitted = c.fitted[p.slot] == p.name, missing = why or nil })
    end
    return out
end
function S.buy(make, name)
    local p, c = find(S.parts, name, "part"), own(make, true)
    if not fits(p, make) then return false, "does not fit" end
    if rules.free or p.price == 0 or c.owned[name] then return true end
    local why = S.locked and S.locked(p, make)
    if why then return false, why end
    if saved.money < p.price then return false, "too expensive" end
    saved.money -= p.price
    c.owned[name] = true
    save()
    return true
end
-- Einbauen, kaufen inbegriffen. Was vorher an dieser Stelle saß, liegt danach im Regal
function S.fit(make, name)
    local ok, why = S.buy(make, name)
    if not ok then return false, why end
    own(make, true).fitted[find(S.parts, name, "part").slot] = name
    save()
    return true
end
function S.remove(make, slot)
    own(make, true).fitted[slot] = nil
    save()
end

-- Sitzt dieses Teil gerade in irgendeinem Platz?
local function has(c, name)
    for _, part in c.fitted do
        if part == name then return true end
    end
    return false
end
-- Alle Regler, die man bei diesem Auto stellen darf: { slider, value, missing }
function S.dials(make)
    local c, out = own(make), {}
    for _, s in S.sliders do
        if not fits(s, make) then continue end
        local why = if s.needs and not has(c, s.needs) then `needs {s.needs}` else nil
        table.insert(out, { slider = s, value = c.tune[s.name], missing = why })
    end
    return out
end
-- Einen Regler stellen, nil = wie ab Werk
function S.tune(make, name, value)
    local s = find(S.sliders, name, "slider")
    own(make, true).tune[name] = if value then clamp(value, s.from, s.to) else nil
    save()
end

local function change(p) return { set = p.set, scale = p.scale, add = p.add } end
-- Was ein Auto dieser Bauart mit allem Eingebauten und Eingestellten anders macht, für car:rebuild und world:rate_car
function S.build(make)
    local c, out = own(make), {}
    for _, p in S.parts do
        if c.fitted[p.slot] == p.name and fits(p, make) then table.insert(out, change(p)) end
    end
    for _, d in S.dials(make) do
        if not d.value or d.missing then continue end
        local paths, all = d.slider.path, {}
        for _, path in if type(paths) == "table" then paths else { paths } do all[path] = d.value end
        table.insert(out, { [d.slider.how] = all })
    end
    return out
end
-- { points, class, lap, top, sprint, stop, side, kw, nm, kg }. `with`: als wäre dieses Teil eingebaut
function S.rate(make, with)
    local c = own(make, true)
    local p = with and find(S.parts, with, "part")
    local before = p and c.fitted[p.slot]
    if p then c.fitted[p.slot] = p.name end
    local ok, r = pcall(function() return world:rate_car(make, S.build(make)) end)
    if p then c.fitted[p.slot] = before end
    if not ok then error(`{rules.file}.toml: {if p then `part '{with}': ` else ""}{r}`, 0) end
    r.class = S.class(r.points)
    return r
end
function S.class(points)
    for _, c in S.classes do
        if points <= c.points then return c.name end
    end
    return S.classes[#S.classes].name
end
-- So viele Punkte darf ein Auto in dieser Klasse höchstens haben
function S.limit(class)
    ready()
    return find(S.classes, class, "class").points
end

-- Ein Gegner, der in diese Klasse passt: Teile, bis er knapp darunter liegt. `taste` 0 bis 1 mischt, welche
function S.rival(make, limit, taste)
    if type(limit) == "string" then limit = S.limit(limit) end
    if not alone[make] then
        alone[make] = {}
        local base = world:rate_car(make).points
        for i, p in S.parts do
            local gain = if fits(p, make) then world:rate_car(make, change(p)).points - base else 0
            if gain > 0 then table.insert(alone[make], { part = p, gain = gain, nr = i }) end
        end
    end
    local all = {}
    for k, a in alone[make] do
        -- Fester Zufall aus `taste`: Dieselbe Zahl gibt immer dasselbe Auto
        local luck = if taste then math.sin((taste * 97 + k) * 12.9898) * 0.6 + 1 else 1
        table.insert(all, { part = a.part, want = a.gain * luck, nr = a.nr })
    end
    table.sort(all, function(a, b) return a.want > b.want or (a.want == b.want and a.nr < b.nr) end)
    local taken, points = {}, world:rate_car(make).points
    local function changes()
        local out = {}
        for _, p in S.parts do
            if taken[p.slot] == p then table.insert(out, change(p)) end
        end
        return out
    end
    for _, a in all do
        if taken[a.part.slot] then continue end
        taken[a.part.slot] = a.part
        local now = world:rate_car(make, changes()).points
        if now > limit then taken[a.part.slot] = nil else points = now end
    end
    return changes(), points
end

-- Alles an einem Auto anbringen: in der Physik und, wenn ein Teil ein Modell hat, sichtbar
function S.apply(car)
    local make, e = car.make, car.entity
    car:rebuild(S.build(make))
    for _, t in hung[e] or {} do
        if t.alive then t:remove() end
    end
    hung[e] = {}
    local c = own(make)
    for _, p in S.parts do
        if c.fitted[p.slot] ~= p.name or not fits(p, make) then continue end
        if p.model then
            local t = world:spawn({ model = p.model, name = `{e.name} {p.name}`, pos = e.pos })
            local at, rot = p.at or { 0, 0, 0 }, p.rot or { 0, 0, 0 }
            t:attach(e, nil, v3(at[1], at[2], at[3]), v3(rot[1], rot[2], rot[3]))
            table.insert(hung[e], t)
        end
    end
end
function S.menu(car, o) return require("skald/race/workshop_menu")(S, car, o) end
return S
