-- Fahrzeuge im Gefecht lesen: `rides/<name>.toml` mit allen Vorgaben, geprüft.
local fill = require("skald/arms/desc").fill
local D = { sheets = {}, dir = "rides" }

local HEAD = {
    title = "", note = "", hp = 600, takes = 1, blasts = 3, crash = 6, cover = 0.5, smoke = 0.4, back = 25,
    reach = 1.2, view = { 5.4, 0, 1.1 }, engine = { 0, 0.8, -1.4 },
}
local BLAST = { radius = 6, damage = 110, edge = 0.2, push = 8, own = 1, power = -1 }
local RAM = { from = 4, damage = 14 }
local SEAT = {
    at = { 0, 0.45, 0 }, yaw = 0, legs = { 0.55, 0.3 }, out = { -1.6, 0, 0 }, eye = { 0, 0.72, 0 }, drives = false,
    shoots = true,
}

-- Eine Tabelle zu einem Fahrzeug machen. `bad(text)` sammelt Fehler
function D.make(name, raw, bad)
    local at, head = `{D.dir}/{name}.toml`, {}
    for k, v in raw do
        if k ~= "blast" and k ~= "ram" and k ~= "seat" then head[k] = v end
    end
    local d = fill(head, HEAD, at, bad)
    d.name = name
    if d.title == "" then d.title = name end
    d.blast = fill(raw.blast or {}, BLAST, `{at}: blast`, bad)
    d.ram = fill(raw.ram or {}, RAM, `{at}: ram`, bad)
    d.seat = {}
    local drives = false
    for i, x in raw.seat or {} do
        local s = fill(x, SEAT, `{at}: seat {i}`, bad)
        for k, n in { at = 3, out = 3, eye = 3, legs = 2 } do
            if #s[k] ~= n then
                bad(`{at}: seat {i}: {k} needs {n} numbers`)
                s[k] = table.clone(SEAT[k])
            end
        end
        drives = drives or s.drives
        d.seat[i] = s
    end
    for k, n in { view = 3, engine = 3 } do
        if #d[k] ~= n then
            bad(`{at}: {k} needs {n} numbers`)
            d[k] = table.clone(HEAD[k])
        end
    end
    if not drives then bad(`{at}: nobody can drive. Add a [[seat]] with drives = true`) end
    if #d.seat > 15 then bad(`{at}: 15 seats are the most`) end
    return d
end
function D.load(name)
    if D.sheets[name] then return D.sheets[name] end
    local wrong = {}
    local d = D.make(name, data(`{D.dir}/{name}`), function(t) table.insert(wrong, t) end)
    if #wrong > 0 then error(table.concat(wrong, "\n"), 0) end
    D.sheets[name] = d
    return d
end
function D.check()
    local wrong = {}
    for _, n in folder(D.dir) do
        local ok, e = pcall(function()
            D.make(n, data(`{D.dir}/{n}`), function(t) table.insert(wrong, t) end)
        end)
        if not ok then table.insert(wrong, tostring(e)) end
    end
    return wrong
end

return D
