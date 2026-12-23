-- Eine Figur mit eigenem Kopf: Verhalten aus minds/<is>.toml oder ein eingebautes, siehe docs/en/ai.md
local P = require("skald/parts")
local ai = require("skald/ai")
local minds = require("skald/ai/minds")
local may = P.may
local Mind = {
    keys = {
        is = P.need("string"), team = may("string"), squad = may("string"), hp = may("number"), route = may("list"),
        post = may("any"), yaw = may("number"), home = may("any"), set = may("table"),
    },
}
function Mind.new(_, o, p)
    local more = table.clone(o.set or {})
    for k, v in o do
        if k ~= "is" and k ~= "set" then more[k] = v end
    end
    -- Schon jetzt prüfen, gebaut wird im ersten Bild: Dann stehen auch die Dinge, die er beim Namen nennt
    minds.merged(o.is, more, p.where)
    return { more = more }
end
function Mind:tick(dt)
    if not self.me then self.me = ai.make(self.e, self.o.is, self.more) end
    ai.update(dt)
end
function Mind:removed()
    if self.me and ai.of(self.e) == self.me then ai.drop(self.e) end
end
return Mind
