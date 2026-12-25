-- Spielstände mit Bild: require("skald/save/page").open("load") oder "save". Speichern fragt, bevor es einen alten
-- überschreibt, menu_more löscht. o: { title, closed = f }
local U = require("skald/ui")
local P = require("skald/ui/pieces")
local save = require("skald/save")
local whose = require("skald/whose")
local C = U.color
local X = {}
local HIGH, WIDE = 600, 360

local function played(s)
    local m = math.floor(s / 60)
    return if m >= 60 then `{m // 60} h {m % 60} min` else `{m} min`
end
local function title(h)
    if h.name ~= "" then return h.name end
    if h.slot == "checkpoint" then return tr("ui.save_checkpoint", nil, "Checkpoint") end
    return h.scene
end
local function card(h, on, more)
    local picture = h and save.picture(h.slot)
    local top
    if picture then
        top = U.image({ image = picture, w = WIDE - 24, h = (WIDE - 24) * 9 / 16, radius = 3 })
    else
        local icon = U.icon({ icon = if h then "save" else "plus", size = 46, color = C.dim })
        top = U.column({ w = WIDE - 24, h = (WIDE - 24) * 9 / 16, align = "center", justify = "center", icon })
    end
    local n = U.themed("card", {
        id = "save_" .. (if h then h.slot else "new"),
        kind = "column",
        w = WIDE,
        pad = 12,
        gap = 6,
        on = on,
        more = more,
        stay = true,
        focus = U.theme.button.focus,
        top,
    })
    if not h then
        table.insert(n, U.text(tr("ui.save_new", nil, "New save"), "small", { w = "grow", color = C.text }))
        table.insert(n, U.text(" ", "small", { size = 14 }))
        return n
    end
    local name = title(h)
    if h.auto and h.slot ~= "checkpoint" then name ..= "  <dim>" .. tr("ui.save_auto", nil, "automatic") .. "</>" end
    table.insert(n, U.text(name, "small", { w = "grow", wrap = false, color = C.text }))
    table.insert(n, U.row({
        w = "grow",
        justify = "between",
        U.text(os.date("%Y-%m-%d  %H:%M", h.when), "small", { size = 14, wrap = false, color = C.dim }),
        U.text(played(h.played), "small", { size = 14, wrap = false, color = C.dim }),
    }))
    return n
end
-- Der erste Platz, auf dem noch nichts liegt
local function free(list)
    for i = 1, save.slots do
        local taken = false
        for _, h in list do
            taken = taken or h.slot == "slot" .. i
        end
        if not taken then return "slot" .. i end
    end
    return nil
end
local list = {}
local function refresh() list = save.list() end
on("saved", refresh)

local function write(slot)
    save.write(slot)
    refresh()
end
local function body(mode, done)
    local grid = { cols = 3, gap = 16, w = WIDE * 3 + 32 }
    if mode == "save" then
        local slot = free(list)
        if slot then table.insert(grid, card(nil, function() write(slot) end)) end
    end
    for _, h in list do
        local own = string.sub(h.slot, 1, 4) == "slot"
        -- Die automatischen schreibt nur das Spiel selbst
        if mode == "save" and not own then continue end
        local function choose()
            if mode == "load" then
                done(function() save.load(h.slot) end)
                return
            end
            local yes = tr("ui.save", nil, "Save")
            P.ask(tr("ui.save_over", nil, "Overwrite this save?"), yes, function() write(h.slot) end)
        end
        local function delete()
            P.ask(tr("ui.save_delete", nil, "Delete this save for good?"), tr("ui.delete", nil, "Delete"), function()
                save.delete(h.slot)
                refresh()
            end)
        end
        table.insert(grid, card(h, choose, delete))
    end
    if #grid == 0 then return P.nothing(tr("ui.no_saves", nil, "There are no saves yet"), HIGH) end
    return U.scroll({ w = "grow", h = HIGH, U.grid(grid) })
end
function X.open(mode, o)
    o = o or {}
    mode = mode or "load"
    if mode ~= "save" and mode ~= "load" then
        error(`the page of saves opens with "save" or "load", not "{mode}"`, 2)
    end
    refresh()
    -- Erst schließen, damit die Zeit wieder läuft, dann laden
    local after = nil
    local function done(f)
        after = f
        U.hide("saves")
    end
    local head = if mode == "save" then tr("ui.save", nil, "Save") else tr("ui.load", nil, "Load")
    local ok = if mode == "save" then tr("ui.save", nil, "Save") else tr("ui.load", nil, "Load")
    U.show("saves", function()
        return P.page({
            title = o.title or head,
            hints = {
                { "menu_ok", ok },
                { "menu_more", tr("ui.delete", nil, "Delete") },
                { "menu_back", tr("ui.close", nil, "Close") },
            },
            body(mode, done),
        })
    end, {
        modal = true, pause = not whose.shared(), dim = 0.5, order = 25, rise = 18,
        closed = function()
            if after then after() elseif o.closed then o.closed() end
        end,
    })
end
function X.close() U.hide("saves") end

return X
