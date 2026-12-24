-- Schnellauswahl: Taste halten, ein Ring mit acht Fächern erscheint, die Zeit läuft langsam, loslassen benutzt oder
-- legt an, worauf der Stock oder die Maus zeigt. Belegt wird in der Tasche mit menu_reset, sonst von selbst.
-- Das Spiel meldet eine Taste an ([[action]] name = "quick" in input.toml) und ruft quick.start("quick").
local bag = require("skald/bag")
local act = require("skald/act")
local U = require("skald/ui")
local P = require("skald/ui/pieces")
local M = require("skald/motion")
local C = U.color
-- slow: Tempo der Zeit, solange er offen ist. slots: Zahl der Fächer
local W = { slots = 8, slow = 0.15, radius = 210, open = false }
local set = store._quick or {}
local action, at, turn, was, shut = nil, nil, v3(), 1, false
local slowed = nil

local function usable(id)
    if not _story("item", id) then return false end
    local d = bag.item(id)
    return d.use ~= nil or d.slot ~= nil
end
-- Was in den Fächern liegt: das Gewählte, die leeren füllt, was man bei sich hat
function W.list()
    local out, used = {}, {}
    for i = 1, W.slots do
        local id = set[tostring(i)]
        if id and usable(id) then
            out[i] = id
            used[id] = true
        end
    end
    for _, e in bag.mine:list() do
        if used[e.id] or not usable(e.id) then continue end
        for i = 1, W.slots do
            if not out[i] then
                out[i] = e.id
                break
            end
        end
    end
    return out
end
function W.put(i, id)
    for k, v in set do
        if v == id then set[k] = nil end
    end
    set[tostring(i)] = id
    store._quick = set
end
-- In der Tasche: das nächste freie Fach, noch einmal nimmt es wieder heraus
bag.quick = function(id)
    if not usable(id) then return end
    for k, v in set do
        if v == id then
            set[k] = nil
            store._quick = set
            return
        end
    end
    for i = 1, W.slots do
        if not set[tostring(i)] then return W.put(i, id) end
    end
    W.put(W.slots, id)
end
function W.has(id)
    for _, v in set do
        if v == id then return true end
    end
    return false
end

local function show()
    W.open, at, turn = true, nil, v3()
    -- Mit anderen zusammen läuft die Zeit weiter
    if act.send == nil and not slowed then
        was = time.scale
        slowed = was * W.slow
        time.scale = slowed
    end
end
local function hide(go)
    W.open, shut = false, true
    local id = go and at and W.list()[at]
    if id and bag.mine:has(id) then
        act.ask("use", id)
        emit("quick", { id = id })
    end
end
function W.start(name)
    action = name or "quick"
    if not pcall(input.down, input, action) then
        error(`skald/quick needs an action '{action}': add [[action]] name = "{action}" to input.toml`, 2)
    end
end
on_tick(function()
    if not action then return end
    -- Hält inzwischen eine Seite das Spiel an, geht es erst danach wieder in vollem Tempo weiter
    if slowed and not W.open and math.abs(time.scale - slowed) < 1e-4 then
        time.scale, slowed = was, nil
    end
    if not W.open then
        local down = input:down(action)
        -- Abgebrochen: erst loslassen, dann wieder
        shut = shut and down
        if down and not shut and not U.busy() and #bag.mine:list() > 0 then show() end
        return
    end
    -- Grad je Bild, von Maus und rechtem Stock gleich: Ihr Weg zählt wie ein Stock, der stehen bleibt
    turn += v3(input.look_x, input.look_y, 0) * 0.05
    local far = vector.magnitude(turn)
    if far > 1 then turn /= far end
    -- Der linke Stock und die Lauftasten zeigen selbst
    local s = v3(input.x, -input.y, 0)
    if vector.magnitude(s) > 0.5 then turn = vector.normalize(s) end
    if vector.magnitude(turn) > 0.35 then
        local a = math.deg(math.atan2(turn.x, -turn.y)) % 360
        at = math.floor(a / 360 * W.slots + 0.5) % W.slots + 1
    end
    local held, back = input:down(action), input:pressed("menu_back")
    input:seize()
    if not held or back or U.busy() then hide(not held) end
end, -60)
on_draw(function()
    local a = M.spring("quick", if W.open then 1 else 0, 16, 0)
    if a < 0.01 then return end
    local cx, cy, r = ui.width / 2, 540, W.radius * (0.86 + 0.14 * a)
    ui:push({ alpha = a })
    ui:rect(0, 0, ui.width, 1080, { 0, 0, 0, 0.35 })
    local list = W.list()
    for i = 1, W.slots do
        local id = list[i]
        local k = M.spring("quick." .. i, if at == i then 1 else 0, 18)
        local t = math.rad((i - 1) / W.slots * 360)
        local x, y = cx + math.sin(t) * r, cy - math.cos(t) * r
        local s = 44 + 8 * k
        ui:box(x - s, y - s, s * 2, s * 2, {
            fill = M.mix({ 0.02, 0.022, 0.028, 0.78 }, { C.accent[1], C.accent[2], C.accent[3], 0.3 }, k),
            line = M.mix({ 1, 1, 1, 0.14 }, C.accent, k),
            edge = 1.5,
            radius = s,
        })
        if not id then continue end
        local d, n = bag.item(id), bag.mine:count(id)
        local tone = if n == 0 then C.faint else P.rare(d.rare) or C.text
        if d.picture then
            ui:image(d.picture, x - s * 0.7, y - s * 0.7, s * 1.4, s * 1.4, { radius = s * 0.7 })
        else
            ui:icon(d.icon, x - s * 0.5, y - s * 0.5, s, tone)
        end
        if n > 1 then ui:label(x, y + s * 0.5, P.count(n), { style = "small", size = 14, align = 0.5, shadow = 1 }) end
        if bag.mine.worn[d.slot or ""] == id then ui:ring(x, y, s - 5, 2, 1, C.accent) end
    end
    local id = at and list[at]
    if id then
        ui:label(cx, cy - 22, bag.name(id), { style = "heading", size = 22, align = 0.5, shadow = 1, max = r * 1.3 })
        local d = bag.item(id)
        local does = if d.slot then tr("ui.put_on", nil, "Put on") else tr("ui.use", nil, "Use")
        ui:label(cx, cy + 14, does, { style = "small", size = 16, align = 0.5, color = C.dim })
    end
    ui:pop()
end, 35)

return W
