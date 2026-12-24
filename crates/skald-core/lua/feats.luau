-- Erfolge aus feats.toml. Was einmal geschafft ist, bleibt es in jedem Spiel: gemerkt im Profil, nicht im Spielstand.
-- feats.give("first_blood") oder eine Bedingung `when`, oder ein Stand: count = "facts.wolves", of = 10.
local logic = require("skald/logic")
local U = require("skald/ui")
local M = require("skald/motion")
local C = U.color
-- sound: Klang, wenn einer dazukommt
local F = { sound = nil, corner = "bottom right", margin = 48 }
local list, order = {}, {}
for _, id in _story("feat") do
    list[id] = _story("feat", id)
    table.insert(order, id)
end
table.sort(order, function(a, b)
    if list[a].order ~= list[b].order then return list[a].order < list[b].order end
    return a < b
end)
local done, best = _saves.kept("feats") or {}, _saves.kept("feats_best") or {}
local news = {}

local function need(id)
    return list[id] or error(`feats.toml has no '{id}'. Available: {table.concat(order, ", ")}`, 3)
end
function F.has(id)
    need(id)
    return done[id] == true
end
function F.name(id) return tr("feat." .. id .. ".name", nil, need(id).name) end
function F.give(id)
    if F.has(id) then return false end
    done[id] = true
    _saves.keep("feats", done)
    local d = list[id]
    table.insert(news, { id = id, t = 0 })
    if F.sound then audio:play(F.sound) end
    emit("feat", { id = id, name = F.name(id) })
    if d.run then logic.run(d.run, "feats.toml, '" .. id .. "'") end
    return true
end
-- Stand eines gezählten Erfolgs: der beste, den es je gab
function F.count(id)
    local d = need(id)
    if not d.of then return nil end
    return if done[id] then d.of else math.min(best[id] or 0, d.of)
end
-- { id, name, text, icon, done, secret, have, of }
function F.list()
    local out = {}
    for _, id in order do
        local d = list[id]
        local hidden = d.secret and not done[id]
        table.insert(out, {
            id = id, icon = if hidden then "lock" else d.icon or "trophy", done = done[id] == true,
            name = if hidden then "???" else F.name(id), secret = hidden,
            text = if hidden then tr("ui.feat_secret", nil, "Still a secret")
                else tr("feat." .. id .. ".text", nil, d.text),
            have = if hidden then nil else F.count(id), of = if hidden then nil else d.of,
        })
    end
    return out
end
function F.total()
    local n = 0
    for _, id in order do
        n += if done[id] then 1 else 0
    end
    return n, #order
end
-- Zum Ausprobieren: alle wieder offen
function F.forget()
    done, best = {}, {}
    _saves.keep("feats", nil)
    _saves.keep("feats_best", nil)
end
logic.add("feat", F.give)
logic.add("has_feat", F.has)

local turn = 0
on_tick(function()
    -- Reihum einer je Bild, das genügt und kostet auch bei hundert nichts
    if #order == 0 then return end
    turn = turn % #order + 1
    local id = order[turn]
    local d = list[id]
    if done[id] then return end
    local where = "feats.toml, '" .. id .. "'"
    if d.count then
        local v = tonumber(logic.value(d.count, where)) or 0
        if v > (best[id] or 0) then
            -- Nur ganze Schritte, sonst schriebe ein Weg in Metern in jedem Bild
            local step = math.floor(v) > math.floor(best[id] or 0)
            best[id] = v
            if step then _saves.keep("feats_best", best) end
        end
        if v >= (d.of or 1) and (not d.when or logic.check(d.when, where)) then F.give(id) end
    elseif d.when and logic.check(d.when, where) then
        F.give(id)
    end
end, 75)
on_draw(function()
    local n = news[1]
    if not n then return end
    n.t += M.dt
    if n.t > 5 then
        table.remove(news, 1)
        return
    end
    local k = smooth(math.min(n.t / 0.45, (5 - n.t) / 0.5, 1))
    local d = list[n.id]
    local box = U.panel({
        w = 420,
        pad = { 16, 20 },
        U.row({
            w = "grow",
            gap = 18,
            align = "center",
            U.icon({ icon = d.icon or "trophy", size = 44, color = C.accent }),
            U.column({
                w = "grow",
                gap = 4,
                U.text(tr("ui.feat_new", nil, "Achievement"), "caption", { color = C.accent }),
                U.text(F.name(n.id), "small", { w = "grow", size = 20, color = C.text }),
            }),
        }),
    })
    box.alpha, box.dy = k, (1 - k) * 30
    U.draw(box, { anchor = F.corner, margin = F.margin, layer = "feat" })
end, 55)

return F
