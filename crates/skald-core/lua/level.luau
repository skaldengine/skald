-- Erfahrung und Stufen, beschrieben in experience.toml. level.gain(40) gibt Erfahrung, jede Stufe gibt Punkte für
-- skald/skills und was unter [[gift]] steht. Stand in store._level: { at = stufe, xp = seit dieser Stufe }
local logic = require("skald/logic")
local whose = require("skald/whose")
local V = { rules = _story("levels"), shown = false }
local rules = V.rules
local state, set = whose.each("_level", function(saved) return saved or { at = 1, xp = 0 } end)
V.state, V.set = state, set

-- Erfahrung, die Stufe n + 1 kostet
function V.cost(n) return math.floor(rules.first * rules.grow ^ (n - 1) + 0.5) end
function V.now() return state().at end
-- Seit der letzten Stufe, und wie viel bis zur nächsten. Auf der höchsten ist beides 0
function V.xp()
    local s = state()
    if s.at >= rules.most then return 0, 0 end
    return s.xp, V.cost(s.at)
end
function V.share()
    local a, b = V.xp()
    return if b > 0 then a / b else 1
end
-- Was diese Stufe bringt, als Satz aus experience.toml
function V.gift(at)
    for _, g in rules.gift do
        if g.level == at and g.text ~= "" then return tr("level." .. at, nil, g.text) end
    end
    return ""
end
function V.gain(n)
    local s = state()
    if n <= 0 or s.at >= rules.most then return end
    s.xp += n
    local ups = {}
    while s.at < rules.most and s.xp >= V.cost(s.at) do
        s.xp -= V.cost(s.at)
        s.at += 1
        table.insert(ups, s.at)
    end
    if s.at >= rules.most then s.xp = 0 end
    state(true)
    emit("xp", { change = n, level = s.at, whose = whose.now })
    -- Erst wenn der Stand geschrieben ist: Ein Geschenk darf selbst wieder Erfahrung geben
    for _, at in ups do
        if rules.points > 0 and #_story("skill") > 0 then require("skald/skills").points(rules.points) end
        for _, g in rules.gift do
            if g.level == at and g.run then logic.run(g.run, "experience.toml") end
        end
        emit("level", { level = at, text = V.gift(at), whose = whose.now })
    end
end
-- Was der Server schickt: dieselben Meldungen, als wäre es hier geschehen
function V.take(s)
    local was = state()
    set("", s)
    if s.at == was.at and s.xp == was.xp then return end
    emit("xp", { change = s.xp - was.xp, level = s.at, whose = "" })
    if s.at > was.at then emit("level", { level = s.at, text = V.gift(s.at), whose = "" }) end
end
logic.add("level", V.now)
logic.add("xp", V.gain)

-- Balken unten: erscheint, wenn Erfahrung dazukommt, und immer mit level.shown = true
local U = require("skald/ui")
local M = require("skald/motion")
local last, up = -99, nil
on("xp", function(e) if e.whose == "" then last = M.now end end)
on("level", function(e) if e.whose == "" then up = { at = M.now, level = e.level, text = e.text } end end)
on_draw(function()
    if not V.loud then return end
    local C = U.color
    local a = M.spring("level.bar", if V.shown or M.now - last < 4 then 1 else 0, 8, 0) * world.fade
    if a > 0.01 and not U.busy() then
        local w = math.min(ui.width * 0.34, 620)
        local x, y = (ui.width - w) / 2, 1080 - 34
        local k = M.spring("level.share", V.share(), 7)
        ui:rect(x, y, w, 5, { 0, 0, 0, 0.5 * a }, 2.5)
        if k > 0.005 then ui:rect(x, y, math.max(w * k, 5), 5, { C.accent[1], C.accent[2], C.accent[3], a }, 2.5) end
        ui:label(x - 14, y - 7, tostring(V.now()), { style = "small", align = 1, color = C.accent, alpha = a })
    end
    if up and M.now - up.at < 4.5 then
        local t = M.now - up.at
        local k = smooth(math.min(t / 0.5, (4.5 - t) / 0.7, 1))
        local x = ui.width / 2
        local head = tr("ui.level_up", nil, "Level") .. " " .. up.level
        local w = ui:label(x, 300, head, { style = "title", align = 0.5, alpha = k, color = C.accent, shadow = 0.9 })
        local r = (w / 2 + 90) * k
        local none = { C.accent[1], C.accent[2], C.accent[3], 0 }
        local full = { C.accent[1], C.accent[2], C.accent[3], 0.8 * k }
        ui:gradient(x - r, 376, r, 1.5, none, full, false)
        ui:gradient(x, 376, r, 1.5, full, none, false)
        if up.text ~= "" then
            ui:label(x, 394, up.text, { style = "body", size = 20, align = 0.5, alpha = k, shadow = 0.9 })
        end
    end
end, 25)
V.loud = true

return V
