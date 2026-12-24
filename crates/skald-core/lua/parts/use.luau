-- Lässt sich benutzen: Der Nächste, den ein Spieler ansieht, bietet sich an
local P = require("skald/parts")
local who = require("skald/who")
local glyphs = require("skald/glyphs")
local panes = require("skald/panes")
local Use = {
    keys = {
        text = "Use", reach = 1.9, hold = 0, offset = v3(), sends = "", once = false, run = P.may("function"),
        free = P.may("function"),
    },
}
local chosen = {} -- Spieler → { part, k = Deckkraft, held = Sekunden }
local running = false

-- Blickrichtung. In einem flachen Bild weiß sie nur, wer die Figur bewegt; ohne ihn zählt allein die Nähe
local function sight(p)
    if canvas.active then
        local mover = who.movers[p.e]
        return mover and mover.dir
    end
    return if p.yaw then dir_of(p.yaw) else flat(p.e.forward)
end
local function best(p)
    local e, ahead = p.e, sight(p)
    local top, score = nil, math.huge
    for _, u in P.all("use") do
        -- Im flachen Bild steht ein Ding auf seiner Stelle, `offset` rückt dort nur das Zeichen
        local d = (if canvas.active then u.e.pos else u:at()) - e.pos
        d = if canvas.active then v2(d.x, d.y) else d
        local far = vector.magnitude(if canvas.active then d else flat(d))
        if far > u.o.reach or not canvas.active and math.abs(d.y) > 2.2 then continue end
        if u.done or u.o.free and not u.o.free(e) then continue end
        local side = if far > 0.05 and ahead then vector.dot(d / far, ahead) else 1
        local s = far + (1 - side) * 1.2
        if side > -0.25 and s < score then
            top, score = u, s
        end
    end
    return top
end
local function step(dt)
    local here = who.all()
    for p in chosen do
        if not table.find(here, p) then chosen[p] = nil end
    end
    for _, p in here do
        local c = chosen[p]
        if not c then
            c = { k = 0, held = 0 }
            chosen[p] = c
        end
        local off = p.active == false or p.dead or p.still or not p.e.alive
        local u = if off then nil else best(p)
        if u ~= c.part then
            if c.k < 0.05 or not u then c.last = c.part end
            c.part, c.held, c.k = u, 0, 0
        end
        c.k = damp(c.k, if u then 1 else 0, 12, dt)
        if not u then continue end
        if u.o.hold > 0 then
            c.held = if p.input:down("use") then c.held + dt else 0
            if c.held < u.o.hold then continue end
            c.held = 0
        elseif not p.input:pressed("use") then
            continue
        end
        p.input:consume("use")
        u:go(p.e)
    end
end
local function paint()
    for p, c in chosen do
        local u = c.part
        if not u or not u.e.alive or c.k < 0.02 then continue end
        local x, y, seen = ui:project(u:at() + UP * 0.35, p.pane or 1)
        if not seen then continue end
        local text = tr("use." .. u.o.text, nil, u.o.text)
        local wide = 34 + 12 + ui:measure(text, 20)
        panes.inside(p.pane or 1, function()
            ui:rect(x - wide / 2 - 14, y - 24, wide + 28, 48, { 0.02, 0.025, 0.03, 0.5 * c.k }, 24, 6)
            glyphs.hint("use", text, x - wide / 2, y, 34, c.k, nil, p.input)
            if c.held > 0 then ui:ring(x - wide / 2 + 17, y, 24, 3, c.held / u.o.hold, { 1, 0.86, 0.5, c.k }) end
        end)
    end
end
function Use.new()
    if not running then
        running = true
        on_tick(step, -45)
        on_draw(paint)
    end
end
function Use:at() return self.e.pos + self.o.offset end
function Use:go(by)
    self.done = self.o.once
    local ev = { who = self.e, by = by }
    if self.o.run then self.o.run(by) end
    emit("used", ev)
    if self.o.sends ~= "" then emit(self.o.sends, ev) end
end
function Use:state() return if self.done then { done = true } else {} end
function Use:restore(s) self.done = s.done end
return Use
