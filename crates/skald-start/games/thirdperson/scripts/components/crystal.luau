-- Floats, shines brighter when the hero comes near, and answers whoever touches it.
-- Every object with `crystal = { … }` in the scene does this. Your own components: skald docs objects
local board = require("skald/board")

local Crystal = component({
    text = "Touch", -- what the hint beside the key says
    sees = slider(7, 0, 30, "m"), -- from here on it notices the hero
})

function Crystal:start()
    self.home = self.object.pos
    self.light = self.object:get("light")
    self.hero = world:find("hero")
    -- Shows "E Touch" to whoever stands before it
    self.object:add("use", {
        text = self.text,
        reach = 2.4,
        offset = UP * 0.1,
        run = function() self:answer() end,
    })
end

function Crystal:answer()
    store.touched = math.min((store.touched or 0) + 1, 5) -- stays saved
    cam:shake(0.15)
    if not self.found then board.banner("It answers", 3, { small = "Your own game begins here" }) end
    self.found = true
    fx:burst({
        kind = "sparks",
        pos = self.object.pos,
        count = 60,
        vel = UP * 1.5,
        spread = 3,
        size = 0.008,
        life = 0.9,
        gravity = 3,
        color = { 0.6, 3.0, 4.0, 1 },
    })
end

function Crystal:tick(dt)
    local e, near = self.object, 0
    if self.hero and self.hero.alive then
        near = smooth((self.sees - dist(self.hero.pos, self.home)) / 5)
        self.hero:look(if near > 0.3 then e else nil)
    end
    e.pos = self.home + UP * 0.07 * math.sin(time.now * 1.4)
    e.yaw = time.now * 25
    e.glow = damp(e.glow, 0.6 + 2.4 * near + (store.touched or 0) * 0.4, 3, dt)
    if self.light then self.light.power = 5 + 9 * e.glow end
end

return Crystal
