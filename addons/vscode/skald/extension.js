const path = require("path");
const vscode = require("vscode");
const complete = require("./complete");
const find = require("./find");

const PLAY = { type: "skald", request: "launch", name: "Play and debug" };

async function game(folder) {
  const editor = vscode.window.activeTextEditor;
  const near = editor && editor.document.uri.scheme === "file" && find.above(editor.document.uri.fsPath);
  if (near) return near;
  if (folder && find.isGame(folder.uri.fsPath)) return folder.uri.fsPath;
  const all = await vscode.workspace.findFiles("**/game.toml", "**/{node_modules,target,cache,dist}/**", 20);
  const games = all.map((f) => path.dirname(f.fsPath)).sort();
  return games.length < 2 ? games[0] : vscode.window.showQuickPick(games, { placeHolder: "Which game?" });
}

const configurations = {
  provideDebugConfigurations: () => [{ ...PLAY }],
  async resolveDebugConfiguration(folder, wanted) {
    const config = wanted.type ? wanted : { ...PLAY };
    config.game = config.game || (await game(folder));
    if (config.game) return config;
    vscode.window.showErrorMessage("There is no game here. Open the folder of a game, the one with game.toml.");
    return undefined;
  },
};

function activate(context) {
  const program = () => {
    const wanted = vscode.workspace.getConfiguration("skald").get("program");
    return find.program(wanted, path.join(context.extensionPath, "program.txt"));
  };
  const adapter = {
    createDebugAdapterDescriptor: (session) =>
      new vscode.DebugAdapterExecutable(program(), ["debug"], { cwd: session.configuration.game }),
  };
  const setUp = async () => {
    const [folder] = vscode.workspace.workspaceFolders || [];
    const place = await game(folder);
    if (folder && place) await complete.complete(program(), folder, place);
    else vscode.window.showErrorMessage("There is no game here. Open the folder of a game, the one with game.toml.");
  };
  const first = vscode.DebugConfigurationProviderTriggerKind.Dynamic;
  context.subscriptions.push(
    vscode.debug.registerDebugConfigurationProvider("skald", configurations),
    vscode.debug.registerDebugConfigurationProvider("skald", configurations, first),
    vscode.debug.registerDebugAdapterDescriptorFactory("skald", adapter),
    vscode.commands.registerCommand("skald.completion", setUp),
  );
  const [folder] = vscode.workspace.workspaceFolders || [];
  if (folder && find.isGame(folder.uri.fsPath)) complete.offer(context, program(), folder, folder.uri.fsPath);
}

module.exports = { activate, deactivate() {} };
