local net = require("skald/net")
local rules = require("@lamps/rules")
local lamps = { least = rules.least }

function lamps.power(name)
    return data(`lamps/{name}`).power
end
function lamps.night(on)
    if on ~= nil then net.state.lamps_night = on end
    return net.state.lamps_night
end
return lamps
