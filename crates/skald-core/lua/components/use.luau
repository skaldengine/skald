local who = require("skald/who")
local glyphs = require("skald/glyphs")
local panes = require("skald/panes")

local Use = component({
    text = "Use",
    reach = slider(1.9, 0, 10, "m"),
    hold = slider(0, 0, 10, "s"),
    offset = v3(),
    sends = "",
    once = false,
    run = may("function"),
    free = may("function"),
})
Use.main = "text"
Use.saves = { "done" }
Use.help = {
    "A player who looks at it can use it",
    text = "What the hint says",
    reach = "How close a player has to be",
    hold = "How long the button has to be held",
    offset = "Where the hint stands, measured from the object",
    sends = "Event that it sends as well",
    once = "Only the first time",
    run = "Called with the figure that uses it",
    free = "Called with a figure: true if it may use this now",
}

local all = {}
local chosen = {}
local running = false

local function sight(p)
    if canvas.active then
        local mover = who.movers[p.e]
        return mover and mover.dir
    end
    return if p.yaw then dir_of(p.yaw) else flat(p.e.forward)
end
local function allowed(part, e)
    local yes = false
    _now.guard(part, "free", function() yes = part.free(e) end)()
    return yes
end
local function best(p)
    local e, ahead = p.e, sight(p)
    local top, score = nil, math.huge
    for _, part in all do
        local d = (if canvas.active then part.object.pos else part:at()) - e.pos
        d = if canvas.active then v2(d.x, d.y) else d
        local far = vector.magnitude(if canvas.active then d else flat(d))
        if far > part.reach or not canvas.active and math.abs(d.y) > 2.2 then continue end
        if not part.active or part.done or part.free and not allowed(part, e) then continue end
        local side = if far > 0.05 and ahead then vector.dot(d / far, ahead) else 1
        local s = far + (1 - side) * 1.2
        if side > -0.25 and s < score then
            top, score = part, s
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
            c.part, c.held, c.k = u, 0, 0
        end
        c.k = damp(c.k, if u then 1 else 0, 12, dt)
        if not u then continue end
        if u.hold > 0 then
            c.held = if p.input:down("use") then c.held + dt else 0
            if c.held < u.hold then continue end
            c.held = 0
        elseif not p.input:pressed("use") then
            continue
        end
        p.input:consume("use")
        _now.guard(u, "run", u.go)(u, p.e)
    end
end
local function paint()
    for p, c in chosen do
        local u = c.part
        if not u or not u.object.alive or c.k < 0.02 then continue end
        local x, y, seen = ui:project(u:at() + UP * 0.35, p.pane or 1)
        if not seen then continue end
        local text = tr("use." .. u.text, nil, u.text)
        local wide = 34 + 12 + ui:measure(text, 20)
        panes.inside(p.pane or 1, function()
            ui:rect(x - wide / 2 - 14, y - 24, wide + 28, 48, { 0.02, 0.025, 0.03, 0.5 * c.k }, 24, 6)
            glyphs.hint("use", text, x - wide / 2, y, 34, c.k, nil, p.input)
            if c.held > 0 then ui:ring(x - wide / 2 + 17, y, 24, 3, c.held / u.hold, { 1, 0.86, 0.5, c.k }) end
        end)
    end
end

function Use:start()
    if running then return end
    running = true
    _objects.free(function()
        on_tick(step, -45)
        on_draw(paint)
    end)
end
function Use:enable() table.insert(all, self) end
function Use:disable()
    local i = table.find(all, self)
    if i then table.remove(all, i) end
end
function Use:at() return self.object.pos + self.offset end
function Use:go(by)
    self.done = self.once
    local event = { who = self.object, by = by }
    if self.run then self.run(by) end
    emit("used", event)
    if self.sends ~= "" then emit(self.sends, event) end
end

return Use
