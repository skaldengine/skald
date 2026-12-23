-- Everything on the screen, and the three things the player can do: rain, more hares, more foxes. Each costs a favour.
local view = require("skald/overview")
local charts = require("skald/charts")
local T = data("wildlife")
-- places: middle of every tool button, for the bot. tool: what is in the hand, one of T.tool
local D = { places = {}, left = T.start, tool = nil, panel = true, map = false }
local INK, GOLD, SOFT = { 0.95, 0.92, 0.85, 1 }, { 0.98, 0.78, 0.42, 1 }, { 0.95, 0.92, 0.85, 0.62 }
local BACK = { 0.05, 0.048, 0.045, 0.88 }
local next_favour = 0 -- hours until then

local function text(x, y, t, size, color)
    return ui:text(x, y, t, { size = size, color = color or INK, spacing = 0 })
end
local function hours() return sim.day * 24 + sim.hour end

function D.start()
    D.left, D.tool, next_favour = T.start, nil, hours() + T.again * 24
    view.select = true
end
-- Takes a tool into the hand, or puts it away with nil
function D.use(tool)
    D.tool = tool
    -- With a tool in the hand a click helps, without one it chooses an animal
    view.select = tool == nil
    view.pick({})
    sim:draw({})
end
-- Does it there. False if there is no favour left
function D.help(tool, pos)
    if D.left < 1 then return false end
    D.left -= 1
    if tool.what == "rain" then
        sim:paint("grass", pos, tool.radius, 1)
    else
        for _ = 1, tool.count do
            local a, r = rand(0, 360), math.sqrt(rand()) * tool.radius
            local at = pos + v3(math.sin(math.rad(a)) * r, 0, math.cos(math.rad(a)) * r)
            sim:spawn(tool.what, { pos = at, yaw = rand(0, 360) })
        end
    end
    audio:play("coin", { vol = 0.3 })
    return true
end
function D.tick()
    if hours() >= next_favour then
        next_favour += T.again * 24
        D.left = math.min(D.left + 1, T.most)
    end
    if input:pressed("hold") then sim.paused = not sim.paused end
    if not D.tool then return end
    if input:pressed("stop") then
        D.use(nil)
        return
    end
    if not view.at or view.over then
        sim:draw({})
        return
    end
    local color = if D.left > 0 then v3(0.5, 1, 0.6) else v3(1, 0.35, 0.25)
    sim:draw({ { pos = view.at, radius = D.tool.radius, color = color } })
    if view.clicked then D.help(D.tool, view.at) end
end

local function clock()
    ui:rect(0, 0, ui.width, 48, BACK)
    view.cover(0, 0, ui.width, 48)
    local x = 24
    local function item(name, value, color)
        x += text(x, 31, name, 16, SOFT) + 8
        x += text(x, 32, value, 21, color) + 30
    end
    item("Day", `{math.min(sim.day + 1, T.goal)} of {T.goal}`, GOLD)
    item("Hares", tostring(sim:count("hare")))
    item("Foxes", tostring(sim:count("fox")))
    item("Favours", tostring(D.left), if D.left > 0 then GOLD else { 1, 0.5, 0.4, 1 })
    local right = ui.width - 24 - 4 * 56
    for i, s in { 0, 1, 3, 10 } do
        local on = if s == 0 then sim.paused else not sim.paused and sim.speed == s
        if view.button(right + (i - 1) * 56, 8, 52, 32, if s == 0 then "II" else `{s}×`, { on = on, size = 17 }) then
            sim.paused = s == 0
            if s > 0 then sim.speed = s end
        end
    end
end
local function tools()
    local w, h, gap = 118, 54, 8
    local x, y = (ui.width - (#T.tool + 2) * (w + gap)) / 2, 1080 - h - 22
    for _, t in T.tool do
        local mine = D.tool == t
        if view.button(x, y, w, h, t.name, { size = 18, on = mine, off = D.left < 1, tip = t.tip }) then
            D.use(if mine then nil else t)
            audio:play("click", { vol = 0.4 })
        end
        D.places[t.what] = { x = x + w / 2, y = y + h / 2 }
        x += w + gap
    end
    if view.button(x, y, w, h, "Grass map", { size = 18, on = D.map }) then
        D.map = not D.map
        sim:show(if D.map then "grass" else nil)
    end
    if view.button(x + w + gap, y, w, h, "Figures", { size = 18, on = D.panel }) then D.panel = not D.panel end
end
-- The waves: grass first, then the hares, then the foxes
local function figures()
    local w = 400
    local x, y = ui.width - w - 24, 66
    view.cover(x, y, w, 480)
    charts.line(x, y, w, 150, { "hare" }, { title = "Hares", days = 6, min = 0 })
    charts.line(x, y + 160, w, 150, { "fox" }, { title = "Foxes", days = 6, min = 0 })
    charts.line(x, y + 320, w, 160, { "grass", "afraid" }, { title = "Grass, and hares in fear", days = 6,
        min = 0, max = 1 })
end
-- Whoever was clicked
local function chosen()
    local id = view.picked[1]
    local kind = id and #view.picked == 1 and sim:kind(id)
    if not kind then return end
    local said = string.format("%.0f seconds old, energy %.0f", sim:get(id, "age"), sim:get(id, "energy"))
    if kind == "hare" then said = `{sim:get(id, "state")}, {said}` end
    local w = math.max(ui:measure(said, 18, 0) + 36, 280)
    local x, y = 24, 1080 - 200
    view.cover(x, y, w, 80)
    ui:rect(x, y, w, 80, BACK, 6)
    text(x + 18, y + 32, if kind == "hare" then "Hare" else "Fox", 23, GOLD)
    text(x + 18, y + 62, said, 18)
    if view.button(x + w - 92, y + 10, 78, 28, "Follow", { size = 16, on = view.follow == id }) then
        view.follow = if view.follow == id then nil else id
    end
end
function D.draw()
    clock()
    tools()
    if D.panel then figures() end
    chosen()
end
return D
