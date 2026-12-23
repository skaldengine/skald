-- Bauen mit Vorschau: Häuser, Straßen, Zonen, Abriss, zurücknehmen. Setzt auf skald/overview auf.
--   local build = require("skald/builder")
--   build.use("house")  build.use("road:lane")  build.use("zone:homes")  build.use("demolish")  build.use(nil)
--   function tick(dt) view.tick(dt) build.tick(dt) end      -- und build.draw() in draw()
local V = require("skald/overview")
local B = { tool = nil, what = nil, note = nil, curve = false, again = true, keys = { turn = "heal", stop = "heavy" } }
local yaw, points, from, plan, victim = 0, {}, nil, nil, nil

local GOOD, BAD, SOFT = v3(0.45, 1, 0.55), v3(1, 0.32, 0.22), v3(1, 0.85, 0.5)

function B.use(what)
    B.tool, B.what, B.note = nil, nil, nil
    points, from, plan, victim = {}, nil, nil, nil
    sim:ghost()
    sim:draw({})
    V.select = what == nil
    if not what then return end
    V.pick({})
    local kind, name = string.match(what, "^(%a+):(.+)$")
    if what == "demolish" then
        B.tool = "demolish"
    elseif kind == "road" or kind == "zone" then
        B.tool, B.what = kind, name
    else
        B.tool, B.what = "house", what
        sim:about(what) -- meldet einen falschen Namen gleich
    end
end
function B.undo()
    local ok, why = sim:undo()
    if not ok then B.say(why or "There is nothing to undo") end
end
function B.redo()
    local ok, why = sim:redo()
    if not ok then B.say(why or "There is nothing to do again") end
end
-- Kurze Meldung am Zeiger
function B.say(text) B.note = { text = text, t = time.now } end
-- Mit anderen zusammen entscheidet der Server, und seine Antwort kommt etwas später
on("refused", function(e)
    if B.tool then B.say(e.why) end
end)

local function house(at, click)
    if input:pressed(B.keys.turn) then yaw = wrap(yaw + 45) end
    local f = sim:fits(B.what, at, yaw)
    sim:ghost(B.what, f.pos, f.yaw, f.ok)
    plan = { ok = f.ok, why = f.why, cost = f.cost }
    if not click then return end
    local id, why = sim:build(B.what, at, yaw)
    -- Weder noch: Der Server ist gefragt
    if id or not why then
        if not B.again then B.use(nil) end
    else
        B.say(why)
    end
end
-- Klick für Klick weiter: gerade, oder mit `B.curve` über einen Punkt in der Mitte
local function road(at, click)
    local r = sim:nearest_road(at, 7)
    if r then at = r.pos end
    if #points == 0 then
        plan = nil
        sim:draw({ { pos = at, radius = 2.5, color = SOFT } })
        if click then table.insert(points, at) end
        return
    end
    local all = table.clone(points)
    table.insert(all, at)
    local try = sim:road(B.what, all, { try = true })
    plan = { ok = try.ok, why = try.why, cost = try.cost }
    local width = try.width or 5
    sim:draw({ { line = try.line, width = width, color = if try.ok then GOOD else BAD } })
    if not click then return end
    if B.curve and #points == 1 then
        table.insert(points, at)
        return
    end
    local done = sim:road(B.what, all)
    if done.built then points = { at } else B.say(done.why) end
end
local function zone(at, click)
    if click then from = at end
    if not from then
        sim:draw({ { pos = at, radius = 3, color = SOFT } })
        return
    end
    local a, b = from, at
    local all = { a, v3(b.x, 0, a.z), b, v3(a.x, 0, b.z) }
    if input:down(V.keys.select) then
        local round = table.clone(all)
        table.insert(round, a)
        sim:draw({ { line = round, width = 0.6, color = SOFT } })
        return
    end
    sim:zone(if B.what == "none" then nil else B.what, all)
    from = nil
end
local function demolish(at, click)
    local d, dir = nil, nil
    if input.pointer_x then d, dir = ui:ray(input.pointer_x, input.pointer_y) end
    local id = d and sim:pick(d, dir, "buildings")
    victim = id
    local r = if id then nil else sim:nearest_road(at, 4)
    V.pick(if id then { id } else {})
    sim:draw(if r then { { pos = r.pos, radius = 4, color = BAD } } else {})
    plan = nil
    if not click then return end
    if id then
        sim:demolish(id)
        V.pick({})
    elseif r then
        sim:demolish_road(r.pos)
    end
end
function B.tick(_)
    if not B.tool or not V.on then return end
    if input:pressed(B.keys.stop) then
        -- Erst die angefangene Straße loslassen, dann das Werkzeug
        if #points > 0 then points = {} else B.use(nil) end
        return
    end
    local at = V.at
    if not at or V.over then
        sim:ghost()
        return
    end
    local click = V.clicked ~= nil
    if B.tool == "house" then
        house(at, click)
    elseif B.tool == "road" then
        road(at, click)
    elseif B.tool == "zone" then
        zone(at, click)
    else
        demolish(at, click)
    end
end
-- Preis oder Grund am Zeiger
function B.draw()
    local x, y = input.pointer_x, input.pointer_y
    if not x then return end
    local text, color
    if B.note and time.now - B.note.t < 2.2 then
        text, color = B.note.text, { 1, 0.62, 0.5, 1 }
    elseif B.tool and plan and not V.over then
        if plan.ok then
            if plan.cost and plan.cost > 0 then text, color = string.format("%.0f", plan.cost), { 0.8, 1, 0.82, 1 } end
        else
            text, color = plan.why, { 1, 0.62, 0.5, 1 }
        end
    end
    if not text then return end
    local w = ui:measure(text, 19, 0)
    ui:rect(x + 20, y + 14, w + 20, 30, { 0.05, 0.048, 0.045, 0.88 }, 4)
    ui:text(x + 30, y + 35, text, { size = 19, color = color, spacing = 0 })
end
return B
