const fs = require("fs");
const path = require("path");

const isGame = (folder) => fs.existsSync(path.join(folder, "game.toml"));

function above(file) {
  let at = path.dirname(file);
  while (!isGame(at)) {
    const up = path.dirname(at);
    if (up === at) return undefined;
    at = up;
  }
  return at;
}

function program(wanted, note) {
  if (wanted) return wanted;
  const known = fs.existsSync(note) ? fs.readFileSync(note, "utf8").trim() : "";
  return known && fs.existsSync(known) ? known : "skald";
}

module.exports = { above, isGame, program };
