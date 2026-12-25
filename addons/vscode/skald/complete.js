const fs = require("fs");
const path = require("path");
const { execFile } = require("child_process");
const vscode = require("vscode");

const SERVER = "JohnnyMorganz.luau-lsp";
const NO = "skald.completion.no";

const run = (program, folder) =>
  new Promise((good, bad) => {
    execFile(program, ["types"], { cwd: folder, windowsHide: true }, (error, out, said) => {
      if (error) bad(new Error(said.trim() || out.trim() || error.message));
      else good(JSON.parse(out));
    });
  });

function settings(folder, game, told) {
  const near = (file) => path.relative(folder, path.join(game, file)).replace(/\\/g, "/");
  const all = { ...told };
  const files = "luau-lsp.types.definitionFiles";
  all[files] = Object.fromEntries(Object.entries(told[files]).map(([name, file]) => [name, near(file)]));
  all["luau-lsp.plugins.paths"] = told["luau-lsp.plugins.paths"].map(near);
  all["luau-lsp.ignoreGlobs"] = told["luau-lsp.ignoreGlobs"].map(near);
  return all;
}

async function setUp(program, folder, game) {
  const told = await run(program, game);
  if (!vscode.extensions.getExtension(SERVER)) {
    await vscode.commands.executeCommand("workbench.extensions.installExtension", SERVER);
  }
  const config = vscode.workspace.getConfiguration(undefined, folder.uri);
  for (const [key, value] of Object.entries(settings(folder.uri.fsPath, game, told.settings))) {
    await config.update(key, value, vscode.ConfigurationTarget.Workspace);
  }
}

async function complete(program, folder, game) {
  try {
    await setUp(program, folder, game);
    vscode.window.showInformationMessage("Scripts now complete themselves. Type world: to try it.");
  } catch (error) {
    vscode.window.showErrorMessage(`Completion could not be set up: ${error.message}`);
  }
}

async function offer(context, program, folder, game) {
  const known = fs.existsSync(path.join(game, "types", "skald.d.luau"));
  if (known || context.workspaceState.get(NO)) return;
  const question = "Shall VS Code complete the scripts of this game and explain what the engine can do?";
  const answer = await vscode.window.showInformationMessage(question, "Yes", "No");
  if (answer === "Yes") await complete(program, folder, game);
  if (answer === "No") await context.workspaceState.update(NO, true);
}

module.exports = { complete, offer, settings };
