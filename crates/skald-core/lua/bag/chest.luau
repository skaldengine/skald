-- Eine Truhe: links ihr Inhalt, rechts die eigene Tasche. Bestätigen legt alles davon hinüber, menu_more
-- fragt, wie viele.
local U = require("skald/ui")
local P = require("skald/ui/pieces")
local goods = require("skald/bag/pieces")
local bag = require("skald/bag")
local act = require("skald/act")
local logic = require("skald/logic")
local C = U.color
local X = {}
local HIGH = 470

local function side(box, title, pack, there)
    local list = pack:list()
    local out = {}
    for _, e in list do
        if there or not e.worn then table.insert(out, e) end
    end
    local sign = if there then -1 else 1
    local shelf = P.shelf(out, 4, 5, function(e)
        return {
            id = (if there then "box_" else "mine_") .. e.id,
            item = (if there then "-" else "+") .. e.id,
            on = function() act.ask("move", box, e.id, sign * e.count) end,
            more = function()
                P.amount(e.name, e.count, function(n) act.ask("move", box, e.id, sign * n) end, nil, 1)
            end,
            -- Alles heraus
            other = if there
                then function()
                    for _, x in out do
                        act.ask("move", box, x.id, -x.count)
                    end
                end
                else nil,
        }
    end)
    return U.column({ gap = 14, U.text(title, "caption", { color = C.dim }), shelf })
end
local function about()
    local at = P.chosen("chest")
    local id = at and string.sub(at, 2)
    if not id or not _story("item", id) then return P.detail({}, "grow", HIGH) end
    return P.detail(goods.about(id, bag.mine), "grow", HIGH)
end
function X.title(id)
    local d = bag.rules.box[id]
    return tr("box." .. id .. ".title", nil, if d and d.title ~= "" then d.title else "Chest")
end
-- Geht sie auf? Sonst der Satz, warum nicht
function X.shut(id)
    local d = bag.rules.box[id]
    if not d or not d.when or logic.check(d.when, "bag.toml, box '" .. id .. "'") then return nil end
    return tr("box." .. id .. ".shut", nil, if d.shut ~= "" then d.shut else "Locked")
end
function X.open(id)
    local shut = X.shut(id)
    if shut then
        emit("refused", { act = "box", why = "", text = shut })
        act.closed()
        return false
    end
    local there = bag.of(id)
    P.forget("chest")
    local ok = tr("ui.move", nil, "Move")
    U.show("chest", function()
        return P.page({
            title = X.title(id),
            foot = P.refusal() or goods.load(bag.mine),
            hints = {
                { "menu_ok", ok },
                { "menu_more", tr("ui.amount", nil, "Amount") },
                { "menu_reset", tr("ui.take_all", nil, "Take all") },
                { "menu_back", tr("ui.close", nil, "Close") },
            },
            U.row({
                w = "grow",
                gap = 30,
                side(id, tr("ui.inside", nil, "Inside"), there, true),
                side(id, tr("ui.page_bag", nil, "Belongings"), bag.mine, false),
                about(),
            }),
        })
    end, { modal = true, pause = act.send == nil, dim = 0.45, order = 20, rise = 18, closed = act.closed })
    emit("box", { id = id })
    return true
end
function X.close() U.hide("chest") end

return X
