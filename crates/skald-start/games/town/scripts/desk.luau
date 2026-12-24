-- Everything on the screen: figures above, tools below, what is missing on the left, who is chosen on the right.
local view = require("skald/overview")
local build = require("skald/builder")
local charts = require("skald/charts")
local T = data("town")
local D = { places = {}, panel = false } -- places: middle of every tool button, for the bot
local INK, GOLD, SOFT = { 0.95, 0.92, 0.85, 1 }, { 0.98, 0.78, 0.42, 1 }, { 0.95, 0.92, 0.85, 0.62 }
local BACK = { 0.05, 0.048, 0.045, 0.88 }
local lacks, look_again, smoke = {}, 0, false
local known = {} -- tool → what it costs and what its hint says

local function text(x, y, t, size, color)
    return ui:text(x, y, t, { size = size, color = color or INK, spacing = 0 })
end
-- What the player reads when the pointer rests on a tool
local function tip(what, name)
    if what:find("road") then return "Click from point to point. The other button ends it" end
    if what == "demolish" then return "Buildings and streets. Nothing is paid back" end
    if what == "copy" then return "Draw a frame around buildings,\nthen click where they go once more" end
    local a = sim:about(what)
    local t = `{name}, {a.cost.money}`
    if a.homes > 0 then t ..= `\nhome for {a.homes}` end
    if a.workers > 0 then t ..= `\nwork for {a.workers}` end
    if #a.recipes > 0 then t ..= `\nmakes {table.concat(a.recipes, ", ")}` end
    if #a.sells > 0 then t ..= `\nsells {table.concat(a.sells, ", ")}` end
    if what == "tavern" then t ..= "\ncompany in the evening" end
    return t, a.cost.money
end

-- What would help most, asked once a second: { text }
local function advise()
    local people = sim:count("people")
    lacks = {}
    local short = sim:shortage(people + 10)
    for _, t in T.tool do
        if (short[t.what] or 0) > 0.35 and t.what ~= "house" then
            table.insert(lacks, `{t.name}: {charts.short(math.ceil(short[t.what] - 0.35))} more would help`)
        end
    end
    local beds = sim:last("beds")
    if beds and beds < 4 then table.insert(lacks, "Every bed is taken. Nobody can move in") end
    local idle, open = sim:last("idle") or 0, sim:last("open") or 0
    if idle > people * 0.12 then table.insert(lacks, `{idle} people look for work. The town feeds them`) end
    if open > people * 0.15 then table.insert(lacks, `{open} places of work are empty`) end
    if people > 50 and sim:count("buildings", "kind == tavern") == 0 then
        table.insert(lacks, "There is nowhere to meet in the evening")
    end
end
function D.tick(dt)
    look_again -= dt
    if look_again <= 0 then
        look_again = 1
        advise()
    end
    if input:pressed("hold") then sim.paused = not sim.paused end
end

