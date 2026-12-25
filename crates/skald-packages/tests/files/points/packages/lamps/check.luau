local out = { wrong = {}, models = {}, sounds = {}, effects = {} }
local rules = require("@lamps/rules")
for _, name in folder("lamps") do
    local at = `lamps/{name}.toml`
    local lamp = data(`lamps/{name}`)
    if lamp.power == 0 then table.insert(out.wrong, `{at}: power = 0 gives no light, write at least {rules.least}`) end
    if lamp.model then table.insert(out.models, { lamp.model, at }) end
    if lamp.hum then table.insert(out.sounds, { lamp.hum, at }) end
    table.insert(out.effects, { lamp.glow or "lamp_glow", at })
end
return out
