-- Die Tasche als Seite: links die Ausrüstung, in der Mitte alle Dinge, rechts das gewählte. Im Tagebuch und mit
-- require("skald/bag/page").open() auch allein.
local U = require("skald/ui")
local P = require("skald/ui/pieces")
local goods = require("skald/bag/pieces")
local bag = require("skald/bag")
local act = require("skald/act")
local C = U.color
local G = { filter = "all" }
local HIGH = 600

-- Ausrüstung: ein Fach je Platz, daneben Platz und Name
local function worn()
    local rows = { w = 250, h = HIGH, gap = 8 }
    for _, slot in bag.slots() do
        local id = bag.mine.worn[slot]
        local d = id and bag.item(id)
        local entry = d and { id = id, icon = d.icon, picture = d.picture, rare = d.rare }
        table.insert(rows, U.row({
            w = "grow",
            gap = 14,
            align = "center",
            P.tile(entry, {
                id = "worn_" .. slot,
                size = 68,
                item = id,
                on = function() act.ask("wear", id) end,
            }),
            U.column({
                w = "grow",
                U.text(tr("ui.slot_" .. slot, nil, slot), "caption", { w = "grow" }),
                U.text(if d then bag.name(id) else "–", "small", { w = "grow", color = if d then C.text else C.dim }),
            }),
        }))
    end
    return U.scroll(rows)
end
local function kinds()
    local list, seen = { { "all", tr("ui.kind_all", nil, "All") } }, {}
    for _, e in bag.mine:list() do
        if not seen[e.kind] then
            seen[e.kind] = true
            table.insert(list, { e.kind, tr("ui.kind_" .. e.kind, nil, e.kind) })
        end
    end
    if G.filter ~= "all" and not seen[G.filter] then G.filter = "all" end
    return if #list > 2 then P.choice(list, G.filter, function(k) G.filter = k end, "kind") else nil
end
local function drop(id)
    P.amount(bag.name(id), bag.mine:count(id), function(n) act.ask("drop", id, nil, n) end, nil, 1)
end
-- Der Inhalt ohne Rahmen. `page`: Name der Ebene, in der er steht
function G.body(page)
    local filters = kinds()
    local list = bag.mine:list(if G.filter ~= "all" then G.filter else nil)
    local at = P.chosen(page)
    if not at or bag.mine:count(at) == 0 then at = list[1] and list[1].id end
    for _, e in list do
        e.new = bag.fresh[e.id]
    end
    if at then bag.fresh[at] = nil end
    local slots = #bag.slots() > 0
    local quick = bag.quick
    local shelf = P.shelf(list, if slots then 6 else 8, if filters then 5 else 6, function(e)
        local d = bag.item(e.id)
        return {
            id = "item_" .. e.id,
            on = function() if d.slot or d.use then act.ask("use", e.id) end end,
            more = if bag.droppable and not d.key then function() drop(e.id) end else nil,
            other = if quick then function() quick(e.id) end else nil,
        }
    end)
    local middle = U.column({ gap = 12, h = HIGH })
    if filters then table.insert(middle, filters) end
    table.insert(middle, shelf)
    local rows
    if at then
        rows = goods.about(at, bag.mine)
        local d = bag.item(at)
        local does = if not d.slot then nil
            elseif bag.mine.worn[d.slot] == at then tr("ui.take_off", nil, "Take off")
            else tr("ui.put_on", nil, "Put on")
        if d.use and not d.slot then does = tr("ui.use", nil, "Use") end
        if does then table.insert(rows, U.hint("menu_ok", does)) end
        if quick and (d.use or d.slot) then
            table.insert(rows, U.hint("menu_reset", tr("ui.to_quick", nil, "Quick selection")))
        end
        if bag.droppable and not d.key then
            table.insert(rows, U.hint("menu_more", tr("ui.drop", nil, "Drop")))
        end
    else
        rows = { U.text(tr("ui.empty_bag", nil, "You carry nothing"), "body", { color = C.dim, w = "grow" }) }
    end
    local n = U.row({ w = "grow", gap = 30 })
    if slots then table.insert(n, worn()) end
    table.insert(n, middle)
    table.insert(n, P.detail(rows, "grow", HIGH))
    return n
end
function G.foot() return P.refusal() or goods.load(bag.mine) end

function G.open()
    P.forget("bag")
    U.show("bag", function()
        return P.page({
            title = tr("ui.page_bag", nil, "Belongings"),
            foot = G.foot(),
            hints = { { "menu_back", tr("ui.close", nil, "Close") } },
            G.body("bag"),
        })
    end, { modal = true, pause = act.send == nil, dim = 0.45, order = 20, rise = 18 })
end
function G.close() U.hide("bag") end

return G
