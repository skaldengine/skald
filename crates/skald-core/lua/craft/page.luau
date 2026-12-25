-- Werkbank: links die Rezepte, rechts, was hineingehört und was entsteht. Dauert es, füllt sich ein Balken.
local U = require("skald/ui")
local P = require("skald/ui/pieces")
local goods = require("skald/bag/pieces")
local bag = require("skald/bag")
local act = require("skald/act")
local craft = require("skald/craft")
local C = U.color
local X = {}
local HIGH = 600
-- Woran gerade gearbeitet wird: { id, n, done, secs }
local work = nil

local function go(id, n)
    local secs = craft.recipe(id).secs
    if secs <= 0 then
        act.ask("craft", id, nil, n)
        return
    end
    work = { id = id, left = n, done = 0, secs = secs }
end
-- Läuft in echter Zeit, denn die Seite hält das Spiel an
on_tick(function(_, real)
    if not work then return end
    if not U.shown(work.page or "craft") and not U.shown("journal") then
        work = nil
        return
    end
    work.done += real
    if work.done < work.secs then return end
    work.done = 0
    work.left -= 1
    local id = work.id
    if work.left <= 0 then work = nil end
    if not act.ask("craft", id, nil, 1) then work = nil end
end)

local function list(all)
    local rows, group = { w = 400, h = HIGH, gap = 4 }, nil
    for _, r in all do
        if r.group ~= group then
            group = r.group
            if group ~= "" then
                table.insert(rows, U.text(tr("ui.group_" .. group, nil, group), "caption", { w = "grow" }))
            end
        end
        local d = bag.item(r.item)
        table.insert(rows, U.button(nil, function()
            if work then
                work = nil
                return
            end
            if not r.can then
                emit("refused", { act = "craft", why = r.why, text = craft.reason(r.id, r.why) })
                return
            end
            go(r.id, 1)
        end, {
            id = "recipe_" .. r.id,
            item = r.id,
            w = "grow",
            pad = { 10, 14 },
            gap = 12,
            edge = 0,
            more = if r.can
                then function() P.amount(r.name, craft.most(r.id), function(n) go(r.id, n) end) end
                else nil,
            U.icon({ icon = d.icon, size = 22, color = if r.can then P.rare(d.rare) or C.accent else C.dim }),
            U.text(r.name .. (if r.count > 1 then ` ×{r.count}` else ""), "small", {
                w = "grow",
                color = if r.can then C.text else C.dim,
            }),
        }))
    end
    return U.scroll(rows)
end
-- Zutat: Bild, Name, „habe / brauche“
local function part(id, n, tool)
    local d, have = bag.item(id), bag.mine:count(id)
    local enough = have >= n
    local count = if tool then U.icon({ icon = if enough then "check" else "cross", size = 18,
        color = if enough then C.good else C.bad })
        else U.text(`{P.count(have)} / {n}`, "small", { wrap = false, color = if enough then C.good else C.bad })
    return U.row({
        w = "grow",
        gap = 14,
        align = "center",
        P.tile({ id = id, icon = d.icon, picture = d.picture, rare = d.rare, off = not enough }, { size = 52 }),
        U.text(bag.name(id), "small", { w = "grow" }),
        count,
    })
end
local function sorted(pile)
    local out = {}
    for id, n in pile do
        table.insert(out, { id, n })
    end
    table.sort(out, function(a, b) return a[1] < b[1] end)
    return out
end
-- Der Inhalt ohne Rahmen. at: Werkstatt, nil = keine
function X.body(page, at)
    local all = craft.list(at)
    if #all == 0 then return P.nothing(tr("ui.no_recipes", nil, "You do not know how to make anything here"), HIGH) end
    local now, chosen = all[1], P.chosen(page)
    for _, r in all do
        if r.id == chosen then now = r end
    end
    if work then work.page = page end
    local d = craft.recipe(now.id)
    local needs = { gap = 8, w = 330 }
    table.insert(needs, U.text(tr("ui.needs", nil, "Needed"), "caption"))
    for _, p in sorted(d.needs) do
        table.insert(needs, part(p[1], p[2]))
    end
    for _, tool in d.tools do
        table.insert(needs, part(tool, 1, true))
    end
    if #sorted(d.gives) > 1 then
        table.insert(needs, U.text(tr("ui.gives", nil, "Gives"), "caption"))
        for _, p in sorted(d.gives) do
            table.insert(needs, U.text(`{bag.name(p[1])} ×{p[2]}`, "small"))
        end
    end
    local mine = work and work.id == now.id
    if mine then
        table.insert(needs, U.bar({ w = 330, h = 8, value = work.done / work.secs }))
        table.insert(needs, U.text(tr("ui.working", nil, "Working") .. ` ×{work.left}`, "small", { color = C.dim }))
    elseif now.can then
        table.insert(needs, U.hint("menu_ok", tr("ui.make", nil, "Make")))
        if craft.most(now.id) > 1 then
            table.insert(needs, U.hint("menu_more", tr("ui.amount", nil, "Amount")))
        end
    else
        table.insert(needs, U.text(craft.reason(now.id, now.why), "small", { w = "grow", color = C.bad }))
    end
    return U.row({
        w = "grow",
        gap = 34,
        list(all),
        U.scroll({ w = 340, h = HIGH, U.column(needs) }),
        P.detail(goods.about(now.item, bag.mine), "grow", HIGH),
    })
end
-- at: Werkstatt aus recipes.toml, ohne sie nur, was überall geht
function X.open(at)
    if at == "" then at = nil end
    craft.at[""] = at
    P.forget("craft")
    U.show("craft", function()
        local title = tr("ui.page_craft", nil, "Crafting")
        return P.page({
            title = if at then tr("ui.station_" .. at, nil, at) else title,
            foot = P.refusal() or goods.load(bag.mine),
            hints = { { "menu_back", tr("ui.close", nil, "Close") } },
            X.body("craft", at),
        })
    end, {
        modal = true, pause = act.send == nil, dim = 0.45, order = 20, rise = 18,
        closed = function()
            craft.at[""], work = nil, nil
            act.closed()
        end,
    })
end
function X.close() U.hide("craft") end

return X
