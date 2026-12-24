-- Fahrhilfen, die ein Mensch sich aussucht: Bremse, Antrieb, Lenkung, Schaltung, Ideallinie, Schaden. Sie bleiben
-- gespeichert und gelten für jedes Auto, das `aids.apply` bekommt.
--   local aids = require("skald/drive").aids
--   aids.apply(player.car)
--   aids.menu({ car = player.car })
local A = {}
-- Jede Hilfe: was der Mensch wählen kann, der erste Wert ist der leichteste
A.list = {
    { name = "abs", title = "Brakes", values = { { 1, "Anti-lock" }, { 0, "Off" } } },
    { name = "traction", title = "Traction control", values = { { 1, "Full" }, { 0.5, "Some" }, { 0, "Off" } } },
    { name = "stability", title = "Stability control", values = { { 1, "Full" }, { 0.4, "Some" }, { 0, "Off" } } },
    { name = "steer_help", title = "Steering", values = { { 1, "Assisted" }, { 0.5, "Normal" }, { 0, "Direct" } } },
    { name = "auto", title = "Gears", values = { { true, "Automatic" }, { false, "By hand" } } },
    { name = "guide", title = "Ideal line", values = {
        { "full", "Always" }, { "brake", "Where to brake" }, { "off", "Off" },
    } },
    { name = "frail", title = "Damage", values = {
        { 0, "Only to be seen" }, { 0.5, "Can be felt" }, { 1, "Like the real thing" },
    } },
}
A.levels = {
    { name = "easy", title = "Easy", abs = 1, traction = 1, stability = 1, steer_help = 1, auto = true,
        guide = "full", frail = 0 },
    { name = "normal", title = "Normal", abs = 1, traction = 0.5, stability = 0.4, steer_help = 0.5, auto = true,
        guide = "brake", frail = 0.5 },
    { name = "expert", title = "Expert", abs = 0, traction = 0, stability = 0, steer_help = 0, auto = false,
        guide = "off", frail = 1 },
}
local KEY = "aids"
local now = nil

local function level(name)
    for _, l in A.levels do
        if l.name == name then return l end
    end
    error(`aids: there is no level '{name}', use easy, normal or expert`, 3)
end
local function read()
    if not now then now = store[KEY] or table.clone(level("normal")) end
    return now
end
-- Womit jemand beginnt, der noch nichts gewählt hat. `o` ändert einzelne Hilfen: default("normal", { traction = 1 })
function A.default(name, o)
    if store[KEY] then return end
    now = table.clone(level(name))
    for k, v in o or {} do
        if now[k] == nil or k == "title" then error(`aids: there is no help called '{k}'`, 2) end
        now[k], now.name = v, nil
    end
end
function A.get(name) return read()[name] end
function A.set(name, value)
    for _, a in A.list do
        if a.name == name then
            read()[name] = value
            now.name = nil
            store[KEY] = now
            return
        end
    end
    error(`aids: there is no help called '{name}'`, 2)
end
-- Alles auf einmal: "easy", "normal" oder "expert"
function A.use(name)
    now = table.clone(level(name))
    store[KEY] = now
end
-- `pane`: in welchem Bild eines geteilten Bildschirms die Ideallinie zu sehen ist
function A.apply(car, pane)
    local a = read()
    car.abs, car.traction, car.stability, car.steer_help = a.abs, a.traction, a.stability, a.steer_help
    car.auto, car.frail = a.auto, a.frail
    if world:track() then car:guide(a.guide, pane or 1) end
end

local function shown(a)
    for _, v in a.values do
        if v[1] == A.get(a.name) then return v[2] end
    end
    return tostring(A.get(a.name))
end
-- Zum Auswählen. o: { car = gleich anwenden, pane, back = f }
function A.menu(o)
    o = o or {}
    local menu = require("skald/menu")
    local function use()
        if o.car then A.apply(o.car, o.pane) end
    end
    local rows, main = {}, nil
    local function fill()
        table.clear(rows)
        for _, l in A.levels do
            table.insert(rows, { value = l.name, label = l.title .. (if A.get("name") == l.name then "   ●" else "") })
        end
        for i, a in A.list do table.insert(rows, { value = i, label = `{a.title}   {shown(a)}` }) end
    end
    local function one(a)
        local values = {}
        for i, v in a.values do table.insert(values, { value = i, label = v[2] }) end
        menu.pick({ title = a.title, values = values, pick = function(i)
            A.set(a.name, a.values[i][1])
            use()
            fill()
        end })
    end
    function main(at)
        fill()
        menu.pick({
            title = "Driving aids", values = rows, value = at, back = o.back,
            pick = function(v)
                main(v)
                if type(v) == "number" then return one(A.list[v]) end
                A.use(v)
                use()
                fill()
            end,
        })
    end
    main()
end
return A
