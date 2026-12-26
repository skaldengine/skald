local ai = require("skald/ai")
local minds = require("skald/ai/minds")

local Mind = component({
    is = need("text"),
    team = may("text"),
    squad = may("text"),
    hp = may("number"),
    route = may("list"),
    post = may("any"),
    yaw = may("number"),
    home = may("any"),
    set = may("table"),
})
Mind.main = "is"
Mind.help = {
    "A figure that decides by itself",
    is = "Its behaviour: a file in minds/ or one of the engine, for example guard",
    team = "Its team",
    squad = "Its squad",
    hp = "Its health",
    route = "Points it walks along",
    post = "Place where it stands",
    yaw = "Where it looks at its post",
    home = "Place it comes back to",
    set = "Other values of its behaviour",
}
local KEYS = { "team", "squad", "hp", "route", "post", "yaw", "home" }

function Mind:start()
    self.more = table.clone(self.set or {})
    for _, key in KEYS do
        if self[key] ~= nil then self.more[key] = self[key] end
    end
    minds.merged(self.is, self.more, "mind")
end
function Mind:tick(dt)
    if not self.me then self.me = ai.make(self.object, self.is, self.more) end
    ai.update(dt)
end
function Mind:disable()
    if self.me and ai.of(self.object) == self.me then ai.drop(self.object) end
    self.me = nil
end

return Mind
