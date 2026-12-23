-- Zwei bis vier Leute an einem Bildschirm, jeder mit einem eigenen Gerät.
--   local players = require("skald/players")
--   players.start({ most = 4, split = true, make = function(p)
--       return player.new(world:spawn({ … }), { input = p.input, cam = p.cam })
--   end })
local M = { list = {}, ready = false }
local SEATS = { "keys", "pad1", "pad2", "pad3", "pad4", "keys2" }
M.colors = { { 0.35, 0.72, 1, 1 }, { 1, 0.52, 0.36, 1 }, { 0.55, 0.9, 0.42, 1 }, { 0.98, 0.82, 0.32, 1 } }
local o, net = nil, nil
local OPTIONS = { most = 4, least = 1, split = false, join = "use", net = false, make = false, gone = false, gap = 4 }

-- Das Ding einer Person. In 2D heißt es who
local function figure(p) return p.player.e or p.player.who end
-- Bilder verteilen, nachdem jemand kam oder ging
local function share()
    local n = #M.list
    local layout = if o.split == true then "auto" else o.split
    if layout then cam:split(math.max(n, 1), { layout = layout, gap = o.gap }) end
    local all = {}
    for i, p in M.list do
        p.n = i
        if o.net then net.person(p.slot, { device = p.device, view = if o.split then i else 1 }) end
        if o.split then
            p.cam = cam:view(i)
            p.x, p.y, p.w, p.h = ui:view(i)
            if canvas.active then p.canvas = canvas:camera(i) end
            -- Wer selbst weiß, wie er in ein Bild kommt, etwa ein Auto von drive.seat
            if p.player and p.player.place then
                p.player:place(i, p.cam)
            elseif p.player and p.player.view then
                p.player.pane, p.player.cam = i, p.cam
                p.player.view:stop()
                p.player.view.cam = p.cam
                p.player.view:cut()
            end
        else
            p.cam = cam
            p.x, p.y, p.w, p.h = 0, 0, ui.width, 1080
            if canvas.active then p.canvas = canvas end
        end
        if p.player then table.insert(all, figure(p)) end
    end
    M.ready = n >= o.least
    if canvas.active then
        if not o.split and #all > 0 then canvas.follow = all end
        for _, p in M.list do
            if o.split and p.player then p.canvas.follow = figure(p) end
        end
        return
    end
    -- Ein gemeinsames Bild zeigt alle
    if o.split or n == 0 or not M.list[1].player or M.list[1].player.place then return end
    local first = M.list[1].player
    if first.view.owner ~= first then first.view.owner = first end
    first.view.target = if #all > 1 then all else all[1]
    for i = 2, n do
        local p = M.list[i].player
        if p and p.view ~= first.view then p:share(first) end
    end
end
local function taken(device)
    for _, p in M.list do
        if p.device == device then return true end
    end
    return false
end
-- Über das Netz macht der Server die Figuren. Sobald eine da ist oder eine neue kommt, ist `make` an der Reihe
local function dress()
    for _, p in M.list do
        p.who = net.person(p.slot)
        local e = p.who and p.who.figure
        if e == p.figure then continue end
        if p.player and p.player.remove then p.player:remove() end
        p.figure, p.player = e, nil
        if e then p.player = o.make(p) end
        share()
    end
end
local function free_slot()
    for n = 1, o.most do
        local free = true
        for _, p in M.list do
            if p.slot == n then free = false end
        end
        if free then return n end
    end
    return nil
end
-- Jemanden aufnehmen, zum Beispiel für einen Test oder ein eigenes Menü
function M.join(device, slot)
    if #M.list >= o.most or taken(device) then return nil end
    local p = { device = device, input = input:device(device), n = #M.list + 1, slot = slot or free_slot() }
    if o.net then
        local ok, why = pcall(net.person, p.slot, { device = device })
        if not ok then
            print(why)
            return nil
        end
    end
    for _, c in M.colors do
        local free = true
        for _, q in M.list do
            if q.color == c then free = false end
        end
        if free then
            p.color = c
            break
        end
    end
    p.color = p.color or M.colors[1]
    table.insert(M.list, p)
    share()
    if o.net then
        dress()
    else
        p.player = o.make(p)
        share()
    end
    emit("joined", p)
    return p
end
-- Wer diese Taste gerade gedrückt hat: `local p = players.pressed("pause")`, dann `menu.pause({ by = p })`
function M.pressed(action)
    for _, p in M.list do
        if p.input:pressed(action) then return p end
    end
    return nil
end
function M.leave(p)
    local i = table.find(M.list, p)
    if not i then return end
    if o.net then
        if p.slot == 1 then error("players.leave: the first player leaves with net.leave()", 2) end
        net.person_leaves(p.slot)
    end
    table.remove(M.list, i)
    if p.player and p.player.remove then p.player:remove() end
    if o.gone then o.gone(p) elseif p.player and not o.net then figure(p):remove() end
    share()
    emit("gone", p)
end
function M.start(opts)
    if o then error("players.start was already called in this scene", 2) end
    o = table.clone(OPTIONS)
    for k, v in opts do
        if OPTIONS[k] == nil then error(`players.start has no option '{k}', see building-blocks.md`, 2) end
        o[k] = v
    end
    if not o.make then error("players.start needs make = function(p) … end, which returns a player", 2) end
    if o.most < 1 or o.most > 4 then error("players.start: most is 1 to 4", 2) end
    input:apart(true)
    if o.net then
        net = require("skald/net")
        net.on("denied", function(n)
            for _, p in table.clone(M.list) do
                if p.slot == n then M.leave(p) end
            end
        end)
        on_tick(dress, -71)
        -- Wer in der vorigen Szene schon hier saß
        for n, h in net.hands() do
            if h.device then M.join(h.device, n) end
        end
    end
    on_tick(function()
        for _, d in SEATS do
            if #M.list >= o.most then return end
            if taken(d) then continue end
            local i = input:device(d)
            if i.connected and i:pressed(o.join) then
                M.join(d)
                i:consume(o.join)
            end
        end
    end, -70)
end

return M
