local signals = require("skald/signals")
local turns = require("skald/component/turns")
local who = require("skald/who")

local Clip = component({
    file = "",
    track = "",
    clip = "",
    mode = one_of("loop", "once"),
    speed = slider(1, 0, 4, "×"),
    begin = 0,
    wait = false,
    use = "",
    near = slider(0, 0, 20, "m"),
    needs = may("list"),
    any = false,
})
Clip.main = "clip"
Clip.saves = { "on", "now", "time", "stand", "size", "home", "moved" }
Clip.help = {
    "Moves the object the way another program recorded it, or plays an animation of a figure",
    file = "File in clips/ that `skald import --scene` wrote. A figure needs none",
    track = "Whose movement from the file, without it the one with the name of the object",
    clip = "Name of the movement, for a figure an animation from anims/",
    mode = "loop: again and again. once: there and back",
    speed = "How fast it plays",
    begin = "Begins as if this many seconds had passed",
    wait = "Waits until a script plays it",
    use = "Text of the hint. With it a player switches it by hand",
    near = "Plays while a player is this close",
    needs = "Switches, triggers or signals that play it",
    any = "One of them is enough",
}
local files = {}

local function tracks(file, thing)
    local all = files[file]
    if not all then
        all = {}
        for _, t in data(file).track or {} do
            all[t.thing] = all[t.thing] or {}
            table.insert(all[t.thing], t)
        end
        files[file] = all
    end
    if not all[thing] then error(`clip: {file}.toml has no track for '{thing}'`, 0) end
    return all[thing]
end

function Clip:start()
    local e = self.object
    self.home = self.home or e.local_pos
    if self.on == nil then
        self.on = not (self.wait or self.use ~= "" or self.near > 0 or self.needs and #self.needs > 0)
    end
    if self.use ~= "" then
        local use = e:get("use") or e:add("use", { text = self.use })
        use.run = function() self:toggle() end
    end
    if self.file == "" then
        if self.clip == "" then error("clip needs a 'file', or for a figure the name of an animation as 'clip'", 0) end
        self.figure, self.was, self.now = true, false, self.now or self.clip
        return
    end
    self.all = tracks(self.file, if self.track ~= "" then self.track else e.name)
    self.play_now = self:named(self.now or self.clip)
    self.now = self.play_now.clip
    self.stand, self.size, self.time = self.stand or turns.stand(e), self.size or e.scale, self.time or self.begin
    if self.moved then self:place() end
end
function Clip:named(name)
    if not name or name == "" then return self.all[1] end
    local names = {}
    for _, t in self.all do
        if t.clip == name then return t end
        table.insert(names, tostring(t.clip))
    end
    error(`clip: there is no movement '{name}'. There are: {table.concat(names, ", ")}`, 0)
end
function Clip:set(on) self.on = on end
function Clip:toggle() self.on = not self.on end
function Clip:play(name)
    if self.figure then
        self.now, self.on, self.was = name or self.now, true, false
        return
    end
    if name then
        self.play_now = self:named(name)
        self.now = self.play_now.clip
    end
    self.time, self.on, self.shown = 0, true, nil
end
function Clip:place()
    local c, t, q, e = self.play_now, self.time, self.stand, self.object
    self.shown, self.moved = t, true
    if c.pos then
        local list = c.pos
        local a, b, k = turns.seek(list, 4, t)
        local from, to = v3(list[a + 2], list[a + 3], list[a + 4]), v3(list[b + 2], list[b + 3], list[b + 4])
        e.local_pos = self.home + turns.turned(q, from + (to - from) * k)
    end
    if c.turn then
        local a, b, k = turns.seek(c.turn, 5, t)
        e:turn_to(turns.mul(q[1], q[2], q[3], q[4], turns.slerp(c.turn, a, b, k)))
    end
    if c.size then
        local a, b, k = turns.seek(c.size, 2, t)
        e.scale = self.size * lerp(c.size[a + 2], c.size[b + 2], k)
    end
end
function Clip:act()
    if self.on == self.was then return end
    self.was = self.on
    if self.on then
        self.object:play(self.now, { fade = 0.3, speed = self.speed, start = self.begin, hold = true })
    else
        self.object:stop(0.3)
    end
end
function Clip:tick(dt)
    if self.needs and #self.needs > 0 then
        self.on = signals.ready(self)
    elseif self.near > 0 then
        local _, far = who.near(turns.home(self.object, self.home))
        self.on = far < self.near + (if self.on then 0.4 else 0)
    end
    if self.figure then return self:act() end
    local secs = self.play_now.secs
    if self.mode == "loop" then
        if self.on and secs > 0 then self.time = (self.time + dt * self.speed) % secs end
    else
        local before = self.time
        self.time = clamp(before + (if self.on then dt else -dt) * self.speed, 0, secs)
        if self.time ~= before and (self.time == secs or self.time == 0) then
            emit("clip_done", { who = self.object, clip = self.now, on = self.on })
        end
    end
    if self.time ~= self.shown and (self.on or self.shown) then self:place() end
end

return Clip
