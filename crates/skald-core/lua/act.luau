-- Was ein Spieler mit Taschen, Rezepten und Händlern tut, geht durch diese eine Tür: act.ask("buy", "mara", "rope", 2).
-- Allein geschieht es sofort. Im Netz bittet ein Mitspieler damit den Server, siehe skald/goods.
-- Zurück kommen ja oder nein und ein Wort, warum nicht; act.why(wort) ist der Satz dazu.
local A = { send = nil }
require("skald/whose").shared = function() return A.send ~= nil end

local function bag() return require("skald/bag") end
local acts = {
    use = function(id) return bag().use(id) end,
    wear = function(id) return bag().wear(id) end,
    drop = function(id, _, n) return bag().drop(id, n) end,
    -- In eine Truhe hinein, mit n < 0 heraus
    move = function(box, id, n)
        local B = bag()
        local mine, there = B.now(), B.of(box)
        local moved, why
        if n > 0 then moved, why = mine:move(there, id, n) else moved, why = there:move(mine, id, -n) end
        return moved > 0, why
    end,
    craft = function(id, _, n) return require("skald/craft").make(id, n) end,
    buy = function(shop, id, n) return require("skald/shop").buy(shop, id, n) end,
    sell = function(shop, id, n) return require("skald/shop").sell(shop, id, n) end,
    learn = function(id) return require("skald/skills").learn(id) end,
}
-- Eigene Handlungen, die auch im Netz gehen: f(text, text, zahl)
function A.add(name, f) acts[name] = f end
function A.run(name, a, b, n)
    local f = acts[name] or error(`skald/act knows no '{name}'`, 2)
    return f(a, b, n)
end
function A.ask(name, a, b, n)
    if A.send then
        A.send(name, a or "", b or "", n or 0)
        return true
    end
    local ok, why = A.run(name, a, b, n)
    if ok == false then emit("refused", { act = name, why = why or "", text = A.why(why) }) end
    return ok, why
end

local PAGES = {
    box = function() return require("skald/bag/chest") end,
    shop = function() return require("skald/shop/page") end,
    craft = function() return require("skald/craft/page") end,
}
-- Etwas öffnet sich vor dieser Figur: "box", "shop" oder "craft". Ein leerer Name schließt es wieder
function A.page(kind, id)
    if kind == "" then
        for _, page in PAGES do
            page().close()
        end
        return
    end
    local page = PAGES[kind] or error(`skald/act cannot open a '{kind}'`, 2)
    page().open(id)
end
function A.open(kind, id, _e, _pos) A.page(kind, id) end
-- Die Seite ist zu
function A.closed()
    if A.send then A.send("close", "", "", 0) end
end

local WHY = {
    stack = function() return tr("ui.why_stack", nil, "You cannot carry more of these") end,
    places = function() return tr("ui.why_places", nil, "There is no room left") end,
    weight = function() return tr("ui.why_weight", nil, "Too heavy") end,
    key = function() return tr("ui.why_key", nil, "You should keep this") end,
    money = function() return tr("ui.why_money", nil, "Not enough money") end,
    purse = function() return tr("ui.why_purse", nil, "The merchant cannot pay that much") end,
    gone = function() return tr("ui.why_gone", nil, "Sold out") end,
    kind = function() return tr("ui.why_kind", nil, "The merchant does not want this") end,
    needs = function() return tr("ui.why_needs", nil, "Something is missing") end,
    tools = function() return tr("ui.why_tools", nil, "The right tool is missing") end,
    at = function() return tr("ui.why_at", nil, "This needs a different workplace") end,
    far = function() return tr("ui.why_far", nil, "Too far away") end,
    points = function() return tr("ui.locked_points", nil, "Not enough points") end,
    skill = function() return tr("ui.locked_needs", nil, "Needs another skill first") end,
    level = function() return tr("ui.locked_level", nil, "Your level is too low") end,
    full = function() return tr("ui.locked_full", nil, "Mastered") end,
}
function A.why(word)
    local f = WHY[word]
    return if f then f() else word or ""
end

return A
