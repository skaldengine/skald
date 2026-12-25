-- Die Stadt der Simulation: Blick von oben, Bauen, Uhr und Karten. Was die Leute tun, steht in sims/simulation.toml
local view = require("skald/overview")
local build = require("skald/builder")
local charts = require("skald/charts")

local TOOLS = {
    { "house", "House" }, { "workshop", "Workshop" }, { "bakery", "Bakery" }, { "market", "Market" },
    { "tavern", "Tavern" }, { "farm", "Farm" }, { "mill", "Mill" }, { "road:lane", "Lane" },
    { "road:street", "Street" }, { "zone:town", "Zone: town" }, { "zone:land", "Zone: land" },
    { "copy", "Copy" }, { "pick", "Same again" }, { "demolish", "Pull down" },
}
local MAPS = {
    { "mood", "Mood" }, { "traffic", "Traffic" }, { "work", "Work" }, { "smoke", "Smoke" }, { "zones", "Zones" },
}
local INK, GOLD, SOFT = { 0.95, 0.92, 0.85, 1 }, { 0.98, 0.78, 0.42, 1 }, { 0.95, 0.92, 0.85, 0.62 }
local sails = {}
local shown, panel, hour = nil, "", 9
local skip = nil -- Bis zu dieser Zeit läuft die Stadt für ein Bild schnell vor
local after = nil -- und danach geschieht das. Gibt es Stunden zurück, laufen auch die noch schnell
local plain = false -- ohne Bedienung, für Bilder und Filme

function start()
    view.start({
        pos = v3(0, 0, -20), dist = 190, yaw = 12, range = { 14, 900 }, pitch = { 22, 54 },
        area = { -780, -780, 780, 780 },
    })
    hour = sim.hour
    world.sky.time = hour
end
-- Für Bilder: Ausschnitt von Hand, und die Stadt läuft schnell vor bis zu dieser Uhrzeit
function pose(o)
    plain = o.plain ~= false
    local p = o.pitch
    view.start({
        pos = o.pos, dist = o.dist, yaw = o.yaw or 0, range = { 6, 900 }, pitch = if p then { p, p } else { 22, 54 },
    })
    if o.hour then
        skip = sim.time + (o.hour - sim.hour) % 24 * 100
        sim.speed = 100
        after = o.after
    end
end

function panel_figures()
    panel, shown = "figures", "mood"
    sim:show(shown)
    sim.speed = 100
end

-- Mühlenflügel gehören zu Häusern, die kommen und gehen
local function dress()
    local here = {}
    for _, id in sim:find("buildings", "kind == mill", 200) do
        here[id] = true
        if not sails[id] then
            local at, yaw = sim:pos(id), sim:get(id, "heading")
            local a = math.rad(yaw)
            local out = v3(-math.sin(a), 0, -math.cos(a))
            local hub = at + out * 4.0 + v3(0, 10.0, 0)
            local e = world:spawn({ model = "simulation_fluegel", pos = hub, rot = { yaw, 0, 0 } })
            sails[id] = { e = e, yaw = yaw, turn = rand(0, 360) }
        end
    end
    for id, s in sails do
        if not here[id] then
            s.e:remove()
            sails[id] = nil
        end
    end
end
local function sky(dt)
    -- Rennt die Zeit, bleibt der Himmel ruhig stehen
    local want = if sim.speed >= 30 and not skip then 11 else sim.hour
    local d = (want - hour + 12) % 24 - 12
    hour = (hour + math.clamp(d, -6 * dt, 6 * dt)) % 24
    world.sky.time = hour
end
local wait_dress = 0
function tick(dt)
    if skip and sim.time >= skip then
        local more = after and after()
        after = nil
        skip = more and sim.time + more * 100
        sim.speed = if skip then 100 else 1
        hour = sim.hour
    end
    wait_dress -= dt
    if wait_dress <= 0 then
        dress()
        wait_dress = 2
    end
    for _, s in sails do
        s.turn = (s.turn + dt * 38) % 360
        s.e:rotate(s.yaw, 0, s.turn)
    end
    sky(dt)
    view.tick(dt)
    if not plain then build.tick(dt) end
end

