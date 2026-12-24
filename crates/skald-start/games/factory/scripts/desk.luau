-- Everything on the screen: figures above, tools below, what is stuck on the left, the chosen part above the tools.
local view = require("skald/overview")
local build = require("skald/builder")
local charts = require("skald/charts")
local T = data("factory")
-- places: middle of every tool button, for the bot. sold: boards so far
local D = { places = {}, sold = 0, panel = false, rails = false }
local INK, GOLD, SOFT = { 0.95, 0.92, 0.85, 1 }, { 0.98, 0.78, 0.42, 1 }, { 0.95, 0.92, 0.85, 0.62 }
local RED, BACK = { 1, 0.5, 0.4, 1 }, { 0.05, 0.048, 0.045, 0.88 }
local rates, stuck, look_again, overlay = {}, nil, 0, nil
local known = {} -- tool → what it costs and what its hint says

local function text(x, y, t, size, color)
    return ui:text(x, y, t, { size = size, color = color or INK, spacing = 0 })
end
local function plain(name) return (string.gsub(name, "_", " ")) end
-- What the player reads when the pointer rests on a tool
local function tip(t)
    if t.what == "demolish" or t.what == "copy" then return t.tip end
    local a = sim:about(t.what)
    local said = `{t.name}, {a.cost.money}\n{t.tip}`
    if a.power > 0 then said ..= `\nneeds {a.power} power` end
    if a.gives > 0 then said ..= `\ngives {a.gives} power` end
    local sold = {}
    for g, price in a.sells do table.insert(sold, `{plain(g)} {price}`) end
    table.sort(sold)
    if #sold > 0 then said ..= `\n{table.concat(sold, ", ")}` end
    return said, a.cost.money
end

function D.tick(dt)
    look_again -= dt
    if look_again <= 0 then
        look_again = 1
        rates = sim:rates()
        stuck = sim:stuck()
        stuck = stuck and plain(stuck)
        D.sold = rates[T.good].sold
    end
    if input:pressed("hold") then sim.paused = not sim.paused end
end

