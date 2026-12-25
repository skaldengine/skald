local P = require("skald/parts") -- all parts
if P.on("knob") then P.remove(world:find("a").parent, "use") end
