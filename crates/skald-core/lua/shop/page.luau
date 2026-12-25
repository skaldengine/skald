-- Beim Händler: links seine Ware, rechts, was man ihm verkaufen kann. Bestätigen handelt, bei mehreren mit Frage.
local U = require("skald/ui")
local P = require("skald/ui/pieces")
local goods = require("skald/bag/pieces")
local bag = require("skald/bag")
local act = require("skald/act")
local shop = require("skald/shop")
local C = U.color
local X = {}
local HIGH = 450

local function price(n, money, bad)
    return U.row({
        gap = 7,
        align = "center",
        U.icon({ icon = bag.item(money).icon, size = 17, color = C.accent }),
        U.text(P.count(n), "small", { wrap = false, color = if bad then C.bad else C.text }),
    })
end
local function wares(id, money)
    local have = bag.mine:count(money)
    return P.shelf(shop.stock(id), 4, 4, function(e)
        if e.price > have then e.off = true end
        return {
            id = "ware_" .. e.id,
            item = "-" .. e.id,
            on = function()
                local most = math.min(e.count or 99, math.floor(have / math.max(e.price, 1)), (bag.mine:room(e.id)))
                P.amount(e.name, math.max(most, 1), function(n) act.ask("buy", id, e.id, n) end, function(n)
                    return tr("ui.price", nil, "Price") .. ` <gold>{e.price * n}</>`
                end, 1)
            end,
        }
    end)
end
local function mine(id, money)
    local out = {}
    for _, e in bag.mine:list() do
        if shop.pays(id, e.id) and not e.worn then table.insert(out, e) end
    end
    return P.shelf(out, 4, 4, function(e)
        local each = shop.pays(id, e.id)
        return {
            id = "mine_" .. e.id,
            item = "+" .. e.id,
            on = function()
                P.amount(e.name, e.count, function(n) act.ask("sell", id, e.id, n) end, function(n)
                    return tr("ui.gain", nil, "You get") .. ` <gold>{each * n}</>`
                end, 1)
            end,
        }
    end)
end
local function about(id, money)
    local at = P.chosen("shop")
    local item = at and string.sub(at, 2)
    if not item or not _story("item", item) then return P.detail({}, "grow", HIGH) end
    local rows = goods.about(item, bag.mine)
    local buys = string.sub(at, 1, 1) == "-"
    local n = if buys then shop.price(id, item) else shop.pays(id, item)
    if n then
        table.insert(rows, U.row({
            w = "grow",
            gap = 12,
            U.text(if buys then tr("ui.price", nil, "Price") else tr("ui.gain", nil, "You get"), "small", {
                w = "grow",
                color = C.dim,
            }),
            price(n, money, buys and n > bag.mine:count(money)),
        }))
        if buys then
            table.insert(rows, P.value(tr("ui.have", nil, "You have"), tostring(bag.mine:count(item))))
        end
    end
    return P.detail(rows, "grow", HIGH)
end
function X.open(id)
    local d, money = shop.desc(id), shop.money(id)
    P.forget("shop")
    U.show("shop", function()
        local note = U.row({ gap = 20, align = "center" })
        local purse = shop.now(id).purse
        if purse then
            table.insert(note, U.text(tr("ui.purse", nil, "Purse"), "caption", { wrap = false }))
            table.insert(note, price(purse, money))
        end
        local left = U.column({ gap = 12, U.text(tr("ui.for_sale", nil, "For sale"), "caption"), wares(id, money) })
        local row = U.row({ w = "grow", gap = 30, left })
        if d.buys > 0 then
            table.insert(row, U.column({
                gap = 12,
                U.text(tr("ui.you_sell", nil, "Your goods"), "caption"),
                mine(id, money),
            }))
        end
        table.insert(row, about(id, money))
        local body = U.column({ w = "grow", gap = 20 })
        local hello = tr("shop." .. id .. ".text", nil, d.text)
        if d.picture or hello ~= "" then
            local top = U.row({ w = "grow", gap = 24, align = "center" })
            if d.picture then table.insert(top, U.image({ image = d.picture, w = 84, h = 84, radius = 4 })) end
            table.insert(top, U.text(hello, "body", { w = "grow", size = 19, color = C.dim }))
            table.insert(body, top)
        end
        table.insert(body, row)
        return P.page({
            title = tr("shop." .. id .. ".title", nil, if d.title ~= "" then d.title else id),
            note = note,
            foot = P.refusal() or goods.load(bag.mine),
            hints = {
                { "menu_ok", tr("ui.trade", nil, "Trade") },
                { "menu_back", tr("ui.close", nil, "Close") },
            },
            body,
        })
    end, { modal = true, pause = act.send == nil, dim = 0.45, order = 20, rise = 18, closed = act.closed })
end
function X.close() U.hide("shop") end

return X
