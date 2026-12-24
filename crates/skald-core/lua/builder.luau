-- Bauen mit Vorschau: Häuser, Straßen, Zonen, Abriss, kopieren, zurücknehmen. Setzt auf skald/overview auf.
--   local build = require("skald/builder")
--   build.use("house")  build.use("road:lane")  build.use("zone:homes")  build.use("demolish")  build.use(nil)
--   build.use("belt")       -- in einer Fabrik: Linien zieht man, alles andere wird gesetzt
--   build.use("copy")       -- ein Viereck aufziehen, dann einfügen, sooft man will
--   build.use("pick")       -- ein Haus oder eine Straße anklicken und gleich so etwas bauen
--   function tick(dt) view.tick(dt) build.tick(dt) end      -- und build.draw() in draw()
local V = require("skald/overview")
local L = require("skald/lines")
local B = { tool = nil, what = nil, note = nil, curve = false, again = true, keys = { turn = "heal", stop = "heavy" } }
-- B.piece: was zuletzt kopiert wurde. Ein Skript darf es aufheben und wieder hineinlegen
local yaw, points, from, plan, victim = 0, {}, nil, nil, nil
local about = nil -- was das Haus in der Hand kostet

local GOOD, BAD, SOFT = v3(0.45, 1, 0.55), v3(1, 0.32, 0.22), v3(1, 0.85, 0.5)

function B.use(what)
    B.tool, B.what, B.note = nil, nil, nil
    points, from, plan, victim, about = {}, nil, nil, nil, nil
    L.drop()
    sim:ghost()
    sim:draw({})
    V.select = what == nil
    if not what then return end
    V.pick({})
    local kind, name = string.match(what, "^(%a+):(.+)$")
    if what == "demolish" or what == "copy" or what == "paste" or what == "pick" then
        B.tool = what
        if what == "paste" and not B.piece then B.tool = "copy" end
    elseif kind == "road" or kind == "zone" then
        B.tool, B.what = kind, name
    else
        B.tool, B.what = "house", what
        about = sim:about(what) -- meldet einen falschen Namen gleich
        if about.line then B.tool = "run" end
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

-- "12 wood, 3 stone, 10 a day", nil ohne beides
local function extras(goods, upkeep)
    local all = {}
    for g, n in goods do
        if g ~= "money" then table.insert(all, string.format("%.0f %s", n, g)) end
    end
    table.sort(all)
    if upkeep and upkeep > 0 then table.insert(all, string.format("%.0f a day", upkeep)) end
    return if #all > 0 then table.concat(all, ", ") else nil
end
local function house(at, click)
    if input:pressed(B.keys.turn) then yaw = wrap(yaw + if sim.factory then 90 else 45) end
    local f = sim:fits(B.what, at, yaw)
    sim:ghost(B.what, f.pos, f.yaw, f.ok)
    plan = { ok = f.ok, why = f.why, cost = f.cost, more = about and extras(about.cost, about.upkeep) }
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
-- Ein Viereck aufziehen. Gibt seine Ecken zurück, sobald losgelassen wird
local function frame(at, click)
    if click then from = at end
    if not from then
        sim:draw({ { pos = at, radius = 3, color = SOFT } })
        return nil
    end
    local a, b = from, at
    local all = { a, v3(b.x, 0, a.z), b, v3(a.x, 0, b.z) }
    if input:down(V.keys.select) then
        local round = table.clone(all)
        table.insert(round, a)
        sim:draw({ { line = round, width = 0.6, color = SOFT } })
        return nil
    end
    from = nil
    return all
end
local function zone(at, click)
    local all = frame(at, click)
    if all then sim:zone(if B.what == "none" then nil else B.what, all) end
end
local function copy(at, click)
    plan = nil
    local all = frame(at, click)
    if not all then return end
    local new = sim:copy(all)
    if #new.buildings + #new.roads + #new.zones + #(new.parts or {}) == 0 then
        B.say("There is nothing here to copy")
        return
    end
    B.piece = new
    B.use("paste")
end
local function paste(at, click)
    if input:pressed(B.keys.turn) then yaw = wrap(yaw + 90) end
    -- Mit einer krummen Drehung passte keine Zone mehr auf ihre Zellen
    yaw = math.round(yaw / 90) * 90
    local t = sim:paste(B.piece, at, yaw, { try = true, show = true })
    plan = { ok = t.ok, why = t.why, cost = t.cost, more = extras(t.goods, t.upkeep) }
    if t.ok and t.fits < t.all then
        local some = string.format("%d of %d fit", t.fits, t.all)
        plan.more = if plan.more then `{some}, {plan.more}` else some
    end
    if not click then return end
    local done = sim:paste(B.piece, at, yaw)
    if not done.built then
        B.say(done.why)
    elseif not B.again then
        B.use(nil)
    end
end
-- Haus unter dem Zeiger
local function under()
    local x, y = V.pointer()
    if not x then return nil end
    local from, dir = ui:ray(x, y)
    return from and sim:pick(from, dir, "buildings")
end
-- Pipette: dasselbe noch einmal bauen
local function pick(at, click)
    local id = if sim.factory then L.under(V) else under()
    local r = if id or sim.factory then nil else sim:nearest_road(at, 4)
    V.pick(if id then { id } else {})
    sim:draw(if r then { { pos = r.pos, radius = 4, color = SOFT } } else {})
    plan = nil
    if not click then return end
    if id then
        B.use(sim:name(id))
    elseif r then
        B.use("road:" .. r.kind)
    end
end
local function demolish(at, click)
    if sim.factory then
        plan = nil
        L.clear(B, V, at, click)
        return
    end
    local id = under()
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
        L.pause(V)
        return
    end
    local click = V.clicked ~= nil
    if B.tool == "house" then
        house(at, click)
    elseif B.tool == "road" then
        road(at, click)
    elseif B.tool == "run" then
        plan = L.run(B, V, at, click)
    elseif B.tool == "zone" then
        zone(at, click)
    elseif B.tool == "copy" then
        copy(at, click)
    elseif B.tool == "paste" then
        paste(at, click)
    elseif B.tool == "pick" then
        pick(at, click)
    else
        demolish(at, click)
    end
end
-- Preis oder Grund am Zeiger
function B.draw()
    local x, y = V.pointer()
    if not x then return end
    local text, color, more
    if B.note and time.now - B.note.t < 2.2 then
        text, color = B.note.text, { 1, 0.62, 0.5, 1 }
    elseif B.tool and plan and not V.over then
        if plan.ok then
            more = plan.more
            if plan.cost and plan.cost > 0 and sim.money then
                text = string.format("%.0f of %.0f", plan.cost, sim.money)
            else
                text, more = more, nil
            end
            color = { 0.8, 1, 0.82, 1 }
        else
            text, color = plan.why, { 1, 0.62, 0.5, 1 }
        end
    end
    if not text then return end
    local w = math.max(ui:measure(text, 19, 0), if more then ui:measure(more, 16, 0) else 0)
    ui:rect(x + 20, y + 14, w + 20, if more then 52 else 30, { 0.05, 0.048, 0.045, 0.88 }, 4)
    ui:text(x + 30, y + 35, text, { size = 19, color = color, spacing = 0 })
    if more then ui:text(x + 30, y + 57, more, { size = 16, color = { 0.95, 0.92, 0.85, 0.75 }, spacing = 0 }) end
end
return B