local function clock(people)
    ui:rect(0, 0, ui.width, 48, BACK)
    view.cover(0, 0, ui.width, 48)
    local x = 24
    local function item(name, value, color)
        x += text(x, 31, name, 16, SOFT) + 8
        x += text(x, 32, value, 21, color) + 30
    end
    item("Day", tostring(math.floor(sim.day) + 1))
    item("", string.format("%02d:%02d", sim.hour // 1, (sim.hour % 1) * 60))
    item("People", `{people} of {T.goal}`, GOLD)
    local money = math.round(sim.money) + 0 -- never "-0"
    item("Treasury", string.format("%.0f", money), if sim.money < 100 then { 1, 0.5, 0.4, 1 } else GOLD)
    item("Mood", string.format("%.0f %%", sim:mean("people", "mood") * 100))
    local right = ui.width - 24 - 5 * 56
    for i, s in { 0, 1, 3, 10, 30 } do
        local on = if s == 0 then sim.paused else not sim.paused and sim.speed == s
        if view.button(right + (i - 1) * 56, 8, 52, 32, if s == 0 then "II" else `{s}×`, { on = on, size = 17 }) then
            sim.paused = s == 0
            if s > 0 then sim.speed = s end
        end
    end
end
local function tools()
    local h, gap = 54, 8
    local undo, more = view.wide("Undo", { size = 18 }), view.wide("Figures", { size = 18 })
    local long = undo + gap + more
    for _, t in T.tool do
        if not known[t.what] then
            local said, cost = tip(t.what, t.name)
            known[t.what] = { tip = said, cost = cost, price = cost and tostring(cost) }
        end
        long += view.wide(t.name, { size = 18, sub = known[t.what].price }) + gap
    end
    -- Every button is as wide as its text, and all of them together stand in the middle
    local x, y = (ui.width - long) / 2, 1080 - h - 22
    for _, t in T.tool do
        local cost = known[t.what].cost
        -- What is in the hand: "house" and "farm", "road" and "lane", or "demolish"
        local mine = build.tool ~= nil
            and (build.tool == t.what or build.what == t.what or `{build.tool}:{build.what}` == t.what
                or build.tool == "paste" and t.what == "copy")
        local o = { size = 18, sub = known[t.what].price, on = mine, off = cost and cost > sim.money }
        o.tip = known[t.what].tip
        local w = view.wide(t.name, o)
        if view.button(x, y, w, h, t.name, o) then
            build.use(if mine then nil else t.what)
            audio:play("click", { vol = 0.4 })
        end
        D.places[t.what] = { x = x + w / 2, y = y + h / 2 }
        x += w + gap
    end
    if view.button(x, y, undo, h, "Undo", { size = 18 }) then build.undo() end
    x += undo + gap
    if view.button(x, y, more, h, "Figures", { size = 18, on = D.panel }) then D.panel = not D.panel end
end
local function advice()
    for i, t in lacks do
        local y = 40 + i * 34
        local w = ui:measure(t, 18, 0)
        ui:rect(24, y, w + 28, 29, BACK, 5)
        text(38, y + 21, t, 18)
    end
end
local function figures()
    local w = 460
    local x, y = ui.width - w - 24, 72
    view.cover(x, y, w, 850)
    charts.line(x, y, w, 190, { "people", "beds" }, { title = "People, free beds", days = 8 })
    charts.line(x, y + 200, w, 210, { "price.bread", "price.flour", "price.grain" }, { title = "Prices", days = 8 })
    charts.line(x, y + 420, w, 170, { "need.food", "need.warmth", "need.company" }, { title = "What they have",
        days = 8, min = 0, max = 1 })
    charts.flow(x, y + 600, w, 200, sim:flows(), { title = "Treasury, today" })
    if view.button(x, y + 810, 160, 34, "Show smoke", { size = 17, on = smoke }) then
        smoke = not smoke
        sim:show(if smoke then "smoke" else nil)
    end
end
-- Whoever was clicked says what they do and why
local function chosen()
    local id = view.picked[1]
    local said = id and #view.picked == 1 and sim:explain(id)
    if not said then return end
    local lines = string.split(said, "\n")
    local w = 280
    for _, l in lines do w = math.max(w, ui:measure(l, 18, 0) + 36) end
    local h = #lines * 25 + 60
    local x, y = 24, 1080 - 110 - h
    view.cover(x, y, w, h)
    ui:rect(x, y, w, h, BACK, 6)
    text(x + 18, y + 33, sim:name(id), 23, GOLD)
    for i, l in lines do text(x + 18, y + 38 + i * 25, l, 18) end
    if view.button(x + w - 92, y + 11, 78, 28, "Follow", { size = 16, on = view.follow == id }) then
        view.follow = if view.follow == id then nil else id
    end
end
function D.draw()
    clock(sim:count("people"))
    tools()
    advice()
    if D.panel then figures() end
    chosen()
    build.draw()
    view.draw()
end
return D
