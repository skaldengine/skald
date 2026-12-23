-- The pause menu of the lab: go on, save, load, language. Everything in it is plain skald/ui.
local U = require("skald/ui")
local save = require("skald/save")
local settings_menu = require("skald/menu")
local Menu = { page = "main" }
local NAMES = { en = "English", de = "Deutsch", ar = "العربية", zh = "中文", xx = "Ẋẋ", xr = "xr" }
local TITLES = {
    main = function() return tr("ui.title_pause", nil, "Pause") end,
    save = function() return tr("ui.save", nil, "Save") end,
    load = function() return tr("ui.load", nil, "Load") end,
}
local GOLD, DIM = { 0.95, 0.78, 0.46, 1 }, { 0.72, 0.71, 0.68, 0.85 }

local function clock(s) return string.format("%d:%02d", s // 60, math.floor(s % 60)) end
-- One slot: its picture, its name and how long it has been played
local function slot(id, head)
    local on = function()
        if Menu.page == "save" then
            save.write(id, { name = tr("story.place", nil, "The camp below the pass") })
        elseif head then
            save.load(id)
        end
    end
    local picture = if head then save.picture(id) else nil
    return U.button(nil, on, {
        id = "slot_" .. id,
        w = "grow",
        pad = 10,
        gap = 22,
        if picture
            then U.image({ image = picture, w = 192, h = 108, radius = 2 })
            else U.stack({ w = 192, h = 108, fill = { 1, 1, 1, 0.05 }, radius = 2 }),
        U.column({
            w = "grow",
            gap = 8,
            at = "center",
            U.text(if head then head.name else tr("story.empty", nil, "Empty"), "small", {
                color = if head then nil else DIM,
            }),
            U.text(if head then clock(head.played) else "", "caption", { wrap = false }),
        }),
    })
end
local pages = {}
function pages.main()
    local go_to = function(page) return function() Menu.page = page end end
    local rows = {
        U.button(tr("ui.resume", nil, "Resume"), Menu.close, { id = "resume", first = true, w = "grow" }),
        U.button(tr("ui.save", nil, "Save"), go_to("save"), { id = "save", w = "grow" }),
        U.button(tr("ui.load", nil, "Load"), go_to("load"), { id = "load", w = "grow" }),
        U.button(tr("ui.settings", nil, "Settings"), function()
            Menu.close()
            settings_menu.settings({ closed = Menu.open })
        end, { id = "settings", w = "grow" }),
    }
    local names = { gap = 12, w = "grow" }
    for _, l in language.all do
        table.insert(names, U.button(nil, function() language:set(l) end, {
            id = "language_" .. l,
            pad = { 8, 16 },
            U.text(NAMES[l] or l, "small", { wrap = false, color = if language.now == l then GOLD else DIM }),
        }))
    end
    table.insert(rows, U.row(names))
    return rows
end
local function slots()
    local heads = {}
    for _, h in save.list() do
        heads[h.slot] = h
    end
    local rows = {}
    for i = 1, 3 do
        table.insert(rows, slot("slot" .. i, heads["slot" .. i]))
    end
    if Menu.page == "load" and heads.auto1 then
        local last = save.latest()
        if string.sub(last.slot, 1, 4) == "auto" then table.insert(rows, 1, slot(last.slot, last)) end
    end
    table.insert(rows, U.button(tr("ui.back", nil, "Back"), function() Menu.page = "main" end, { id = "back" }))
    return rows
end
pages.save, pages.load = slots, slots

function Menu.open()
    Menu.page = "main"
    U.show("pause", function()
        return U.panel({
            w = 620,
            pad = 38,
            gap = 14,
            U.text(TITLES[Menu.page](), "heading"),
            U.rule({ w = "grow", thick = 1, color = { 0.95, 0.78, 0.46, 0.5 } }),
            table.unpack(pages[Menu.page]()),
        })
    end, {
        modal = true,
        pause = true,
        dim = 0.45,
        back = function() if Menu.page == "main" then Menu.close() else Menu.page = "main" end end,
    })
end
function Menu.close() U.hide("pause") end

return Menu
