-- Ein Spieler: Figur, Bewegung, Ansicht und die Geräte, die sie steuern.
--   local me = require("skald/player").new(world:find("hero"), { kind = "first" })
-- Läuft von selbst vor tick() des Skripts, mit `tick = false` ruft man me:tick(dt) selbst.
local who = require("skald/who")
local move = require("skald/move")
local view = require("skald/view")
local M = { list = who.list, of = who.of, near = who.near }
local Player = {}
Player.__index = Player

-- Was zu einer Art gehört, solange nichts anderes angegeben ist
local KINDS = {
    first = { move = { strafe = true } },
    third = { move = {} },
    shoulder = { move = { strafe = true } },
    top = { move = { strafe = true } },
    side = { move = { turn = 1500 } },
    fixed = { move = {} },
}
-- Handlungen. Was input.toml nicht kennt, gibt es für diesen Spieler nicht
M.keys = {
    jump = "jump", sprint = "sprint", crouch = "crouch", dash = "dash", aim = "aim", lean_left = "lean_left",
    lean_right = "lean_right",
}
-- Ansicht, die nur Richtungen kennt: Die Kamera führt das Spiel selbst
local Fixed = { tick = function() end, stop = function() end, cut = function() end, kick = function() end }
Fixed.__index = Fixed
function Fixed:way(x, y)
    local ahead = flat(self.cam.target - self.cam.pos)
    ahead = if vector.magnitude(ahead) > 0.001 then vector.normalize(ahead) else v3(0, 0, -1)
    self.yaw = yaw_to(v3(), ahead)
    local v = ahead * y + vector.cross(ahead, UP) * x
    local size = vector.magnitude(v)
    return if size > 1 then v / size else v
end

local function with(base, more)
    local o = table.clone(base)
    for k, v in more or {} do
        o[k] = v
    end
    return o
end
local OPTIONS = { "kind", "move", "view", "input", "cam", "tick", "keys", "pane" }

function M.new(e, o)
    o = o or {}
    for k in o do
        if not table.find(OPTIONS, k) then error(`skald/player has no option '{k}', see building-blocks.md`, 2) end
    end
    if not e then error("skald/player.new needs a character, got nil", 2) end
    local p = setmetatable({
        e = e,
        input = o.input or input,
        cam = if o.cam == nil then cam else o.cam,
        pane = o.pane or 1,
        active = true,
        dead = false,
        home = e.pos,
        home_yaw = e.yaw,
        raw = o.move or {},
    }, Player)
    p.keys = {}
    for k, n in with(M.keys, o.keys) do
        -- `dash` liegt ohne eigene Handlung auf dem Ausweichen
        if pcall(input.down, input, n) then
            p.keys[k] = n
        elseif k == "dash" and pcall(input.down, input, "dodge") then
            p.keys[k] = "dodge"
        end
    end
    p:change(o.kind or "third", o.view)
    who.add(p)
    if o.tick ~= false then p.off = on_tick(function(dt) p:tick(dt) end, -60) end
    return p
end

-- Andere Ansicht und die Bewegung, die zu ihr gehört
function Player:change(kind, o)
    local k = KINDS[kind]
    if not k then error(`there is no kind of player '{kind}', use first, third, shoulder, top, side or fixed`, 3) end
    local old = self.view
    if old then old:stop() end
    local s = self.move and self.move.s
    self.move = move.new(self.e, with(k.move, self.raw))
    if s then self.move.s = s end
    self.kind = kind
    if kind == "fixed" then
        self.view = setmetatable({ cam = self.cam or cam, yaw = 0, pitch = 0 }, Fixed)
    else
        self.view = view.new(kind, self.e, with({ cam = self.cam }, o))
        if old then
            local turns = kind ~= "side" and kind ~= "top"
            if turns then self.view.yaw, self.view.pitch = old.yaw, clamp(old.pitch, -20, 30) end
            self.view:cut()
        end
        self.view.owner = self
    end
    if kind == "side" then self.lane = vector.dot(self.e.pos, dir_of(self.view.yaw)) end
    if kind == "top" and not self.input.id then input:cursor(true) end
end
-- Diese Ansicht mit einem anderen teilen: Beide stehen dann im selben Bild
function Player:share(other)
    self.view:stop()
    self.view = other.view
end

function Player:down(k) return self.keys[k] ~= nil and self.input:down(self.keys[k]) end
function Player:pressed(k) return self.keys[k] ~= nil and self.input:pressed(self.keys[k]) end

-- Von oben: Wohin zeigt der Zeiger oder der rechte Stick?
local function point(p, dt)
    local e, i = p.e, p.input
    if i.pointer_x and not i.pad then
        local at = require("skald/pointer").ground(e.pos.y + 0.9, i.pointer_x, i.pointer_y, p.view.cam or nil, p.pane)
        if at then return at end
    end
    local x, y = i.look_x / dt, i.look_y / dt
    if x * x + y * y > 25 * 25 then
        p.stick = p.view:way(x, -y)
        p.stick_t = 0.6
    end
    p.stick_t = (p.stick_t or 0) - dt
    if p.stick and p.stick_t > 0 then return e.pos + vector.normalize(p.stick) * 7 end
    return nil
end
local function face(p, way, dt)
    if p.kind ~= "top" then return p.view.yaw end
    p.aim = point(p, dt)
    p.view.point = p.aim
    local want = nil
    if p.aim and dist(p.aim, p.e.pos) > 0.2 then
        want = yaw_to(p.e.pos, p.aim)
    elseif vector.magnitude(way) > 0.1 then
        want = yaw_to(v3(), way)
    end
    p.face = p.face or p.e.yaw
    if want then p.face += clamp(wrap(want - p.face), -900 * dt, 900 * dt) end
    return p.face
end

function Player:tick(dt)
    if not self.e.alive then
        self:remove()
        return
    end
    if dt <= 0 then return end
    local free = self.active and not self.dead and not self.still
    local i, v, m = self.input, self.view, self.move
    local way, c = v3(), { look = self.e.yaw }
    if free then
        way = v:way(i.x, if self.kind == "side" then 0 else i.y)
        c = {
            jump = self:pressed("jump"),
            held = self:down("jump"),
            sprint = self:down("sprint"),
            crouch = self:down("crouch"),
            dash = m.o.dash and self:pressed("dash"),
            look = face(self, way, dt),
        }
        -- Auf der Linie bleiben, auf der das Spiel von der Seite läuft
        if self.lane then
            local ahead = dir_of(v.yaw)
            way += ahead * clamp((self.lane - vector.dot(self.e.pos, ahead)) * 2, -1, 1)
        end
        v.aiming = self:down("aim")
        if v.lean then
            local left, right = self:down("lean_left"), self:down("lean_right")
            v.lean = if left == right then 0 elseif left then -1 else 1
        end
    end
    -- Andere Bewegungen, zum Beispiel skald/traverse oder ein Auto, dürfen die Figur haben
    if not self.held then m:go(way, dt, c) end
    if v.side then v.side = m.side end
    self.yaw = if self.kind == "third" or self.kind == "side" or self.kind == "fixed" then nil else c.look
    if v.owner == self or v.owner == nil then v:tick(dt, if free then i else nil) end
end
function Player:remove()
    if self.off then self.off() end
    who.drop(self)
    if self.view.owner ~= self then return end
    -- Teilen sich mehrere ein Bild, führt es der nächste weiter
    local heir = nil
    for _, p in who.list do
        if p.view == self.view then heir = heir or p end
    end
    self.view.owner = heir
    if not heir then self.view:stop() end
end

return M
