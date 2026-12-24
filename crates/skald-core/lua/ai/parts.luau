-- Möglichkeiten, aus denen die fertigen Figuren bestehen. Jede ist eine Tabelle { name, want, run } und lässt sich auch
-- einzeln in eigene Figuren einbauen.
local M = {}
for _, n in { "duty", "fight", "team", "ranged", "wild", "trade" } do
    for k, v in require("skald/ai/" .. n) do
        M[k] = v
    end
end
for _, n in { "village", "law/report" } do
    for k, v in require("skald/ai/" .. n).parts do
        M[k] = v
    end
end
return M
