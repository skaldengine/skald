-- Taschen, Fähigkeiten, Stufen, Rezepte und Händler im Netz. Ein Spiel ruft goods.start() und schreibt in net.toml
-- `with = ["goods"]`. Der Server führt jeden Mitspieler unter einem Namen (skald/whose), prüft, worum er bittet, und
-- schickt ihm seinen Stand. Wer allein spielt oder Gastgeber ist, merkt davon nichts. Siehe docs/en/inventory.md.
local net = require("skald/net")
local wire = require("skald/match/wire")
local whose = require("skald/whose")
local act = require("skald/act")
local bag = require("skald/bag")
local G = { reach = 6 }
-- Nummer des Spielers → { p, key, sent, open = { kind, id, pos } }
local seats = {}
local started, dirty, clock = false, true, 0

local function seat(p)
    local s = seats[p.id]
    if s then return s end
    local key = if p == net.me then "" else "p:" .. p.name
    for _, other in seats do
        if other.key == key then key ..= "#" .. p.id end
    end
    s = { p = p, key = key }
    seats[p.id] = s
    return s
end
-- Unter welchem Namen dieser Spieler geführt wird: whose.as(goods.key(p), bag.give, "wood", 3)
function G.key(p) return seat(p).key end

local function skills() return #_story("skill") > 0 and require("skald/skills") end
local function state(s)
    local p = bag.of(s.key)
    local out = { bag = { items = p.items, worn = p.worn } }
    local K, C = skills(), #_story("recipe") > 0 and require("skald/craft")
    if K then out.skills = K.state(false, s.key) end
    if C then out.recipes = C.state(false, s.key) end
    out.level = require("skald/level").state(false, s.key)
    if G.status and s.p.figure and s.p.figure.alive then out.status = G.status.pack(s.p.figure) end
    local o = s.open
    if o and o.kind == "box" then out.box = { id = o.id, items = bag.of(o.id).items } end
    if o and o.kind == "shop" then out.shop = { id = o.id, state = require("skald/shop").now(o.id) } end
    return wire.pack(out)
end
local PART = 3900
local function tell(s)
    local text = state(s)
    if text == s.sent then return end
    s.sent = text
    local parts = math.ceil(#text / PART)
    for i = 1, parts do
        net.send_to(s.p, "goods_state", i, parts, string.sub(text, (i - 1) * PART + 1, i * PART))
    end
end

-- Server: worum jemand bittet ---------------------------------------------------
local NEEDS = { move = "box", buy = "shop", sell = "shop" }
local function near(s)
    local o, e = s.open, s.p.figure
    return o and e and e.alive and (not o.pos or vector.magnitude(e.pos - o.pos) < G.reach)
end
local function asked(p, name, a, b, n)
    local s = seat(p)
    if name == "close" then
        s.open = nil
        return
    end
    local want, ok, why = NEEDS[name], false, "far"
    local at = s.open and s.open.kind == "craft" and near(s) and s.open.id or nil
    if not want or s.open and s.open.kind == want and s.open.id == a and near(s) then
        if name == "craft" then require("skald/craft").at[s.key] = at end
        -- Eine Bitte darf falsch sein, den Server hält sie nicht an
        local fine
        fine, ok, why = pcall(whose.as, s.key, act.run, name, a, b, n)
        if not fine then ok, why = false, "" end
    end
    dirty = true
    if ok == false then net.send_to(p, "goods_no", name, why or "") end
end

-- Mitspieler: was der Server schickt ---------------------------------------------
local got = {}
local function take(text)
    local s = wire.unpack(text)
    bag.mine:set(s.bag.items, s.bag.worn)
    local K, V = skills(), require("skald/level")
    if K and s.skills then
        local had = K.points()
        K.set("", s.skills)
        local now = K.points()
        if now ~= had then emit("skill_points", { points = now, change = now - had, whose = "" }) end
    end
    if s.recipes then require("skald/craft").set("", s.recipes) end
    if s.level then V.take(s.level) end
    if s.status then require("skald/status").take(s.status) end
    if s.box then bag.of(s.box.id):set(s.box.items, {}) end
    if s.shop then require("skald/shop").set(s.shop.id, s.shop.state) end
end

-- Eine Truhe, ein Händler, eine Werkstatt öffnet sich für den, dem diese Figur gehört
local function open(kind, id, e, pos)
    if not net.server then return end
    local p = net.player(e)
    if not p then return end
    local s = seat(p)
    s.open, dirty = { kind = kind, id = id, pos = pos }, true
    if s.key == "" then
        act.page(kind, id)
        return
    end
    tell(s)
    net.send_to(p, "goods_open", kind, id)
end

function G.start()
    if started then return end
    started = true
    act.open = open
    -- Was einem Mitspieler geschieht, weiß der Server unter seinem Namen
    function whose.of(e)
        local p = e and net.player(e)
        return if p then seat(p).key else ""
    end
    function whose.figure(key)
        for _, s in seats do
            if s.key == key then return s.p.figure end
        end
        return if key == "" and net.me then net.me.figure else nil
    end
    act.send = function(name, a, b, n)
        if net.server then
            -- Der Gastgeber schließt nur seine Seite
            if name == "close" then
                seat(net.me).open = nil
                return
            end
            local ok, why = act.run(name, a, b, n)
            if ok == false then emit("refused", { act = name, why = why or "", text = act.why(why) }) end
            return
        end
        net.send("goods_ask", name, a, b, n)
    end
    net.on("goods_ask", asked)
    net.on("goods_state", function(_, i, parts, text)
        if i == 1 then got = {} end
        got[i] = text
        if #got == parts then take(table.concat(got)) end
    end)
    net.on("goods_no", function(_, name, why)
        emit("refused", { act = name, why = why, text = act.why(why) })
    end)
    net.on("goods_open", function(_, kind, id) act.page(kind, id) end)
    net.on("join", function(p)
        seat(p)
        dirty = true
    end)
    net.on("leave", function(p) seats[p.id] = nil end)
    for _, name in { "item", "bag", "worn", "xp", "skill", "skill_points", "recipe", "traded", "buff" } do
        on(name, function(e)
            dirty = true
            if name == "buff" then G.status = require("skald/status") end
        end)
    end
    on_tick(function(_, real)
        clock += real
        if clock < 0.1 or not net.server or not net.online then return end
        clock = 0
        for _, s in seats do
            if s.open and not near(s) then
                s.open, dirty = nil, true
                if s.key ~= "" then net.send_to(s.p, "goods_open", "", "") end
            end
        end
        if not dirty then return end
        dirty = false
        for _, s in seats do
            if s.key == "" or s.p.bot then continue end
            -- Wer lädt oder die Leitung verlor, bekommt danach alles noch einmal
            if s.p.here then tell(s) else s.sent, dirty = nil, true end
        end
    end)
end

return G