local function clock()
    ui:rect(0, 0, ui.width, 46, { 0.045, 0.043, 0.04, 0.88 })
    view.cover(0, 0, ui.width, 46)
    local x = 20
    local function item(name, value, color)
        x += ui:text(x, 30, name, { size = 16, color = SOFT, spacing = 0 }) + 7
        x += ui:text(x, 31, value, { size = 20, color = color or INK, spacing = 0 }) + 26
    end
    item("Day", tostring(math.floor(sim.day) + 1))
    item("", string.format("%02d:%02d", sim.hour // 1, (sim.hour % 1) * 60))
    item("People", tostring(sim:count("people")))
    item("Treasury", string.format("%.0f", sim.money), GOLD)
    item("Mood", string.format("%.0f %%", (sim:mean("people", "mood")) * 100))
    item("Looking for work", tostring(sim:last("idle") or "–"))
    local bx = ui.width - 330
    for i, s in { 0, 1, 3, 10, 30, 100 } do
        local on = if s == 0 then sim.paused else not sim.paused and sim.speed == s
        if view.button(bx + (i - 1) * 53, 7, 49, 32, if s == 0 then "II" else `{s}×`, { on = on, size = 17 }) then
            sim.paused = s == 0
            if s > 0 then sim.speed = s end
        end
    end
end
local function tools()
    local y = 1080 - 48
    local x = 20
    for _, t in TOOLS do
        local w = ui:measure(t[2], 17, 0) + 24
        local now = build.tool
        if now and build.what then now = if now == "house" then build.what else `{now}:{build.what}` end
        if now == "paste" then now = "copy" end
        if view.button(x, y, w, 34, t[2], { size = 17, on = now == t[1] }) then
            build.use(if now == t[1] then nil else t[1])
        end
        x += w + 6
    end
    x += 16
    if view.button(x, y, 64, 34, "Undo", { size = 17 }) then build.undo() end
    if view.button(x + 70, y, 64, 34, "Redo", { size = 17 }) then build.redo() end
    x = 20
    for _, m in MAPS do
        local w = ui:measure(m[2], 17, 0) + 24
        if view.button(x, y - 42, w, 34, m[2], { size = 17, on = shown == m[1] }) then
            shown = if shown == m[1] then nil else m[1]
            sim:show(shown)
        end
        x += w + 6
    end
    if view.button(x + 16, y - 42, 96, 34, "Figures", { size = 17, on = panel == "figures" }) then
        panel = if panel == "figures" then "" else "figures"
    end
end
local function figures()
    local x, y = ui.width - 500, 70
    view.cover(x, y, 480, 830)
    charts.line(x, y, 480, 200, { "people" }, { title = "People", days = 24 })
    charts.line(x, y + 210, 480, 230, { "price.bread", "price.flour", "price.grain" }, { title = "Prices", days = 12 })
    charts.line(x, y + 450, 480, 170, { "mood" }, { title = "Mood", days = 24, min = 0, max = 1 })
    charts.flow(x, y + 630, 480, 200, sim:flows(), { title = "Treasury, today" })
end
local function person()
    local id = view.picked[1]
    if not id or #view.picked > 1 then return end
    local text = sim:explain(id)
    if not text then return end
    local lines = string.split(text, "\n")
    local w = 0
    for _, l in lines do w = math.max(w, ui:measure(l, 18, 0)) end
    w = math.min(math.max(w + 36, 300), 620)
    local h = #lines * 25 + 60
    local x, y = 20, 70
    view.cover(x, y, w, h)
    ui:rect(x, y, w, h, { 0.05, 0.048, 0.045, 0.9 }, 6)
    ui:text(x + 18, y + 32, sim:name(id), { size = 23, color = GOLD, spacing = 0 })
    for i, l in lines do
        ui:text(x + 18, y + 38 + i * 25, l, { size = 18, color = INK, spacing = 0 })
    end
    if view.button(x + w - 92, y + 10, 78, 28, "Follow", { size = 16, on = view.follow == id }) then
        view.follow = if view.follow == id then nil else id
    end
end
function draw()
    if plain or not sim.on then return end
    clock()
    tools()
    if panel == "figures" then figures() end
    person()
    build.draw()
    view.draw()
end
