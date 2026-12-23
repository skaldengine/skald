-- Die Geschichte, was sich alle Teile teilen: ort = "klamm" | "hoehle", stein = Inschrift in Reichweite, liest
local S = {}

-- Was außer Fakten und Aufträgen zu einem Durchgang gehört: beim Neubeginn vergessen
S.MERKT = { "klamm", "kampf", "blick", "gewonnen" }

function S.neu(szene) require("skald/save").fresh(szene, S.MERKT) end

return S
