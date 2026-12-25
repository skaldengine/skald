local B = require("skald/bag")
local U = require("skald/ui")
local P = require("skald/ui/pieces")
local C = U.color
local M = {}

function M.about(id, pack)
    local d = B.item(id)
    local out = {}
    if d.picture then
        table.insert(out, U.image({ image = d.picture, h = 180 }))
    else
        table.insert(out, U.icon({ icon = d.icon, size = 64, color = P.rare(d.rare) or C.accent }))
    end
    table.insert(out, U.text(B.name(id), "heading", { w = "grow", color = P.rare(d.rare) }))
    local kind = tr("ui.kind_" .. d.kind, nil, d.kind)
    if d.slot then kind ..= "  ·  " .. tr("ui.slot_" .. d.slot, nil, d.slot) end
    table.insert(out, U.text(kind, "caption", { w = "grow" }))
    if B.text(id) ~= "" then table.insert(out, U.text(B.text(id), "body", { size = 18, w = "grow" })) end
    local worn = d.slot and pack and pack.worn[d.slot]
    local other = if worn and worn ~= id then B.item(worn).stats else {}
    local names = {}
    for n in d.stats do
        table.insert(names, n)
    end
    for n in other do
        if d.stats[n] == nil then table.insert(names, n) end
    end
    table.sort(names)
    for _, n in names do
        local v = d.stats[n] or 0
        local delta = if worn and worn ~= id then v - (other[n] or 0) else nil
        table.insert(out, P.value(tr("ui.stat_" .. n, nil, n), P.number(v), delta))
    end
    if d.weight > 0 then table.insert(out, P.value(tr("ui.weight", nil, "Weight"), P.number(d.weight))) end
    if d.value > 0 then table.insert(out, P.value(tr("ui.value", nil, "Value"), P.number(d.value))) end
    return out
end

function M.load(pack)
    local n = U.row({ gap = 14, align = "center" })
    local limit = pack:limit()
    if limit > 0 then
        local w = pack:weight()
        local color = if w > limit * 0.9 then C.bad else C.accent
        table.insert(n, U.icon({ icon = "weight", size = 20, color = C.dim }))
        table.insert(n, U.bar({ w = 180, h = 6, value = w / limit, color = color }))
        table.insert(n, U.text(`{P.number(w)} / {P.number(limit)}`, "small", { wrap = false }))
    end
    local money = B.rules.money
    if money then
        table.insert(n, U.icon({ icon = B.item(money).icon, size = 20, color = C.accent }))
        table.insert(n, U.text(P.count(pack:count(money)), "small", { wrap = false }))
    end
    return if #n > 0 then n else nil
end

return M
