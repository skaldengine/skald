local arms = require("skald/arms")
local E = {}

function E.text(s) return table.concat(s.arms.list, ",") end
function E.put(s, i, name, mag, stock)
    local a, w = s.arms, arms.load(name)
    i = i or #a.list + 1
    a.list[i], a.mags[i], a.stock[i] = name, mag or w.magazine, stock or 0
    if a.at == i then a.equip, a.reload, a.left, a.aim = w.equip, 0, 0, 0 end
    return i
end
function E.wear(s, text)
    local a = s.arms
    if text == "" or text == a.wears then return false end
    a.wears = text
    if text == E.text(s) then return false end
    local held = a.list[a.at]
    local list, mags, stock = {}, {}, {}
    for name in string.gmatch(text, "[^,]+") do
        if not pcall(arms.load, name) then continue end
        local was = table.find(a.list, name)
        table.insert(list, name)
        table.insert(mags, if was then a.mags[was] else arms.load(name).magazine)
        table.insert(stock, if was then a.stock[was] else 0)
    end
    a.list, a.mags, a.stock = list, mags, stock
    local at = held and table.find(list, held)
    if not at then
        a.reload, a.left, a.aim = 0, 0, 0
        at = math.clamp(a.at, 1, math.max(#list, 1))
        a.equip = if list[at] then arms.load(list[at]).equip else 0
    end
    a.at = at
    return true
end

return E
