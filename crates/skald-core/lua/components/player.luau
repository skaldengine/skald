local Player = component({
    view = one_of("third", "first", "shoulder", "top", "side"),
    speed = slider(4.4, 0, 20, "m/s"),
    sprint = slider(1.55, 1, 4),
    jump = slider(6.4, 0, 20, "m/s"),
    dist = slider(0, 0, 40, "m"),
})
Player.main = "view"
Player.help = {
    "Whoever plays steers this figure, and the camera follows it",
    view = "third: from behind. first: through its eyes. shoulder: close behind. top: from above. side: from the side",
    speed = "How fast it goes",
    sprint = "How many times faster it runs while sprint is held",
    jump = "Upward speed of a jump, 0 for no jumps",
    dist = "How far away the camera is, 0 takes what is usual for the view",
}

function Player:start()
    local player = require("skald/player")
    local e = self.object
    for _, p in player.list do
        if p.e == e then
            self.me = p
            return
        end
    end
    local look = {}
    if self.dist > 0 and self.view ~= "first" then look.dist = self.dist end
    local move = { speed = self.speed, sprint = self.sprint, jump = self.jump }
    self.me = player.new(e, { kind = self.view, view = look, move = move })
    self.me.part = self
end
function Player:enable() self.me.active = true end
function Player:disable() self.me.active = false end
function Player:removed() self.me:remove() end

return Player