local function clock()
    ui:rect(0, 0, ui.width, 48, BACK)
    view.cover(0, 0, ui.width, 48)
    local x = 24
    local function item(name, value, color)
        x += text(x, 31, name, 16, SOFT) + 8
        x += text(x, 32, value, 21, color) + 30
    end
    item("Day", tostring(math.floor(sim.day) + 1))
    item("", string.format("%02d:%02d", sim.hour // 1, (sim.hour % 1) * 60))
    item("Boards", `{D.sold} of {T.goal}`, GOLD)
    item("Money", string.format("%.0f", sim.money), if sim.money < 20 then RED else GOLD)
    local power = sim:last("power") or 1
    item("Power", string.format("%.0f %%", power * 100), if power < 0.95 then RED else INK)
    local right = ui.width - 24 - 5 * 56
    for i, s in { 0, 1, 3, 10, 30 } do
        local on = if s == 0 then sim.paused else not sim.paused and sim.speed == s
        if view.button(right + (i - 1) * 56, 8, 52, 32, if s == 0 then "II" else `{s}×`, { on = on, size = 17 }) then
            sim.paused = s == 0
            if s > 0 then sim.speed = s end
        end
    end
end
-- A row of tools in the middle, `more`: buttons behind them, { name, on, what a click does }
local H, GAP = 54, 7
local function row(y, list, more)
    local long = -GAP
    for _, t in list do
        if not known[t.what] then
            local said, cost = tip(t)
            known[t.what] = { tip = said, cost = cost, price = cost and tostring(cost) }
        end
        long += view.wide(t.name, { size = 18, sub = known[t.what].price }) + GAP
    end
    for _, m in more do long += view.wide(m[1], { size = 18 }) + GAP end
    local x = (ui.width - long) / 2
    for _, t in list do
        local k = known[t.what]
        local mine = build.tool ~= nil
            and (build.tool == t.what or build.what == t.what or build.tool == "paste" and t.what == "copy")
        local o = { size = 18, sub = k.price, on = mine, off = k.cost and k.cost > sim.money, tip = k.tip }
        local w = view.wide(t.name, o)
        if view.button(x, y, w, H, t.name, o) then
            build.use(if mine then nil else t.what)
            audio:play("click", { vol = 0.4 })
        end
        D.places[t.what] = { x = x + w / 2, y = y + H / 2 }
        x += w + GAP
    end
    for _, m in more do
        local w = view.wide(m[1], { size = 18 })
        if view.button(x, y, w, H, m[1], { size = 18, on = m[2] }) then m[3]() end
        x += w + GAP
    end
end
local first, second = {}, {}
for _, t in T.tool do table.insert(if t.rails then second else first, t) end
local function tools()
    row(1080 - H - 22, first, {
        { "Rails", D.rails, function() D.rails = not D.rails end },
        { "Undo", false, build.undo },
        { "Figures", D.panel, function() D.panel = not D.panel end },
    })
    if D.rails then row(1080 - 2 * H - 30, second, {}) end
end
-- The worst bottleneck, in the words of the engine
local function advice()
    if not stuck then return end
    ui:rect(24, 66, ui:measure(stuck, 18, 0) + 28, 29, BACK, 5)
    text(38, 87, stuck, 18)
end
-- What is made and used in a minute, power and money over time
local function figures()
    local w = 470
    local x, y = ui.width - w - 24, 72
    view.cover(x, y, w, 800)
    ui:rect(x, y, w, 320, BACK, 6)
    text(x + 18, y + 30, "Pieces a minute", 17, GOLD)
    for i, n in { "made", "could", "used" } do
        ui:text(x + 210 + i * 80, y + 30, n, { size = 15, color = SOFT, align = 1, spacing = 0 })
    end
    local at = y + 58
    for _, g in sim.goods do
        local r = rates[g]
        if not r or r.could <= 0 and r.needs <= 0 then continue end
        local short = r.needs > r.could + 0.5
        text(x + 18, at, plain(g), 17, if short then RED else INK)
        for i, n in { r.made, r.could, r.used } do
            local o = { size = 17, color = if i == 2 then SOFT else INK, align = 1, spacing = 0 }
            ui:text(x + 210 + i * 80, at, string.format("%.0f", n), o)
        end
        at += 27
    end
    charts.line(x, y + 330, w, 180, { "power", "busy" }, { title = "Power, machines at work", min = 0, max = 1 })
    charts.line(x, y + 520, w, 180, { "money" }, { title = "Money" })
    for i, o in { "work", "power", "flow" } do
        if view.button(x + (i - 1) * 120, y + 712, 112, 34, `Show {o}`, { size = 16, on = overlay == o }) then
            overlay = if overlay == o then nil else o
            sim:show(overlay)
        end
    end
end
-- What can be chosen for a part: the key for sim:tune and all names
local function choices(id)
    local a = sim:about(sim:name(id))
    if #a.recipes > 1 then return "recipe", a.recipes end
    if a.is ~= "splitter" and a.is ~= "load" and a.is ~= "unload" then return nil, {} end
    local all = { "" }
    for _, g in sim.goods do
        if g ~= "water" then table.insert(all, g) end
    end
    return "only", all
end
-- Whatever was clicked says what it does and why, and takes another recipe
local function chosen()
    local id = view.picked[1]
    local said = id and #view.picked == 1 and sim:explain(id)
    if not said then return end
    local lines = string.split(said, "\n")
    local key, all = choices(id)
    local w = 300
    for _, l in lines do w = math.max(w, ui:measure(l, 18, 0) + 36) end
    local per = math.max(1, math.floor((w - 24) / 126)) -- buttons side by side
    local h = #lines * 25 + 56 + math.ceil(#all / per) * 36
    local x, y = 24, 1080 - 160 - h
    view.cover(x, y, w, h)
    ui:rect(x, y, w, h, BACK, 6)
    text(x + 18, y + 33, plain(sim:name(id)), 23, GOLD)
    for i, l in lines do text(x + 18, y + 38 + i * 25, l, 18) end
    local top = y + 52 + #lines * 25
    for i, name in all do
        local bx, by = x + 14 + (i - 1) % per * 126, top + (i - 1) // per * 36
        local on = (sim:get(id, key) or "") == name
        if view.button(bx, by, 120, 30, if name == "" then "anything" else plain(name), { size = 16, on = on }) then
            local ok, why = sim:tune(id, { [key] = name })
            if not ok then build.say(why) end
            audio:play("click", { vol = 0.4 })
        end
    end
end
function D.draw()
    clock()
    tools()
    advice()
    if D.panel then figures() end
    chosen()
    build.draw()
    view.draw()
end
return D
